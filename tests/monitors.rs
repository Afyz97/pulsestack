use app::models::{MONITORS_PER_USER, Monitor, Project, User};
use laravel::model::create;
use laravel::testing::prelude::*;

async fn owned_project() -> laravel::Result<(User, Project)> {
    let project = Project::factory().create().await?;
    let owner = User::find_or_fail(project.user_id).await?;

    Ok((owner, project))
}

fn monitor_form(url: &str) -> [(&'static str, String); 5] {
    [
        ("name", "Checkout API".to_owned()),
        ("url", url.to_owned()),
        ("interval_seconds", "60".to_owned()),
        ("timeout_ms", "5000".to_owned()),
        ("failure_threshold", "2".to_owned()),
    ]
}

#[laravel::test]
async fn owners_can_add_a_monitor_to_their_project(app: Application) -> laravel::Result<()> {
    let (owner, project) = owned_project().await?;

    app.get(format!("/projects/{}/monitors/create", project.id))
        .acting_as(&owner)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Monitors/Create");

    app.post(format!("/projects/{}/monitors", project.id))
        .acting_as(&owner)
        .form(monitor_form("https://api.example.com/health"))
        .await
        .assert_redirect();

    app.assert_database_has(
        "monitors",
        json!({
            "project_id": project.id,
            "url": "https://api.example.com/health",
            "interval_seconds": 60,
            "status": "pending",
            "is_paused": false,
        }),
    )
    .await;

    let monitor = Monitor::first_where(Monitor::project_id.eq(project.id))
        .await?
        .expect("a monitor");
    assert!(
        monitor.next_check_at <= laravel::now().timestamp(),
        "a new monitor is due straight away"
    );

    Ok(())
}

#[laravel::test]
async fn monitors_cannot_target_internal_or_credentialed_urls(app: Application) -> laravel::Result<()> {
    let (owner, project) = owned_project().await?;

    for url in [
        "http://localhost:8000",
        "http://127.0.0.1/admin",
        "http://169.254.169.254/latest/meta-data/",
        "http://10.0.0.5/",
        "http://[::1]/",
        "http://2130706433/",
        "http://metadata.google.internal/",
        "https://admin:hunter2@example.com/",
        "ftp://example.com/",
        "javascript:alert(1)",
    ] {
        app.post(format!("/projects/{}/monitors", project.id))
            .acting_as(&owner)
            .from("/projects")
            .form(monitor_form(url))
            .await
            .assert_redirect_back_with_errors(&["url"]);
    }

    app.assert_database_empty("monitors").await;

    Ok(())
}

#[laravel::test]
async fn check_settings_must_stay_within_safe_bounds(app: Application) -> laravel::Result<()> {
    let (owner, project) = owned_project().await?;

    app.post(format!("/projects/{}/monitors", project.id))
        .acting_as(&owner)
        .from("/projects")
        .form([
            ("name", "Hammer"),
            ("url", "https://example.com"),
            ("interval_seconds", "5"),
            ("timeout_ms", "120000"),
            ("failure_threshold", "0"),
        ])
        .await
        .assert_redirect_back_with_errors(&["interval_seconds", "timeout_ms", "failure_threshold"]);

    app.assert_database_empty("monitors").await;

    Ok(())
}

#[laravel::test]
async fn strangers_cannot_see_or_touch_a_monitor(app: Application) -> laravel::Result<()> {
    let monitor = Monitor::factory().create().await?;
    let stranger = User::factory().create().await?;
    let url = format!("/monitors/{}", monitor.id);

    app.get(&url).acting_as(&stranger).await.assert_not_found();
    app.get(format!("{url}/edit"))
        .acting_as(&stranger)
        .await
        .assert_not_found();
    app.put(&url)
        .acting_as(&stranger)
        .form(monitor_form("https://evil.example.com"))
        .await
        .assert_not_found();
    app.delete(&url).acting_as(&stranger).await.assert_not_found();

    let stranger_project = create!(Project::factory() { user: &stranger }).await?;
    let foreign = Project::find_or_fail(monitor.project_id).await?;
    app.post(format!("/projects/{}/monitors", foreign.id))
        .acting_as(&stranger)
        .form(monitor_form("https://example.com"))
        .await
        .assert_not_found();

    app.assert_model_exists(&monitor).await;
    app.assert_database_missing("monitors", json!({ "project_id": stranger_project.id }))
        .await;

    Ok(())
}

#[laravel::test]
async fn the_monitor_page_shows_history_for_the_chosen_range(app: Application) -> laravel::Result<()> {
    let (owner, project) = owned_project().await?;
    let monitor = create!(Monitor::factory() { project: &project }).await?;

    app.get(format!("/monitors/{}?range=7d", monitor.id))
        .acting_as(&owner)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Monitors/Show")
        .equals("range", "7d")
        .has("series")
        .has("uptime")
        .has("checks")
        .has("incidents")
        .equals("project.id", project.id);

    app.get(format!("/monitors/{}?range=bogus", monitor.id))
        .acting_as(&owner)
        .await
        .assert_ok()
        .assert_inertia()
        .equals("range", "24h");

    Ok(())
}

#[laravel::test]
async fn owners_can_pause_edit_and_delete_a_monitor(app: Application) -> laravel::Result<()> {
    let (owner, project) = owned_project().await?;
    let monitor = create!(Monitor::factory() { project: &project }).await?;
    let url = format!("/monitors/{}", monitor.id);

    app.get(format!("{url}/edit")).acting_as(&owner).await.assert_ok();

    let mut form = monitor_form("https://example.com/status").to_vec();
    form.push(("is_paused", "1".to_owned()));

    app.put(&url).acting_as(&owner).form(form).await.assert_redirect();
    app.assert_database_has(
        "monitors",
        json!({ "id": monitor.id, "url": "https://example.com/status", "is_paused": true }),
    )
    .await;

    app.delete(&url)
        .acting_as(&owner)
        .await
        .assert_redirect_to(format!("/projects/{}", project.id));
    app.assert_model_missing(&monitor).await;

    Ok(())
}

#[laravel::test]
async fn accounts_have_a_monitor_limit(app: Application) -> laravel::Result<()> {
    let (owner, project) = owned_project().await?;

    Monitor::factory()
        .count(usize::try_from(MONITORS_PER_USER).unwrap())
        .for_(Monitor::project, &project)
        .create()
        .await?;

    app.post(format!("/projects/{}/monitors", project.id))
        .acting_as(&owner)
        .form(monitor_form("https://example.com"))
        .await
        .assert_forbidden();

    Ok(())
}

#[laravel::test]
async fn the_dashboard_summarises_every_owned_monitor(app: Application) -> laravel::Result<()> {
    let (owner, project) = owned_project().await?;
    create!(Monitor::factory() { project: &project, name: "Mine" }).await?;
    Monitor::factory().create().await?;

    app.get("/dashboard")
        .acting_as(&owner)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Dashboard")
        .has_count("monitors", 1)
        .equals("monitors.0.name", "Mine")
        .equals("monitors.0.project.id", project.id)
        .equals("projects", 1)
        .has("latency")
        .has("incidents");

    Ok(())
}
