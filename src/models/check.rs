use laravel::model::{BelongsTo, model};
use laravel::time::Timestamp;

use crate::models::Monitor;

/// One probe of a monitor. Rows are append-only and pruned after the retention window.
#[model]
pub struct Check {
    pub id: u64,
    pub monitor_id: u64,
    pub is_up: bool,
    pub status_code: Option<i32>,
    pub response_time_ms: Option<i32>,
    pub error: Option<String>,
    pub checked_at: Timestamp,

    #[belongs_to]
    pub monitor: BelongsTo<Monitor>,
}
