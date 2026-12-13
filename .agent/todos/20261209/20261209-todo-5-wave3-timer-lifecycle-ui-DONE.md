# Wave 3 — Full Timer Lifecycle UI (Actions, Backdating, Info Window)

> **Context (applies to all tasks):** All Rust/Cargo commands must execute inside a
> Linux container on the Alpine VM (host has no Rust/Cargo). Alpine VM running with
> the project at `/multi-time-counter`; Docker + Compose ONLY on the VM; agents use
> the `alpine-vm` MCP — `vm_status` first. Run checks via
> `docker compose -f /multi-time-counter/docker-compose.yml run --rm rust sh scripts/dev-checks.sh`.
> Depends on: Wave 2 (app shell + tabs). Authority: `.agent/project-info/brief.md`.
> **Front-end related wave** (frontend-specialist 4.1a / 4.5a apply to UI tasks).

## Tasks

### Task 1: Initial time (backdating) input [DONE]

- Before starting a NEW timer, the user can set an initial time (usually 00:00:00),
  editing any of HH/MM/SS.
- Behavior: backdated start — the stored start date is shifted back by the offset;
  elapsed time starts at the set value (validated domain rule from Wave 1).
- The input resets to 00:00:00 for each new timer.

### Task 2: Info window (per-timer second window) [DONE]

- An "info" button on each timer opens a second window with full details:
  name, comment, start ISO date/time, stop ISO date/time (if stopped), ALL
  pause/resume events with their ISO dates, timezone, hourly rate/cost when set.
- Name and comment are editable in the info window in ANY state; all other data is
  readonly, especially once stopped.

### Task 3: Visibility rules for timer data [DONE]

- Running timers: name + start ISO date always visible.
- Stopped timers: end ISO date always visible.
- Stopped timer rows in History are fully readonly except name and comment.

### Task 4: Debounce & action wiring polish [DONE]

- Ensure every lifecycle action (start with backdating, pause, resume, stop) is
  wired to the domain layer, persisted immediately, and buttons remain disabled
  for a few milliseconds after use to prevent accidental double-clicks.

### Task 5: Front-end spec + verification + docs [DONE]

- Front-end technical spec (4.1a) before UI implementation; front-end verification
  report (4.5a) after.
- Container harness must pass; update `.agent/project-structure.md` and
  `architecture.md` as needed.
