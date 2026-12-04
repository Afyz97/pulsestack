# Architecture

PulseStack is a modular monolith: one Rust binary and one PostgreSQL database. The code is split into modules with one job each, and dependencies point one way. Every module could become a separate service later, but none needs to be one today.

## Modules

```
src/
├── models/            Data and ownership rules
│   ├── project.rs        Project + ProjectPolicy + ProjectFactory
│   ├── monitor.rs        Monitor + MonitorStatus + MonitorPolicy + MonitorFactory
│   ├── check.rs          One probe result
│   └── incident.rs       An outage, open until resolved_at is set
├── support/outbound.rs   The outbound-request policy (which URLs and IPs may be fetched)
├── services/prober.rs    Performs one HTTP probe safely; knows nothing about the database
├── actions/
│   ├── monitoring.rs     The engine: claim due monitors, probe them, record results, open and close incidents
│   └── stats.rs          Read-side aggregates: uptime, heartbeats, response-time series
├── console/mod.rs        The schedule: monitors:check every 10 s, checks:prune daily
├── config/monitoring.rs  MONITOR_CONCURRENCY, MONITOR_RETENTION_DAYS
└── http/
    ├── handlers/          sessions, registrations, dashboard, projects, projects/monitors
    └── middleware/        security_headers, HandleInertiaRequests
```

Dependencies only go downward:

```
http handlers ──► actions/stats ──► models
console ──────► actions/monitoring ──► services/prober ──► support/outbound
                                   └─► models
```

- `support/outbound` and `services/prober` never touch the database. That keeps the security-critical code small and lets it be tested in isolation.
- `actions/stats` is the only place that computes uptime and latency. The dashboard, the project page, the monitor page and any future JSON API all read through it, so their numbers always agree.

## How a check happens

1. **Tick.** `schedule:work` fires `monitors:check` every 10 seconds. The task resolves the shared `Prober` from the container, along with the `Monitoring` config.
2. **Claim.** `claim_due` runs one SQL statement. It selects up to `concurrency × 10` monitors that are not paused and whose `next_check_at` has passed, using `FOR UPDATE SKIP LOCKED`. In the same statement it moves each one's `next_check_at` forward by its interval and returns the ids.
3. **Probe.** `task::map` probes the claimed monitors with at most `concurrency` in flight. Each probe:
   1. re-validates the URL;
   2. resolves DNS through `PublicResolver`, which refuses private addresses;
   3. streams only the response headers;
   4. classifies the result.
4. **Record.** For each result, one transaction inserts a `checks` row and updates the monitor. On success it resolves any open incident. On failure it increments `consecutive_failures`, and once the threshold is reached it marks the monitor down and opens an incident, unless one is already open.
5. **Report.** A failure while recording one monitor is reported through `laravel::report` and does not stop the others.

A daily `checks:prune` task deletes check rows older than `MONITOR_RETENTION_DAYS`.

## Architecture decision records

### ADR-001: Modular monolith, not services

- **Decision:** One binary and one database, with boundaries enforced by module structure.
- **Why:** At this size, separate services would add network failure modes, deployment work and data duplication without solving a real problem.
- **Consequence:** `services/prober` and `actions/monitoring` take plain values, not HTTP requests. They can move into a separate worker binary unchanged if probing ever needs to scale apart from the web tier.

### ADR-002: Claim work with `UPDATE … FOR UPDATE SKIP LOCKED`, not a queue per check

- **Decision:** The database row is the schedule. A runner claims due monitors and pushes their `next_check_at` forward in one atomic statement.
- **Why:**
  - Any number of scheduler processes can run at once, and none of them checks the same monitor in the same interval, because `SKIP LOCKED` makes them skip each other's rows.
  - A crash after claiming costs at most one interval for the affected monitors. They are never lost or retried in a tight loop.
  - No Redis or queue is needed in phase 1.
- **Trade-off:** If a runner dies mid-tick, its claimed monitors miss one check. That is acceptable for uptime monitoring and much safer than double-probing a customer endpoint.

### ADR-003: Bounded concurrency with `task::map`

- **Decision:** Probes run concurrently, but never more than `MONITOR_CONCURRENCY` at once.
- **Why:** Unbounded fan-out would open thousands of sockets in a single tick and could look like a flood to the targets.
- **Detail:** `task::map` runs the futures inside the calling task. Dropping the tick therefore cancels every probe, and the futures need no `'static` bound. This is also why the tests can run the engine inside their transaction.

### ADR-004: Timeouts, retry and cancellation

