use app::actions::monitoring;
use app::models::{Check, Incident, Monitor, MonitorStatus};
use app::services::{Prober, prober};
use laravel::http::client;
use laravel::model::create;
use laravel::testing::prelude::*;

async fn due_monitor(app: &Application) -> laravel::Result<Monitor> {
    let monitor = Monitor::factory().create().await?;

    app.travel(1.minutes());

    Ok(monitor)
}

#[laravel::test]
async fn due_monitors_are_checked_and_marked_up(app: Application) -> laravel::Result<()> {
    let http = client::fake().with("example.com/*", 200).prevent_stray_requests();
    let monitor = due_monitor(&app).await?;
    let prober = app.resolve::<Prober>().await;

    let checked = monitoring::check_due_monitors(&prober, 4).await?;

    assert_eq!(checked, 1);
    http.assert_sent(|request| request.url() == "https://example.com/health");

    let monitor = Monitor::find_or_fail(monitor.id).await?;
    assert_eq!(monitor.status, MonitorStatus::Up);
    assert!(monitor.last_checked_at.is_some());
    assert!(monitor.next_check_at > laravel::now().timestamp());

    app.assert_database_has(
        "checks",
        json!({ "monitor_id": monitor.id, "is_up": true, "status_code": 200 }),
    )
    .await;

    Ok(())
}

#[laravel::test]
async fn a_claimed_monitor_is_not_checked_again_until_its_next_interval(app: Application) -> laravel::Result<()> {
    let _http = client::fake().with("example.com/*", 200);
    due_monitor(&app).await?;
    let prober = app.resolve::<Prober>().await;

    assert_eq!(monitoring::check_due_monitors(&prober, 4).await?, 1);
    assert_eq!(monitoring::check_due_monitors(&prober, 4).await?, 0);

    app.travel(61.seconds());

    assert_eq!(monitoring::check_due_monitors(&prober, 4).await?, 1);

    Ok(())
}

#[laravel::test]
async fn paused_and_not_yet_due_monitors_are_skipped(app: Application) -> laravel::Result<()> {
    let http = client::fake();
    Monitor::factory().paused().create().await?;
    create!(Monitor::factory() { next_check_at: laravel::now().plus(1.hours()) }).await?;
    let prober = app.resolve::<Prober>().await;

    app.travel(1.minutes());

    assert_eq!(monitoring::check_due_monitors(&prober, 4).await?, 0);
    http.assert_nothing_sent();

    Ok(())
}

#[laravel::test]
async fn an_incident_opens_only_once_the_failure_threshold_is_reached(app: Application) -> laravel::Result<()> {
    let _http = client::fake().with("example.com/*", 503);
    let monitor = create!(Monitor::factory() { failure_threshold: 2 }).await?;
    let prober = app.resolve::<Prober>().await;

    monitoring::check(&prober, monitor.clone()).await?;

    let after_one = Monitor::find_or_fail(monitor.id).await?;
    assert_eq!(after_one.status, MonitorStatus::Pending);
    assert_eq!(after_one.consecutive_failures, 1);
    app.assert_database_count("incidents", 0).await;

    monitoring::check(&prober, after_one).await?;

    let after_two = Monitor::find_or_fail(monitor.id).await?;
    assert_eq!(after_two.status, MonitorStatus::Down);

    let incident = Incident::first_where(Incident::monitor_id.eq(monitor.id))
        .await?
        .expect("an incident");
    assert_eq!(incident.cause, "Responded with HTTP 503 Service Unavailable");
    assert!(incident.resolved_at.is_none());

    let first_failure = Check::query()
        .filter(Check::monitor_id.eq(monitor.id))
        .oldest(Check::checked_at)
        .value(Check::checked_at)
        .await?;
    assert_eq!(Some(incident.started_at), first_failure);

    monitoring::check(&prober, after_two).await?;
    app.assert_database_count("incidents", 1).await;

    Ok(())
}

#[laravel::test]
async fn a_successful_check_resolves_the_open_incident(app: Application) -> laravel::Result<()> {
    let _http = client::fake().with("example.com/*", client::sequence().push(500).push(500).when_empty(200));
    let monitor = create!(Monitor::factory() { failure_threshold: 2 }).await?;
    let prober = app.resolve::<Prober>().await;

    for _ in 0..3 {
        let fresh = Monitor::find_or_fail(monitor.id).await?;
        monitoring::check(&prober, fresh).await?;
    }

    let monitor = Monitor::find_or_fail(monitor.id).await?;
    assert_eq!(monitor.status, MonitorStatus::Up);
    assert_eq!(monitor.consecutive_failures, 0);

    let incident = Incident::first_where(Incident::monitor_id.eq(monitor.id))
        .await?
        .expect("an incident");
    assert!(incident.resolved_at.is_some());

    Ok(())
}

#[laravel::test]
async fn connection_failures_are_retried_once_but_error_responses_are_not(app: Application) -> laravel::Result<()> {
    let prober = app.resolve::<Prober>().await;

    let flaky = client::fake().with(
        "example.com/*",
        client::sequence().push(client::failed_connection()).push(200),
    );
    let probe = prober.probe("https://example.com/health", 2_000).await;
    assert!(probe.is_up);
    flaky.assert_sent_count(2);
    drop(flaky);

    let broken = client::fake().with("example.com/*", 500);
    let probe = prober.probe("https://example.com/health", 2_000).await;
    assert!(!probe.is_up);
    assert_eq!(probe.status_code, Some(500));
    broken.assert_sent_count(1);

    Ok(())
}

#[laravel::test]
async fn a_dead_host_is_recorded_as_down_with_its_reason(app: Application) -> laravel::Result<()> {
    let _http = client::fake().with("example.com/*", client::failed_connection());
    let prober = app.resolve::<Prober>().await;

    let probe = prober.probe("https://example.com/health", 2_000).await;

    assert!(!probe.is_up);
    assert_eq!(probe.status_code, None);
    assert!(probe.error.is_some_and(|error| error.contains("connection failed")));

    Ok(())
}

#[laravel::test]
async fn the_prober_refuses_private_targets_without_sending_anything(app: Application) -> laravel::Result<()> {
    let http = client::fake();
    let prober = app.resolve::<Prober>().await;

    for url in [
        "http://127.0.0.1/",
        "http://169.254.169.254/latest/meta-data/",
        "http://localhost:5432",
        "http://[::1]/",
    ] {
        let probe = prober.probe(url, 2_000).await;

        assert!(!probe.is_up, "{url} should be refused");
        assert!(probe.error.is_some());
    }

    http.assert_nothing_sent();

    Ok(())
}

#[laravel::test]
async fn the_resolver_refuses_hostnames_that_resolve_to_private_addresses(_app: Application) {
    let error = prober::resolve_public("localhost")
        .await
        .expect_err("localhost must be refused");

    assert!(error.to_string().contains("is not a public address"), "{error}");
}

#[laravel::test]
async fn old_check_results_are_pruned(app: Application) -> laravel::Result<()> {
    let monitor = Monitor::factory().create().await?;

    create!(Check {
        monitor: &monitor,
        is_up: true,
        checked_at: laravel::now().minus(40.days())
    })
    .await?;
    create!(Check {
        monitor: &monitor,
        is_up: true,
        checked_at: laravel::now().minus(1.days())
    })
    .await?;

    let pruned = monitoring::prune_checks(30).await?;

    assert_eq!(pruned, 1);
    app.assert_database_count("checks", 1).await;

    Ok(())
}
