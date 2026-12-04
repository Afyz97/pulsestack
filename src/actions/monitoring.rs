use laravel::db;
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::task;
use laravel::time::Timestamp;

use crate::models::{Check, Incident, Monitor, MonitorStatus};
use crate::services::{Probe, Prober};

/// Claims a little more work than one round of probes so a full batch keeps every slot busy.
const CLAIM_PER_SLOT: usize = 10;

/// Checks every monitor that is due, running at most `concurrency` probes at once.
/// Returns how many monitors were checked.
///
/// Safe to run from several schedulers at the same time: claiming moves a monitor's
/// `next_check_at` forward inside a `FOR UPDATE SKIP LOCKED` statement, so each due monitor is
/// handed to exactly one runner, and a runner that crashes mid-probe just leaves the monitor
/// to be checked again on its next interval.
pub async fn check_due_monitors(prober: &Prober, concurrency: usize) -> laravel::Result<usize> {
    let concurrency = concurrency.max(1);
    let monitors = claim_due(concurrency * CLAIM_PER_SLOT).await?;
    let claimed = monitors.len();

    task::map(monitors, concurrency, async |monitor| {
        // One monitor's failure to record must not cancel its siblings...
        if let Err(error) = check(prober, monitor).await {
            laravel::report(error);
        }

        Ok::<_, laravel::Error>(())
    })
    .await?;

    Ok(claimed)
}

/// Probes one monitor and records what it saw.
pub async fn check(prober: &Prober, monitor: Monitor) -> laravel::Result<()> {
    let timeout_ms = u32::try_from(monitor.timeout_ms).unwrap_or(10_000);
    let probe = prober.probe(&monitor.url, timeout_ms).await;

    record(monitor, probe).await
}

/// Stores a probe's result and moves the monitor, and its incident, to the state it implies:
/// a success closes any open incident, and the `failure_threshold`-th failure in a row opens one.
pub async fn record(mut monitor: Monitor, probe: Probe) -> laravel::Result<()> {
    let now = laravel::now().timestamp();
    let status_code = probe.status_code.map(i32::from);
    let response_time_ms = probe.response_time_ms.map(|ms| i32::try_from(ms).unwrap_or(i32::MAX));

    db::transaction(async |_| {
        create!(Check {
            monitor: &monitor,
            is_up: probe.is_up,
            status_code,
            response_time_ms,
            error: probe.error.clone(),
            checked_at: now,
        })
        .await?;

        if probe.is_up {
            recover(&mut monitor, response_time_ms, now).await
        } else {
            let cause = probe.error.clone().unwrap_or_else(|| "Check failed".to_owned());

            fail(&mut monitor, response_time_ms, now, cause).await
        }
    })
    .await
}

/// Deletes check results older than the retention window.
pub async fn prune_checks(retention_days: i64) -> laravel::Result<u64> {
    let cutoff = laravel::now().minus(retention_days.days()).timestamp();

    Check::query().filter(Check::checked_at.lt(cutoff)).delete().await
}

async fn claim_due(limit: usize) -> laravel::Result<Vec<Monitor>> {
    let now = laravel::now().timestamp();
    let limit = i64::try_from(limit).unwrap_or(i64::MAX);

    let ids = db::query!(
        "UPDATE monitors SET next_check_at = {now} + make_interval(secs => interval_seconds)
         WHERE id IN (
             SELECT id FROM monitors
             WHERE NOT is_paused AND next_check_at <= {now}
             ORDER BY next_check_at
             LIMIT {limit}
             FOR UPDATE SKIP LOCKED
         )
         RETURNING id"
    )
    .update_returning_all_as::<u64>()
    .await?;

    if ids.is_empty() {
        return Ok(Vec::new());
    }

    Monitor::find_many(ids).await
}

async fn recover(monitor: &mut Monitor, response_time_ms: Option<i32>, now: Timestamp) -> laravel::Result<()> {
    update!(monitor {
        status: MonitorStatus::Up,
        consecutive_failures: 0,
        last_checked_at: now,
        last_response_ms: response_time_ms,
    })
    .await?;

    update!(monitor.incidents().filter(Incident::is_open()) { resolved_at: now }).await?;

    Ok(())
}

async fn fail(
    monitor: &mut Monitor,
    response_time_ms: Option<i32>,
    now: Timestamp,
    cause: String,
) -> laravel::Result<()> {
    let failures = monitor.consecutive_failures + 1;
    let confirmed = failures >= monitor.failure_threshold;
    let status = if confirmed { MonitorStatus::Down } else { monitor.status };

    update!(monitor {
        status,
        consecutive_failures: failures,
        last_checked_at: now,
        last_response_ms: response_time_ms,
    })
    .await?;

    if !confirmed || monitor.incidents().filter(Incident::is_open()).exists().await? {
        return Ok(());
    }

    let started_at = streak_started_at(monitor, failures).await?.unwrap_or(now);

    create!(Incident {
        monitor: &*monitor,
        cause,
        started_at
    })
    .await?;

    Ok(())
}

/// When the current run of failures began, so an incident's duration counts from the first
/// failed check rather than from the check that confirmed it.
async fn streak_started_at(monitor: &Monitor, failures: i32) -> laravel::Result<Option<Timestamp>> {
    let streak = monitor
        .checks()
        .latest(Check::checked_at)
        .limit(u64::try_from(failures).unwrap_or(1))
        .pluck(Check::checked_at)
        .await?;

    Ok(streak.into_iter().min())
}