- **Timeouts:**
  - Connecting has its own 5-second timeout.
  - Each attempt is bounded by the monitor's `timeout_ms`.
  - The whole probe has a hard deadline: `(timeout_ms + 500 ms) × 2`, enforced by `task::timeout`.
- **Retry:** Exactly one, 500 ms later, and only when no HTTP response arrived (DNS, TCP or TLS failure). A 5xx is a real answer from the server, so retrying it would hide genuine outages.
- **Cancellation:** Rust futures do nothing unless polled. When a deadline fires or the scheduler shuts down, dropping the future closes the socket. No thread is left running in the background.

### ADR-005: Headers only, never the body

The prober uses `.stream()` and reads only the status line and headers. Downloading bodies would let one monitored URL send gigabytes into PulseStack. Keyword checks (phase 2) will read a capped prefix instead.

### ADR-006: Incidents are derived from consecutive failures

- `failure_threshold` (default 2) sets how many failures in a row open an incident. A single dropped packet therefore doesn't page anyone.
- The incident's `started_at` is the time of the **first** failure in the streak, not the moment the threshold was crossed, so outage durations are honest.
- A partial unique index (`incidents_one_open_per_monitor`) guarantees at most one open incident per monitor, even if two runners race.

### ADR-007: Server-rendered props, client polling

- **Decision:** Pages get everything as Inertia props, and `usePoll` reloads them (every 15 s on the dashboard and monitor page, 30 s on project pages). Polling pauses while the tab is hidden.
- **Why:** WebSockets would add infrastructure in phase 1 for a page whose data changes at most every 30 seconds. Broadcasting is on the roadmap.

### ADR-008: Hand-rolled SVG charts

- **Decision:** The latency chart, heartbeat strip and check timeline are small React components that draw SVG or styled elements directly.
- **Why:** They are about 300 lines in total, need no chart dependency, use the theme tokens directly, and let keyboard and screen-reader behaviour be designed rather than inherited.

### ADR-009: The application clock is UTC

Laravel for Rust writes all times in UTC. sqlx starts every PostgreSQL session with `TimeZone=UTC`, so the `CURRENT_TIMESTAMP` column defaults agree with the application clock. Connect psql with `SET TIME ZONE 'UTC'` before inspecting timestamps by hand. The server default in this environment is Asia/Kuala_Lumpur.

## Rust concepts used, and why

- **Ownership instead of shared mutable state.**
  - `record(monitor, probe)` takes the `Monitor` by value. The type system makes it clear that the engine owns that row for the rest of the check.
  - The read side borrows (`&[u64]`), so no copies are made.
- **`async` and futures.** A future is a value describing work that runs only when polled. Bounded concurrency (`task::map`), deadlines (`task::timeout`) and cancellation (dropping the future) are composed from that one idea, with no thread management.
- **Enums for closed sets.**
  - `MonitorStatus` (`Pending | Up | Down`) and `outbound::Blocked` (`Scheme | Credentials | PrivateAddress(IpAddr) | …`) are exhaustive. A `match` that forgets a case does not compile.
  - The database stores the enum as text, and the model derive maps it.
- **`Result` and `?`.** Every fallible step returns `Result`. The engine records a failed probe as data (a `Probe` with `is_up: false` and a reason) rather than as an error. A real error, like a lost database connection, travels up with `?` and is reported.
- **Traits as seams.**
  - `PublicResolver` implements reqwest's `Resolve` trait to put the SSRF check inside DNS resolution itself.
  - `SafeUrl` implements Laravel's `ValidationRule`, so the same policy rejects bad URLs at the form.
- **Types as documentation.** `Option<i32>` for `status_code` says "a dead host has no status code", where 0 or -1 would be magic values. `Probe` has no constructor that skips classification.
- **Zero-cost abstraction.** The policy (`#[policy]`), validation (`#[laravel::input]`) and model (`#[model]`) macros generate plain Rust at compile time. Nothing about them is looked up at runtime.

## Preparing for the AI OS Command Center

The future Command Center integration needs three things, and phase 1 already shapes the code for each:

1. **A read API.** `actions/stats` already returns serializable structs (`MonitorRow`, `Bucket`, `Beat`) that do not depend on Inertia, so a token-authenticated JSON API can return them unchanged.
2. **Events to subscribe to.** "An incident opened" and "an incident resolved" happen in exactly two places in `actions/monitoring` (`fail` and `recover`). Phase 2 dispatches domain events there. Notifications, webhooks and the Command Center then all listen to the same events.
3. **Safe commands.** The Command Center may pause, resume or re-check monitors, through the same handlers and policies people use. It will never be able to run arbitrary commands on monitored machines, because PulseStack has no agent and no remote execution path, by design.
