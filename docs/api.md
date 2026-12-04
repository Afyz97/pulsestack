# Routes and contracts

PulseStack's phase 1 interface is a set of Inertia pages. Each page request returns a component name and typed props, and each form posts back to a resource route. The TypeScript mirror of every payload is in `resources/js/types/index.ts`.

All routes below are in the `web` group, which provides sessions, CSRF protection (an `XSRF-TOKEN` cookie sent back as `X-XSRF-TOKEN` by the Inertia client), Inertia, and the `security_headers` middleware.

## Authorization model

- A guest who requests an authenticated page is redirected to `/login`.
- **Ownership:** a project belongs to one user. Policies answer every request for someone else's project or monitor with **404**, never 403, so ids reveal nothing about other accounts.
- **Monitor limit:** creating a monitor beyond 50 per account returns **403** with the message "Accounts are limited to 50 monitors."

## Guest routes

| Method | URI | Handler | Notes |
| --- | --- | --- | --- |
| ANY | `/` | redirect | To `/dashboard` |
| GET | `/login` | `sessions::create` | Renders `Auth/Login` |
| POST | `/login` | `sessions::store` | Rate-limited twice: 30 per minute per IP across all logins, plus 5 failed attempts per email and IP before a 429 |
| GET | `/register` | `registrations::create` | Renders `Auth/Register` |
| POST | `/register` | `registrations::store` | 5 per minute per IP |

**POST /login** body:

```json
{ "email": "you@example.com", "password": "…", "remember": true }
```

- On success the session is regenerated and the response redirects to the intended URL, or `/dashboard`.
- On failure the response redirects back with `errors.email`. The message never says whether the email exists.

**POST /register** body:

```json
{ "name": "…", "email": "…", "password": "…", "password_confirmation": "…" }
```

The password needs at least 8 characters. The email must be unique, and is lowercased before saving.

## Authenticated routes

| Method | URI | Handler | Authorization |
| --- | --- | --- | --- |
| DELETE | `/logout` | `sessions::destroy` | Signed in |
| GET | `/dashboard` | `dashboard::show` | Signed in; shows only owned monitors |
| GET | `/projects` | `projects::index` | Signed in; shows only owned projects |
| POST | `/projects` | `projects::store` | Signed in |
| GET | `/projects/{project}` | `projects::show` | `ProjectPolicy::view` |
| PUT/PATCH | `/projects/{project}` | `projects::update` | `ProjectPolicy::update` |
| DELETE | `/projects/{project}` | `projects::destroy` | `ProjectPolicy::delete` |
| GET | `/projects/{project}/monitors/create` | `monitors::create` | `MonitorPolicy::create` (owner, and under the limit) |
| POST | `/projects/{project}/monitors` | `monitors::store` | `MonitorPolicy::create` |
| GET | `/monitors/{monitor}` | `monitors::show` | `MonitorPolicy::view` |
| GET | `/monitors/{monitor}/edit` | `monitors::edit` | `MonitorPolicy::update` |
| PUT/PATCH | `/monitors/{monitor}` | `monitors::update` | `MonitorPolicy::update` |
| DELETE | `/monitors/{monitor}` | `monitors::destroy` | `MonitorPolicy::delete` |

Monitors are a **shallow** nested resource. They are created under a project, and every other route addresses them directly by id.

### Request bodies

**Project** (`ProjectForm`):

```json
{ "name": "Payments", "description": "Checkout and billing APIs" }
```

| Field | Rules |
| --- | --- |
| name | required, at most 100 characters |
| description | optional, at most 1000 characters |

**Monitor** (`MonitorForm`):

```json
{
  "name": "Checkout API",
  "url": "https://api.example.com/health",
  "interval_seconds": 60,
  "timeout_ms": 10000,
  "failure_threshold": 2,
  "is_paused": false
}
```

| Field | Rules |
| --- | --- |
| name | required, at most 100 characters |
| url | required, at most 2048 characters, `SafeUrl` (see [security.md](security.md)) |
| interval_seconds | 30–86400 |
| timeout_ms | 1000–30000 |
| failure_threshold | 1–10 |
| is_paused | boolean, defaults to false |

A validation failure redirects back with `errors.<field>`. A successful write redirects to the resource and flashes `toast` (for example "Monitor saved.").

## Page props

| Component | Props |
| --- | --- |
| `Dashboard` | `monitors: MonitorRow[]` (sorted down, then pending, then up; each with `project`), `incidents: Incident[]` (latest 8, each with `monitor`), `latency: Bucket[]` (all monitors, 24 h in 30-minute buckets), `projects: number` |
| `Projects/Index` | `projects: Project[]` (each with `monitors`) |
| `Projects/Show` | `project: Project`, `monitors: MonitorRow[]` |
| `Monitors/Create` | `project: Project` |
| `Monitors/Edit` | `monitor: Monitor`, `project: Project` |
| `Monitors/Show` | `monitor`, `project`, `range: "24h" \| "7d" \| "30d"` (from `?range=`; an unknown value falls back to `24h`), `series: Bucket[]`, `uptime: { "24h", "7d", "30d": number \| null }`, `checks: Check[]` (latest 60, newest first), `incidents: Incident[]` (latest 20) |
| `Error` | `error: { status, message }` |

Shared on every page: `name` and `auth.user` (`{ id, name, email }` or `null`). The password hash and remember token are never serialized.

### Shapes

```ts
MonitorRow = Monitor & { uptime_24h: number | null; beats: Beat[] }   // beats: up to 40, oldest first
Beat       = { is_up: boolean; response_time_ms: number | null; checked_at: string }
Bucket     = { at: string; avg_ms: number | null; max_ms: number | null; checks: number; failures: number }
Check      = { id; monitor_id; is_up; status_code: number | null; response_time_ms: number | null; error: string | null; checked_at }
Incident   = { id; monitor_id; cause; started_at; resolved_at: string | null; monitor?: Monitor }
```

- Timestamps are RFC 3339 strings in UTC, such as `2026-12-03T22:46:30.708596Z`.
- `uptime` values are ratios from 0 to 1. `null` means there were no checks in the period.

## Planned JSON API (phase 2)

The AI OS Command Center and other integrations will use a token-authenticated `/api/v1`. It reuses the same policies and the same `actions/stats` functions, so the numbers always match the UI.

| Method | URI | Purpose |
| --- | --- | --- |
| GET | `/api/v1/monitors` | `MonitorRow[]` |
| GET | `/api/v1/monitors/{id}` | Monitor, uptime, series |
| GET | `/api/v1/incidents?open=true` | Open incidents |
| POST | `/api/v1/monitors/{id}/pause` | Sub-resource handler (`monitors::pause::store` / `destroy`) |

Tokens will be scoped (`read`, `write`), hashed at rest, and shown only once.
