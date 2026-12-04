use laravel::config::Section;
use laravel::prelude::*;
use laravel::schedule::{self, Schedule};

use crate::actions::monitoring;
use crate::config::monitoring::Monitoring;
use crate::services::Prober;

#[schedule::tasks]
fn schedule(schedule: &mut Schedule) {
    // Sub-minute tasks skip a tick while the previous one still runs, so rounds never pile up...
    schedule.call(check_monitors).name("monitors:check").every_ten_seconds();

    schedule.call(prune_checks).name("checks:prune").daily();
}

async fn check_monitors(prober: Inject<Prober>, config: Section<Monitoring>) -> laravel::Result<()> {
    let checked = monitoring::check_due_monitors(&prober, config.concurrency).await?;

    if checked > 0 {
        tracing::info!(checked, "Checked due monitors");
    }

    Ok(())
}

async fn prune_checks(config: Section<Monitoring>) -> laravel::Result<()> {
    let pruned = monitoring::prune_checks(config.retention_days).await?;

    tracing::info!(pruned, "Pruned old check results");

    Ok(())
}
