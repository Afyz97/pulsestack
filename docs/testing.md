# Testing report

**Run:** 2026-12-03, on Windows 11, Rust 1.100.1 (MSVC), laravel-rust 0.1.5, PostgreSQL 19, Node 26.

| Gate | Command | Result |
| --- | --- | --- |
| Rust format | `cargo fmt --check` | Pass |
| Rust lint | `cargo clippy --all-targets -- -D warnings` | Pass, 0 warnings |
| Rust tests | `cargo test` | **37 passed, 0 failed** |
| TypeScript | `npm run types:check` | Pass |
| Frontend lint and format | `npm run check` | Pass (23 files linted, 30 formatted) |
| Production build | `npm run build` | Pass |

Each feature test runs inside a transaction that is rolled back, so the suite needs a reachable PostgreSQL but leaves no data behind. Outbound HTTP is faked with `client::fake()` in every engine test, and the happy-path test also calls `prevent_stray_requests()` to prove the engine requests exactly the monitored URL. The only real network operation is the resolver test's lookup of `localhost`.

## Suites

### Unit: `src/support/outbound.rs` (4 tests): SSRF policy

- Public IPv4 and IPv6 addresses are allowed.
- Every internal range in [security.md](security.md) is blocked, including IPv4-mapped and NAT64 forms.
- Only `http` and `https` are allowed. Credentials, `localhost` and internal suffixes are refused.
- Obfuscated literals (`2130706433`, `0x7f.0.0.1`, `017700000001`, `[::ffff:7f00:1]`) are normalised and then blocked.

### Engine: `tests/monitoring.rs` (10 tests)

| Test | Proves |
| --- | --- |
| `due_monitors_are_checked_and_marked_up` | The claim, probe and record path works; status becomes up and `next_check_at` moves forward |
| `a_claimed_monitor_is_not_checked_again_until_its_next_interval` | The claim is atomic: a second tick finds nothing until the interval passes |
| `paused_and_not_yet_due_monitors_are_skipped` | Paused and future monitors send no requests |
| `an_incident_opens_only_once_the_failure_threshold_is_reached` | Threshold logic; `started_at` equals the first failure; no duplicate incident |
| `a_successful_check_resolves_the_open_incident` | Recovery resets failures and closes the incident |
| `connection_failures_are_retried_once_but_error_responses_are_not` | Retry policy: 2 requests for a connection error, 1 for a 500 |
| `a_dead_host_is_recorded_as_down_with_its_reason` | Errors are captured as data, not lost |
| `the_prober_refuses_private_targets_without_sending_anything` | The prober re-checks the URL itself, as defence in depth |
| `the_resolver_refuses_hostnames_that_resolve_to_private_addresses` | The DNS-rebinding guard, tested with real resolution of `localhost` |
| `old_check_results_are_pruned` | Retention deletes only rows older than the cutoff |

### HTTP feature tests

**`tests/auth.rs` (8 tests):**

- Guests are redirected to login, and both auth pages render.
- Registration works, normalising the email to lowercase.
- A duplicate email and mismatched passwords are both rejected.
- Login and logout work.
- A wrong password gives a generic error.
- Throttling returns 429 after 5 failed attempts.
- The security headers are present.

**`tests/projects.rs` (6 tests):**

- Each user sees only their own projects.
- Create and validate a project.
- The project page lists its monitors with heartbeats.
- A stranger gets 404 on show, update and delete.
- The owner can rename and delete; deletion cascades to monitors.

**`tests/monitors.rs` (8 tests):**

- Create a monitor, and confirm a new monitor is due immediately.
- Ten SSRF and invalid URLs are rejected at the form: localhost, `127.0.0.1`, the metadata IP, `10/8`, `[::1]`, a decimal IP, `metadata.google.internal`, credentials, `ftp:` and `javascript:`.
- Interval, timeout and threshold bounds are enforced.
- A stranger gets 404 on show, edit, update and delete, and on creating in someone else's project.
- The range filter works, with a fallback for bad values.
- The owner can edit, pause and delete.
- Creating beyond the 50-monitor limit returns 403.
- The dashboard is scoped to the owner.

**`tests/api.rs` (1 test):** the scaffold's `/api/version`.

## Manual end-to-end verification

The real server (`SERVER_PORT=8077`) and `schedule:work` were run against the development database and driven in Chromium through Playwright.

| Step | Observed |
| --- | --- |
| Register through the form | Redirected to `/dashboard`, "Nothing is being watched yet." |
| Create the project "Public web" | Redirected to the project page; toast shown |
| Add a monitor for `http://169.254.169.254/latest/meta-data/` | Rejected inline: "169.254.169.254 is not a public address, so it can't be monitored." Nothing stored. |
| Add `https://example.com/`, `https://httpbin.org/status/503` and an unresolvable host, each at 30 s | All created. The **first check ran in the same second** as creation. |
| Watch the scheduler for about 3 minutes | `Checked due monitors checked=3` every 30 s; the ticks in between found nothing due |
| Inspect `checks` | example.com: 200 in 14–79 ms. httpbin: 503, "Responded with HTTP 503 Service Unavailable". Dead host: "No such host is known. (os error 11001)". |
| Inspect `incidents` | Two open incidents, each with `started_at` exactly equal to the monitor's first failed check |
| Dashboard | "2 of 3 monitors are down.", 33.33% uptime, heartbeat strips, incident rail |
| Monitor page, dark theme | Chart, uptime cards and timeline render. ← moves the selection and updates the details. |
| Edit and pause through the form (JSON body) | "Monitor saved." toast; page shows Paused; no further checks for that monitor |
| 390px viewport | Single column, heartbeats on their own row, nav fits |

## Issues found and fixed during verification

| Issue | Fix |
| --- | --- |
| Tabular figures (`tnum`) in Schibsted Grotesk also widen `.` and `,`, which put visible gaps in "33 . 33%" | Removed the feature; proportional figures read correctly |
| Chart showed nothing when every data run was a single bucket (fresh monitors) | Isolated points are drawn as dots |
| Axis labels collided on narrow screens | 3 ticks below 480px of plot width |
| The logo link had no accessible name on mobile | Label is visually hidden instead of `display: none` |
| Suspected: the `CURRENT_TIMESTAMP` default might be in server-local time (+8 h) | Disproved. sqlx sets `TimeZone=UTC` per session, and a mutation test confirmed the regression assertion. Documented as ADR-009. |
| Port 8000 was occupied by an unrelated PHP server | Used `SERVER_PORT`; documented in the README |

## Not yet covered

- Load: thousands of monitors per tick. The claim query and bounded concurrency are designed for it, but it has not been benchmarked.
- Browser tests are not automated in CI. The Playwright run above was manual.
- Several schedulers running at once. `SKIP LOCKED` is the mechanism, and the single-runner tests prove the claim moves `next_check_at`; a true parallel test needs two database connections outside the test transaction.
