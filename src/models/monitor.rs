use laravel::auth::{Access, policy};
use laravel::model::{BelongsTo, Faker, HasMany, IntoCreate, create, factory, model};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::{Check, Incident, Project, User};

/// How many monitors one account may run, so PulseStack can't be turned into a traffic cannon.
pub const MONITORS_PER_USER: u64 = 50;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum MonitorStatus {
    Pending,
    Up,
    Down,
}

#[model]
pub struct Monitor {
    pub id: u64,
    pub project_id: u64,
    pub name: String,
    pub url: String,
    #[default]
    pub interval_seconds: i32,
    #[default]
    pub timeout_ms: i32,
    #[default]
    pub failure_threshold: i32,
    #[default]
    pub is_paused: bool,
    #[default]
    pub status: MonitorStatus,
    #[default]
    pub consecutive_failures: i32,
    pub last_response_ms: Option<i32>,
    pub last_checked_at: Option<Timestamp>,
    #[default]
    pub next_check_at: Timestamp,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub project: BelongsTo<Project>,
    #[has_many]
    pub checks: HasMany<Check>,
    #[has_many]
    pub incidents: HasMany<Incident>,
}

/// A monitor belongs to whoever owns its project.
pub struct MonitorPolicy;

#[policy]
impl MonitorPolicy {
    pub async fn create(user: &User, project: &Project) -> laravel::Result<Access> {
        if user.id != project.user_id {
            return Ok(Access::deny_as_not_found());
        }

        let owned = Monitor::query()
            .filter(Monitor::project_id.is_in(user.projects().select_column(Project::id)))
            .count()
            .await?;

        if owned >= MONITORS_PER_USER {
            return Ok(Access::deny(format!(
                "Accounts are limited to {MONITORS_PER_USER} monitors."
            )));
        }

        Ok(Access::allow())
    }

    pub async fn view(user: &User, monitor: &Monitor) -> laravel::Result<Access> {
        Self::owner_only(user, monitor).await
    }

    pub async fn update(user: &User, monitor: &Monitor) -> laravel::Result<Access> {
        Self::owner_only(user, monitor).await
    }

    pub async fn delete(user: &User, monitor: &Monitor) -> laravel::Result<Access> {
        Self::owner_only(user, monitor).await
    }
}

impl MonitorPolicy {
    async fn owner_only(user: &User, monitor: &Monitor) -> laravel::Result<Access> {
        let owns = user
            .projects()
            .filter(Project::id.eq(monitor.project_id))
            .exists()
            .await?;

        Ok(if owns {
            Access::allow()
        } else {
            Access::deny_as_not_found()
        })
    }
}

#[factory(Monitor)]
pub struct MonitorFactory;

impl MonitorFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Monitor> {
        create!(Monitor {
            project: Project::factory(),
            name: fake.words(2),
            url: "https://example.com/health",
        })
    }

    pub fn paused(self) -> Self {
        self.state(|monitor, _| monitor.is_paused(true))
    }
}
