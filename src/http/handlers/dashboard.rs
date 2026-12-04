use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::task;

use crate::actions::stats;
use crate::models::{Incident, Monitor, MonitorStatus, Project, User};

const RECENT_INCIDENTS: u64 = 8;

#[laravel::auth::page(home)]
pub async fn show(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    let owned = || Monitor::project_id.is_in(user.projects().select_column(Project::id));

    let monitors = Monitor::query()
        .filter(owned())
        .with(Monitor::project)
        .in_order_of(
            Monitor::status,
            [MonitorStatus::Down, MonitorStatus::Pending, MonitorStatus::Up],
        )
        .order_by(Monitor::name)
        .order_by(Monitor::id)
        .get()
        .await?;

    let ids: Vec<u64> = monitors.iter().map(|monitor| monitor.id).collect();
    let since = laravel::now().minus(24.hours()).timestamp();

    let incidents = Incident::query()
        .filter(Incident::monitor_id.is_in(&ids))
        .with(Incident::monitor)
        .latest(Incident::started_at)
        .order_by(Incident::id.desc())
        .limit(RECENT_INCIDENTS);

    let (monitors, incidents, latency, projects) = task::try_join!(
        stats::monitor_rows(monitors),
        incidents.get(),
        stats::response_series(&ids, since, 30),
        user.projects().count(),
    )?;

    Ok(inertia::render(
        "Dashboard",
        props! { monitors, incidents, latency, projects },
    ))
}
