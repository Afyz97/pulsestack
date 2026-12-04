# Roadmap

Each phase ends with the same gate before the next begins:

- fmt, clippy (`-D warnings`) and the full test suite pass;
- the frontend checks and build pass;
- a manual end-to-end run against the real scheduler is recorded in [testing.md](testing.md).

## Phase 1: Core engine and dashboard ✅ (2026-12-03)

Authentication, projects, HTTP monitors, the scheduled engine (claim with `SKIP LOCKED`, bounded concurrency, timeouts, retry, cancellation), response-time recording, incident detection and recovery, SSRF and DNS-rebinding protection, retention pruning, and an accessible interactive dashboard with light and dark themes.

## Phase 2: Tell people, and open the doors

The goal is to make incidents actionable, and to give the AI OS Command Center a safe way in.

1. **Domain events.** Dispatch `IncidentOpened` and `IncidentResolved` from `actions/monitoring::{fail, recover}`. Everything below listens to these.
2. **Notifications.** Email first (framework mail), then Slack and webhooks. Per-project channels, with a cool-down so a flapping endpoint doesn't send dozens of messages.
3. **Token API `/api/v1`** (see [api.md](api.md)). Hashed, scoped tokens. Read monitors, incidents and series; pause and resume as a sub-resource handler.
4. **Check types.** Expected status code, keyword present or absent (reading a capped body prefix), TLS certificate expiry, and TCP port open. Each is a variant of a `CheckKind` enum so `match` enforces handling.
5. **Hardening.**
   - A nonce-based Content-Security-Policy.
   - Optional domain verification (DNS TXT) before intervals under 60 s.
   - Audit log for monitor changes.
6. **Redis**, introduced only here: for the rate limiter and cache once more than one web process runs. The scheduler keeps PostgreSQL as its source of truth.

## Phase 3: Scale and depth

- **Rollups.** Hourly aggregate rows (`check_rollups`), so 7-day and 30-day charts and uptime stop scanning raw checks, and raw retention can shrink.
- **Separate probe worker binary**, reusing `services/prober` and `actions/monitoring` unchanged (see ADR-001). Run several of them; `SKIP LOCKED` already makes that safe.
- **Multi-region probing.** An outage is confirmed only when two or more regions agree, which removes false positives from a single network path.
- **Live updates** with broadcasting in place of polling.
- **Status pages.** A public, read-only page per project with uptime history.
- **Teams.** Shared projects with roles, extending the policies from "owner" to "member with permission".

## Phase 4: AI OS Command Center integration

PulseStack becomes a reliable sensor and actuator for the Command Center. It never becomes a remote shell.

- **Context feed.** A compact, typed summary for the Command Center: open incidents, recent latency anomalies and the probable cause (the stored error, status code and timing). It is built from `actions/stats`.
- **Event stream.** The same `IncidentOpened` and `IncidentResolved` events, delivered over a signed webhook or a WebSocket channel.
- **Bounded actions.** Pause, resume, check now, and acknowledge an incident. These go through the token API with the same policies a person is subject to, and every action is written to the audit log.
- **Anomaly hints.** Statistical baselines per monitor, such as a p95 that is 3σ above its 7-day norm, exposed as data the Command Center can reason about.
- **Explicitly out of scope:** executing commands on monitored machines, installing agents, or acting outside PulseStack's own records.
