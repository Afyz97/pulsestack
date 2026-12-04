use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::task;
use laravel::validation::{Field, RuleError, ValidationRule};
use serde::{Deserialize, Serialize};
use serde_json::json;

use crate::actions::stats;
use crate::http::handlers::projects;
use crate::models::{Check, Incident, Monitor, MonitorPolicy, Project, User};
use crate::support::outbound;

const RECENT_CHECKS: u64 = 60;
const RECENT_INCIDENTS: u64 = 20;

#[laravel::input(fills = Monitor)]
#[validate(authenticated)]
pub struct MonitorForm {
    #[validate(required, max_length(100))]
    pub name: String,
    #[validate(bail, required, max_length(2048), SafeUrl)]
    pub url: String,
    #[validate(required, min_value(30), max_value(86_400))]
    pub interval_seconds: i32,
    #[validate(required, min_value(1_000), max_value(30_000))]
    pub timeout_ms: i32,
    #[validate(required, min_value(1), max_value(10))]
    pub failure_threshold: i32,
    #[serde(default)]
    pub is_paused: bool,
}

/// Rejects URLs PulseStack must never fetch, before they're stored. The prober checks again on
/// every request, because what a hostname resolves to can change after it's saved.
pub struct SafeUrl;

impl ValidationRule for SafeUrl {
    async fn validate(&self, field: &Field<'_>) -> Result<(), RuleError> {
        let Some(url) = field.value.and_then(|value| value.as_str()) else {
            return Ok(());
        };

        outbound::check_url(url)
            .map(|_| ())
            .map_err(|blocked| field.reject(blocked.to_string()))
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize, Enum)]
pub enum Range {
    #[default]
    #[serde(rename = "24h")]
    Day,
    #[serde(rename = "7d")]
    Week,
    #[serde(rename = "30d")]
    Month,
}

impl Range {
    fn hours(self) -> i64 {
        match self {
            Range::Day => 24,
            Range::Week => 24 * 7,
            Range::Month => 24 * 30,
        }
    }

    /// Keeps every range at roughly 150 points, enough for detail without flooding the chart.
    fn bucket_minutes(self) -> i32 {
        match self {
            Range::Day => 10,
            Range::Week => 60,
            Range::Month => 240,
        }
    }
}

#[laravel::query]
pub struct ShowFilters {
    pub range: Option<Range>,
}

pub async fn create(Authenticated(user): Authenticated<User>, project: Project) -> laravel::Result<Page> {
    user.authorize(MonitorPolicy::create, &project).await?;

    Ok(inertia::render("Monitors/Create", props! { project }))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    project: Project,
    Valid(form): Valid<MonitorForm>,
) -> laravel::Result<Redirect> {
    user.authorize(MonitorPolicy::create, &project).await?;

    let monitor = create!(Monitor {
        project: &project,
        ..form
    })
    .await?;

    inertia::flash("toast", "Monitor created. The first check runs within seconds.")?;

    Ok(redirect!(show, &monitor))
}

pub async fn show(
    Authenticated(user): Authenticated<User>,
    monitor: Monitor,
    Query(filters): Query<ShowFilters>,
) -> laravel::Result<Page> {
    user.authorize(MonitorPolicy::view, &monitor).await?;

    let range = filters.range.unwrap_or_default();
    let ids = [monitor.id];
    let now = laravel::now();
    let since = |hours: i64| now.minus(hours.hours()).timestamp();

    let checks = monitor
        .checks()
        .latest(Check::checked_at)
        .order_by(Check::id.desc())
        .limit(RECENT_CHECKS);
    let incidents = monitor.incidents().latest(Incident::started_at).limit(RECENT_INCIDENTS);

    let (project, series, day, week, month, checks, incidents) = task::try_join!(
        Project::find_or_fail(monitor.project_id),
        stats::response_series(&ids, since(range.hours()), range.bucket_minutes()),
        stats::uptime(&ids, since(Range::Day.hours())),
        stats::uptime(&ids, since(Range::Week.hours())),
        stats::uptime(&ids, since(Range::Month.hours())),
        checks.get(),
        incidents.get(),
    )?;

    let uptime = json!({
        "24h": day.get(&monitor.id),
        "7d": week.get(&monitor.id),
        "30d": month.get(&monitor.id),
    });

    Ok(inertia::render(
        "Monitors/Show",
        props! { monitor, project, range, series, uptime, checks, incidents },
    ))
}

pub async fn edit(Authenticated(user): Authenticated<User>, monitor: Monitor) -> laravel::Result<Page> {
    user.authorize(MonitorPolicy::update, &monitor).await?;

    let project = Project::find_or_fail(monitor.project_id).await?;

    Ok(inertia::render("Monitors/Edit", props! { monitor, project }))
}

pub async fn update(
    Authenticated(user): Authenticated<User>,
    mut monitor: Monitor,
    Valid(form): Valid<MonitorForm>,
) -> laravel::Result<Redirect> {
    user.authorize(MonitorPolicy::update, &monitor).await?;

    update!(monitor { ..form }).await?;

    inertia::flash("toast", "Monitor saved.")?;

    Ok(redirect!(show, &monitor))
}

pub async fn destroy(Authenticated(user): Authenticated<User>, monitor: Monitor) -> laravel::Result<Redirect> {
    user.authorize(MonitorPolicy::delete, &monitor).await?;

    let project = Project::find_or_fail(monitor.project_id).await?;

    monitor.delete().await?;

    inertia::flash("toast", "Monitor deleted.")?;

    Ok(redirect!(projects::show, &project))
}
