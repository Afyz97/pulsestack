# Security

PulseStack makes outbound HTTP requests to URLs its users type in. That makes it a ready-made **server-side request forgery (SSRF)** tool unless every request is constrained. This document covers what is defended, where, and what is still out of scope.

## Threats and controls

| Threat | Control | Where |
| --- | --- | --- |
| Monitoring internal services (`http://10.0.0.5/admin`, `http://localhost:5432`) | URL policy refuses private, loopback, link-local and reserved hosts | `support/outbound.rs`, at save time and before every probe |
| Cloud metadata theft (`169.254.169.254`, `metadata.google.internal`) | Link-local range blocked; `.internal` names refused | same |
| Obfuscated IPs (`2130706433`, `0x7f.0.0.1`, `017700000001`, `[::ffff:127.0.0.1]`) | The URL is parsed by the WHATWG `url` crate, which normalises these forms to an IP before the check. IPv4-mapped, NAT64 and 6to4 IPv6 addresses are unwrapped and checked as IPv4. | `outbound::is_public` |
| **DNS rebinding** (a name resolves to a public IP at save time and to `127.0.0.1` later) | `PublicResolver` resolves every probe itself and refuses the **whole** answer if any address is private. The connection is then made to exactly the vetted addresses, so there is no second lookup to rebind between check and use. | `services/prober.rs` |
| Redirect to an internal URL | A custom redirect policy re-runs the URL policy on every hop, with at most 5 hops | `prober::redirect_policy` |
| Requests leaving through a system proxy | `no_proxy()`, so the vetted address is the address connected to | `Prober::new` |
| Credential leakage | URLs with `user:pass@` are refused. Phase 1 has no custom request headers. Errors are stored as a short reason, never with response bodies or request headers. | `outbound::check_url`, `prober::attempt` |
| Resource exhaustion through a monitored URL | Bodies are never read; only headers are streamed. Each attempt has its own timeout, plus a hard overall deadline. | `prober::attempt`, `probe` |
| Using PulseStack to flood a third party | 30-second minimum interval (form and DB CHECK), 50 monitors per account, bounded concurrency per runner, one retry at most, and an identifying `User-Agent: PulseStack/<version> (uptime monitor)` | `MonitorForm`, migration, `MonitorPolicy`, config |
| Reading or editing another user's data | Policies on every project and monitor route, answering 404; list queries are scoped to `user.projects()` | `models/*`, handlers |
| Credential stuffing | Login throttled at 30 per minute per IP, plus 5 failed attempts per email and IP; registration at 5 per minute | `routes/web.rs`, `sessions::store` |
| Session theft or fixation | Session regenerated on login, invalidated on logout, history encrypted (`encrypt_history`) and cleared on logout | `sessions.rs`, `HandleInertiaRequests` |
| Clickjacking, MIME sniffing, referrer leakage | `X-Frame-Options: DENY`, `X-Content-Type-Options: nosniff`, `Referrer-Policy: strict-origin-when-cross-origin`, and a restrictive `Permissions-Policy` | `middleware/security_headers` |
| CSRF | Framework `PreventRequestForgery` (Sec-Fetch-Site check, with the XSRF token as fallback) | framework |
| Remote code execution on monitored machines | **Not possible by design.** PulseStack has no agent, no SSH, and no command runner. It only sends HTTP `GET` requests. | architecture |

## The blocked address space

**IPv4:**

| Range | What it is |
| --- | --- |
| `0.0.0.0/8` | "This network" |
| `10/8`, `172.16/12`, `192.168/16` | Private |
| `100.64/10` | Carrier-grade NAT |
| `127/8` | Loopback |
| `169.254/16` | Link-local, including cloud metadata |
| `192.0.0/24` | IETF protocol assignments |
| `192.0.2/24`, `198.51.100/24`, `203.0.113/24` | Documentation |
| `192.88.99/24` | 6to4 relay |
| `198.18/15` | Benchmarking |
| `224/4` | Multicast |
| `240/4` and broadcast | Reserved |

**IPv6:**

| Range | What it is |
| --- | --- |
| `::`, `::1` | Unspecified, loopback |
| `fc00::/7` | Unique local |
| `fe80::/10` | Link-local |
| `fec0::/10` | Site-local |
| `ff00::/8` | Multicast |
| `2001:db8::/32` | Documentation |
| `2001::/23` | IETF protocol assignments |
| `100::/64` | Discard |
| `::ffff:0:0/96`, `64:ff9b::/96`, `2002::/16` | Contain an IPv4 address, which is checked against the IPv4 rules |

**Hostnames:** `localhost`, single-label names, and anything ending in `.localhost`, `.local`, `.internal`, `.home.arpa`, `.lan` or `.intranet`.

## Defence in depth: why the URL is checked three times

1. **On save** (`SafeUrl` validation rule), so the user gets a clear error and bad URLs never enter the database.
2. **Before every probe** (`check_url` in `Prober::probe`). Rows can change outside the form, and the policy may get stricter over time.
3. **At connect time** (`PublicResolver` and the redirect policy). This is the only check that sees what a hostname *currently* resolves to, which is what defeats DNS rebinding.

## Known limits (accepted for phase 1)

- **Ownership of a target is not verified.** Anyone can monitor any public URL. The interval floor, account cap and identifying User-Agent keep that low-impact. Phase 2 adds optional domain verification before short intervals or high concurrency are allowed.
- **No Content-Security-Policy yet.** The fonts CDN and Vite dev server need a nonce-based policy (phase 2).
- **Responses are not inspected.** When keyword checks arrive, response bodies will be read with a hard byte cap and never shown as HTML.
