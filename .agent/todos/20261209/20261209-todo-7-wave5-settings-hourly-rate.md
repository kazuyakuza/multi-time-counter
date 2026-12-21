# Wave 5 — Settings Tab, Hourly Rate Mode & Layout Orientation

> **Context (applies to all tasks):** All Rust/Cargo commands must execute inside a
> Linux container on the Alpine VM (host has no Rust/Cargo). Alpine VM running with
> the project at `/multi-time-counter`; Docker + Compose ONLY on the VM; agents use
> the `alpine-vm` MCP — `vm_status` first. Run checks via
> `docker compose -f /multi-time-counter/docker-compose.yml run --rm rust sh scripts/dev-checks.sh`.
> Depends on: Wave 4 (recovery + exit behavior). Authority: `.agent/project-info/brief.md`.
> **Front-end related wave** (frontend-specialist 4.1a / 4.5a apply to UI tasks).

## Tasks

### Task 1: Settings tab UI [DONE]

- Implement the Settings tab (currently placeholder) with controls for:
  - HH/SS segment visibility: user may hide or show the HH (hours) and SS (seconds)
    segments of the time display, but NEVER both at once — MM is always shown;
    enforce the invariant in the UI (e.g. disabling the second toggle) AND in the
    domain type from Wave 1.
  - Layout orientation: vertical list (default) or horizontal list.
  - Exit behavior selector (the four options from Wave 4, default "notify").
  - Hourly rate mode toggle + default money symbol + default hourly rate (shown
    when the mode is enabled).
  - An "About" section at the END of the Settings tab showing the app version on
    a single read-only line: `TempusDeck v<version>`, where `<version>` is the
    Cargo package version read via `env!("CARGO_PKG_VERSION")` — implemented as
    part of Wave 5 (the between-waves bump policy means a 0.x.y version exists
    and is displayed before MVP 1.0.0; do not wait for 1.0.0).
  - Settings are saved in a FILE next to the .exe (portable settings file beside
    the executable), in addition to the SQLite `settings` table. The final
    mechanism (file name/format, path resolution relative to the exe, precedence
    vs the DB `settings` table) is decided in the Wave 5 4.1 plan, not in this
    TODO.

### Task 2: Layout orientation applies to the whole app [DONE]

- The vertical/horizontal setting re-renders the ENTIRE app — Running and History
  lists AND the Settings tab — in the chosen arrangement; the user repositions or
  resizes the app window to best fit his workspace (window geometry handled by
  the user, not persisted layouts).
- Wave 2 modules must already support this switch; complete and verify it here.

### Task 3: Hourly rate mode (per-timer behavior) [DONE]

- Mode is an app setting, OFF by default; when enabled, a default symbol and
  default hourly rate are configured in settings (generic money symbol, not a
  real currency).
- When the mode is active and the user starts a timer: the rate is pre-filled with
  the default value; the user may uncheck rate use and/or modify the rate FOR THAT
  timer at start time. The rate is IMMUTABLE afterwards.
- If unchecked, the timer has NO rate and displays no rate/cost at all, even while
  the mode stays enabled.
- Timers with a rate show it next to the start ISO date together with the live
  total = rate × current counted time; the rate/cost also appears in the info
  window.
- Enabling/disabling the mode NEVER removes rate properties or totals from
  running or historical timers where they were set.

### Task 4: Front-end spec + verification + tests + docs [DONE]

- Front-end technical spec (4.1a) before UI implementation; front-end verification
  report (4.5a) after.
- Unit tests for the settings invariants (never-both-hidden; rate immutability;
  mode toggle preserving existing rate data).
- Container harness must pass; update `architecture.md` and `project-structure.md`.
