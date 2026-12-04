# PulseStack

PulseStack watches HTTP endpoints and tells you when they stop answering or slow down. You group endpoints into projects. A scheduler checks each one on its own interval and records the status code and response time. PulseStack opens an incident when a monitor fails its configured number of checks in a row, and closes it on the next success.

It is built with [Laravel for Rust](https://laravel.com/rust) 0.1.5, PostgreSQL, and an Inertia + React + TypeScript + Tailwind CSS v4 frontend.

![Dashboard](docs/screenshots/dashboard-light.png)

## What works today (phase 1)

- Registration, sign-in with rate limiting, and sign-out.
- Projects: create, rename, delete. Only the owner can see a project; anyone else gets a 404.
- Monitors: create, edit, pause, delete. You set the URL, interval (30 s to 24 h), timeout (1 to 30 s) and failure threshold (1 to 10).
- A scheduled health-check engine with bounded concurrency, timeouts, one retry on connection errors, and safe use across several runners.
- Response-time recording, with 24-hour, 7-day and 30-day uptime and latency charts.
- Incident detection and recovery.
- Outbound-request protection: PulseStack refuses private networks, localhost, cloud metadata addresses and credentials in URLs, and defends against DNS rebinding.
- A dashboard that refreshes itself, with heartbeat strips, an interactive latency chart and a check timeline you can explore with the keyboard. It supports light and dark themes and reduced motion.

## Running it locally (Windows + Laragon)

Requirements: Rust stable (MSVC), Node 22.18+ (tested on 26), and PostgreSQL (tested on 19). The `.env` file points `DATABASE_URL` at a `pulsestack` database.

```sh
cargo run -- migrate        # create the tables
npm install
npm run dev                 # web server, queue worker, scheduler and Vite together
```

`npm run dev` now also starts `schedule:work`, which runs the monitor checks every 10 seconds. Without the scheduler no checks happen.

If port 8000 is taken, set `SERVER_PORT` (and `APP_URL` to match) in `.env`.

| Setting | Default | Meaning |
| --- | --- | --- |
| `MONITOR_CONCURRENCY` | `20` | How many checks run at once in one scheduler tick |
| `MONITOR_RETENTION_DAYS` | `30` | How long individual check results are kept |

## Commands

| Task | Command |
| --- | --- |
| All Rust tests | `cargo test` |
| Lint Rust | `cargo clippy --all-targets -- -D warnings` |
| Format Rust | `cargo fmt` |
| Typecheck frontend | `npm run types:check` |
| Lint and format frontend | `npm run check` / `npm run check:fix` |
| Build frontend | `npm run build` |
| Run checks once by hand | `cargo run -- schedule:run` |

## Documentation

| Document | Covers |
| --- | --- |
| [Architecture](docs/architecture.md) | Module layout, how a check flows through the system, architecture decision records, and the Rust concepts used |
| [Database schema](docs/database.md) | Tables, constraints, indexes and the queries that depend on them |
| [Routes and contracts](docs/api.md) | Every route, its authorization, and the props each page receives |
| [Security](docs/security.md) | Threat model: SSRF, DNS rebinding, abuse, credential leakage |
| [Design system](docs/design.md) | Tokens, type, motion and accessibility rules for the UI |
| [Testing report](docs/testing.md) | What is tested, the latest results, and the manual verification run |
| [Roadmap](docs/roadmap.md) | Phases, including the AI OS Command Center integration |
