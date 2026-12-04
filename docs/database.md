# Database schema

PostgreSQL. All timestamps are `timestamp(6) without time zone` holding **UTC** (see ADR-009 in [architecture.md](architecture.md)). Migrations are forward-only; the monitoring tables come from `database/migrations/2026_12_03_000000_create_monitoring_tables.rs`. The `users`, `sessions`, `cache`, `jobs` and related tables come from the framework scaffold.

```
users 1───* projects 1───* monitors 1───* checks
                                    └───* incidents
```

Deleting a user, project or monitor cascades to everything below it.

## projects

| Column | Type | Notes |
| --- | --- | --- |
| id | bigserial PK | |
| user_id | bigint FK → users, cascade | The owner. The only one allowed to see the project. |
| name | varchar(100) | |
| description | text, nullable | Up to 1000 characters (validated) |
| created_at, updated_at | timestamp | |

Index: `user_id`.

## monitors

| Column | Type | Default | Notes |
| --- | --- | --- | --- |
| id | bigserial PK | | |
| project_id | bigint FK → projects, cascade | | |
| name | varchar(100) | | |
| url | varchar(2048) | | Validated by `outbound::check_url` on save and before every probe |
| interval_seconds | int | 60 | CHECK 30–86400 |
| timeout_ms | int | 10000 | CHECK 1000–30000 |
| failure_threshold | int | 2 | CHECK 1–10 |
| is_paused | bool | false | |
| status | varchar(16) | `'pending'` | `pending`, `up` or `down` |
| consecutive_failures | int | 0 | Reset by any success |
| last_response_ms | int, nullable | | |
| last_checked_at | timestamp, nullable | | |
| next_check_at | timestamp | `CURRENT_TIMESTAMP` | So a new monitor is due at once |
| created_at, updated_at | timestamp | | |

Indexes:

- `project_id`.
- `monitors_due_index` on `(next_check_at) WHERE NOT is_paused`. This partial index serves the claim query, and paused monitors don't bloat it.

The CHECK constraints repeat the form validation on purpose. They stop anything that bypasses the form, such as a future API or a manual SQL edit, from setting a 1-second interval.

## checks

One row per probe.

| Column | Type | Notes |
| --- | --- | --- |
| id | bigserial PK | |
| monitor_id | bigint FK → monitors, cascade | |
| is_up | bool | 2xx or 3xx |
| status_code | int, nullable | Null when no response arrived (DNS, TCP or TLS failure, timeout) |
| response_time_ms | int, nullable | Time to response headers |
| error | varchar(255), nullable | A short reason, such as `Responded with HTTP 503 Service Unavailable` or `Timed out after 10000 ms` |
| checked_at | timestamp | |

Indexes:

- `(monitor_id, checked_at)`, used by every per-monitor history and aggregate query.
- `(checked_at)`, used by the retention prune.

**Growth:** a 30-second monitor writes 2,880 rows a day. Pruning keeps 30 days by default, which is about 86,000 rows per monitor at the minimum interval. Phase 3 adds hourly rollups so the 30-day chart stops scanning raw checks (see [roadmap.md](roadmap.md)).

## incidents

| Column | Type | Notes |
| --- | --- | --- |
| id | bigserial PK | |
| monitor_id | bigint FK → monitors, cascade | |
| cause | varchar(255) | The error from the check that confirmed the outage |
| started_at | timestamp | The **first** failure of the streak |
| resolved_at | timestamp, nullable | Null while open |
| created_at, updated_at | timestamp | |

Indexes:

- `(monitor_id, started_at)`.
- **Unique partial** `incidents_one_open_per_monitor` on `(monitor_id) WHERE resolved_at IS NULL`. The database itself guarantees one open incident per monitor.

## Key queries

**Claiming due monitors** (`actions/monitoring.rs`):

```sql
UPDATE monitors SET next_check_at = $now + make_interval(secs => interval_seconds)
WHERE id IN (
  SELECT id FROM monitors
  WHERE NOT is_paused AND next_check_at <= $now
  ORDER BY next_check_at LIMIT $limit
  FOR UPDATE SKIP LOCKED
) RETURNING id
```

**Response-time series** (`actions/stats.rs`): checks are grouped with `date_bin(make_interval(mins => $bucket), checked_at, TIMESTAMP '2000-01-01')`. Each group reports the average and maximum response time, the number of checks, and the number of failures. Bucket sizes are 10 min (24 h), 1 h (7 d) and 4 h (30 d), which keeps every chart at about 150 points or fewer.

**Heartbeats:** `ROW_NUMBER() OVER (PARTITION BY monitor_id ORDER BY checked_at DESC)` takes the latest 40 checks of every listed monitor from the last day, in one query.
