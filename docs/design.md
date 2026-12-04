# Design system

## About "Velunex UI"

The brief asked to follow Velunex UI principles "where available". No public design system by that name could be found, so PulseStack uses the small token system below. It follows the same principles the brief lists: semantic tokens, floating navigation, meaningful motion, and accessibility. Two published references informed it:

- [Refactoring UI notes](https://rjseymour66.github.io/webdev/refactoring-ui/), for hierarchy, spacing and colour.
- [Vetra UI design system](https://flyfishxu.github.io/vetra-ui/design-system/overview), for the token structure.

If Velunex UI material becomes available, it maps onto the token layer without component changes.

## Direction

An uptime monitor is a **survey instrument**, so the visual language is a pen trace on graph paper.

- Cool blue-grey paper and navy ink.
- One cobalt *signal* colour for measurements.
- Three status colours that mean only one thing each: **up**, **down** and **pending**.

The one memorable moment is the dashboard opening. A large sentence states the situation in words ("2 of 3 monitors are down."), and the 24-hour latency trace draws itself once below it. Everything else is quiet: rows and hairlines, not a wall of identical cards.

![Monitor page, dark theme](screenshots/monitor-dark.png)

## Tokens

All defined in `resources/css/app.css`. Components use only the semantic names (`bg-paper`, `text-muted`, `bg-down-soft` and so on). A theme is one block of CSS variables.

| Token | Light | Dark | Used for |
| --- | --- | --- | --- |
| `paper` | `#eef2f6` | `#0f1726` | Page background |
| `surface` | `#ffffff` | `#16213a` | Panels, rows, inputs |
| `sunken` | `#e3e9f0` | `#0b1220` | Active nav item, segmented controls, empty slots |
| `ink` | `#14213d` | `#e6ecf5` | Text |
| `muted` | `#55657c` | `#97a6bc` | Secondary text (≥ 4.5:1 on paper) |
| `line` / `grid` | `#d3dce6` / `#dfe6ee` | `#26334d` / `#1c2840` | Hairlines and graph paper |
| `signal` | `#2f4bd8` | `#8b9dff` | Measurements, primary actions, focus ring |
| `up` | `#0b7a5d` | `#3ccb9b` | Healthy |
| `down` | `#c8352a` | `#ff7a6e` | Failing (the only alarm colour) |
| `pending` | `#8f5d0e` | `#e8b04b` | Waiting for a first result |
| `*-soft` | about 10–15% alpha | | Badge and band backgrounds |

Also defined:

- `shadow-float`, used only on floating layers (the nav, toasts, the chart readout).
- `text-axis`, for chart labels.
- `bg-graph`, the graph-paper texture.

**Type:** Schibsted Grotesk for everything, from 400 to 800. Headlines use 800 with tight tracking, and the dashboard sentence is the largest type in the product. URLs are the only monospace text, because a URL is literal input.

## Components

| Component | File | Behaviour |
| --- | --- | --- |
| Floating nav | `layouts/AppLayout.tsx` | Sticky, translucent pill. Current section is marked with `aria-current`. Theme toggle (`aria-pressed`) saves the choice, and an inline script in `app.html` applies it before first paint. |
| Toast | same | Reads `flash.toast`, announced through `role="status"`, disappears after 4.5 s |
| Status dot and badge | `components/Status.tsx` | Down dots pulse. Colour is always paired with text or an accessible name. |
| Heartbeat strip | `components/Heartbeat.tsx` | The last 40 checks: height is latency, colour is outcome. Exposed as one image with a summary ("Last 40 checks: 38 up, 2 down"). |
| Latency chart | `components/LatencyChart.tsx` | SVG average-latency line over a min–max band, with failure periods tinted red. Pointer **and** keyboard (←/→/Home/End/Esc) move a readout. The summary is in the `figcaption`. The line draws once per range change, not on every poll. |
| Check timeline | `pages/Monitors/Show.tsx` | A listbox of the latest 60 checks with roving tabindex. Arrow keys move the selection, and the details panel below updates through `aria-live`. |
| Incident rail | `components/IncidentList.tsx` | Vertical timeline. Open incidents are red and show their running duration. |

## Motion

There is one orchestrated moment, the trace drawing in. Everything else answers a user action: the toast rising, a hovered heartbeat bar growing, a pressed button scaling to 98%.

`prefers-reduced-motion: reduce` collapses every animation and transition to an instant change. The data stays the same; only the movement goes.

## Accessibility checklist (applied)

- A "Skip to content" link, plus landmarks and labelled sections.
- Visible 2px signal-colour focus ring on everything focusable.
- Every input has a `<label>`. Errors and hints are linked with `aria-describedby`, and invalid fields set `aria-invalid`.
- Status is never colour-only.
- Charts have text summaries and keyboard access.
- Body text and status text meet 4.5:1 contrast in both themes.
- Layout works from 320px wide. On small screens the monitor rows put the heartbeat on its own line, and the chart axis drops to 3 ticks.
- Delete actions take two steps (the button changes to "Delete project and its monitors" before it acts) rather than using a browser `confirm()`.
