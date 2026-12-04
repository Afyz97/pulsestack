//! Read-side aggregates over check results. Every page that shows uptime or latency, and any
//! future API, reads through these so the numbers agree everywhere.

use std::collections::HashMap;

use laravel::db;
use laravel::prelude::*;
use laravel::task;
use laravel::time::Timestamp;
use serde::Serialize;

use crate::models::Monitor;

/// How many recent checks a monitor's heartbeat strip shows.
pub const BEATS_PER_MONITOR: i64 = 40;

#[derive(Debug, Clone, Serialize, db::FromRow)]
pub struct Beat {
    #[serde(skip)]
    pub monitor_id: u64,
    pub is_up: bool,
    pub response_time_ms: Option<i32>,
    pub checked_at: Timestamp,
}

/// One time bucket of a response-time chart.
#[derive(Debug, Clone, Serialize, db::FromRow)]
pub struct Bucket {
    pub at: Timestamp,
    pub avg_ms: Option<f64>,
    pub max_ms: Option<i32>,
    pub checks: i64,
    pub failures: i64,
}

#[derive(db::FromRow)]
struct Uptime {
    monitor_id: u64,
    ratio: f64,
}

/// A monitor as list views show it: its columns plus 24-hour uptime and recent heartbeats.
#[derive(Debug, Serialize)]
pub struct MonitorRow {
    #[serde(flatten)]
    pub monitor: Monitor,
    pub uptime_24h: Option<f64>,
    pub beats: Vec<Beat>,
}

pub async fn monitor_rows(monitors: Vec<Monitor>) -> laravel::Result<Vec<MonitorRow>> {
    let ids: Vec<u64> = monitors.iter().map(|monitor| monitor.id).collect();
    let since = laravel::now().minus(24.hours()).timestamp();

    let (mut uptimes, mut beats) = task::try_join!(uptime(&ids, since), recent_beats(&ids, BEATS_PER_MONITOR))?;

    Ok(monitors
        .into_iter()
        .map(|monitor| MonitorRow {
            uptime_24h: uptimes.remove(&monitor.id),
            beats: beats.remove(&monitor.id).unwrap_or_default(),
            monitor,
        })
        .collect())
}

/// The share of successful checks since `since`, from 0.0 to 1.0, for monitors with any checks.
pub async fn uptime(monitor_ids: &[u64], since: Timestamp) -> laravel::Result<HashMap<u64, f64>> {
    if monitor_ids.is_empty() {
        return Ok(HashMap::new());
    }

    let rows = db::query!(
        "SELECT monitor_id, AVG(CASE WHEN is_up THEN 1.0 ELSE 0.0 END)::float8 AS ratio
         FROM checks
         WHERE monitor_id IN ({...monitor_ids}) AND checked_at >= {since}
         GROUP BY monitor_id"
    )
    .select_as::<Uptime>()
    .await?;

    Ok(rows.into_iter().map(|row| (row.monitor_id, row.ratio)).collect())
}

/// Each monitor's latest checks from the last day, oldest first.
pub async fn recent_beats(monitor_ids: &[u64], per_monitor: i64) -> laravel::Result<HashMap<u64, Vec<Beat>>> {
    if monitor_ids.is_empty() {
        return Ok(HashMap::new());
    }

    let since = laravel::now().minus(24.hours()).timestamp();

    let rows = db::query!(
        "SELECT monitor_id, is_up, response_time_ms, checked_at FROM (
             SELECT monitor_id, is_up, response_time_ms, checked_at,
                    ROW_NUMBER() OVER (PARTITION BY monitor_id ORDER BY checked_at DESC) AS position
             FROM checks
             WHERE monitor_id IN ({...monitor_ids}) AND checked_at >= {since}
         ) recent
         WHERE position <= {per_monitor}
         ORDER BY monitor_id, checked_at"
    )
    .select_as::<Beat>()
    .await?;

    let mut beats: HashMap<u64, Vec<Beat>> = HashMap::new();

    for beat in rows {
        beats.entry(beat.monitor_id).or_default().push(beat);
    }

    Ok(beats)
}

/// Response times since `since`, averaged into buckets of `bucket_minutes`.
pub async fn response_series(
    monitor_ids: &[u64],
    since: Timestamp,
    bucket_minutes: i32,
) -> laravel::Result<Vec<Bucket>> {
    if monitor_ids.is_empty() {
        return Ok(Vec::new());
    }

    db::query!(
        "SELECT date_bin(make_interval(mins => {bucket_minutes}), checked_at, TIMESTAMP '2000-01-01') AS at,
                AVG(response_time_ms)::float8 AS avg_ms,
                MAX(response_time_ms) AS max_ms,
                COUNT(*) AS checks,
                COUNT(*) FILTER (WHERE NOT is_up) AS failures
         FROM checks
         WHERE monitor_id IN ({...monitor_ids}) AND checked_at >= {since}
         GROUP BY 1
         ORDER BY 1"
    )
    .select_as::<Bucket>()
    .await
}
