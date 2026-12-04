use laravel::db::Condition;
use laravel::model::{BelongsTo, model};
use laravel::time::Timestamp;

use crate::models::Monitor;

/// A confirmed outage: opened once a monitor fails `failure_threshold` checks in a row,
/// resolved by the first successful check after that.
#[model]
pub struct Incident {
    pub id: u64,
    pub monitor_id: u64,
    pub cause: String,
    pub started_at: Timestamp,
    pub resolved_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub monitor: BelongsTo<Monitor>,
}

impl Incident {
    pub fn is_open() -> Condition {
        Incident::resolved_at.is_null()
    }
}
