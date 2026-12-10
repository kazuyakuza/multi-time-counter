# Wave 2 — egui App Shell & Tabs

> **Context (applies to all tasks):** All Rust/Cargo commands must execute inside a
> Linux container on the Alpine VM (host has no Rust/Cargo). Alpine VM running with
> the project at `/multi-time-counter`; Docker + Compose ONLY on the VM; agents use
> the `alpine-vm` MCP — `vm_status` first. Run checks via
> `docker compose -f /multi-time-counter/docker-compose.yml run --rm rust sh scripts/dev-checks.sh`.
> Depends on: Wave 1 (domain + persistence). Authority: `.agent/project-info/brief.md`.
> **Front-end related wave**: UI/egui work — the Critical Workflow applies the
> frontend-specialist steps (4.1a spec, 4.5a verification) to its UI tasks.

## Tasks

### Task 1: Main window shell [DONE]

- Replace the Wave 0 placeholder window with the real `eframe` app shell
  (`src/app/`): fixed app title, resizable window, single-window UI (info window
  is added in Wave 3).
- Structure the UI in modules so vertical/horizontal layout switching (Wave 5) can
  re-render the same content in a different arrangement.

### Task 2: Three-tab skeleton [DONE]

- Tabs: **Running**, **History**, **Settings** (top-level, per brief).
- Running tab: list of non-stopped timers (running + paused). History tab: list of
  stopped timers, read-only. Settings tab: empty placeholder (implemented Wave 5).

### Task 3: Create-timer and single-timer card [DONE]

- "New timer" action creating a timer (persisted via the Wave 1 layer). Per the
  Wave 1 lifecycle note, creation IS the start action: a new timer goes directly
  into the `running` state (backdating input arrives in Wave 3; without it the
  stored start date is the creation moment).
- Timer card: name (default ISO date/time when not set), live HH:MM:SS elapsed
  readout, start ISO date/time always visible while running; state-valid action
  buttons only (running → pause/stop; paused → resume/stop), with a short
  debounce (a few milliseconds) disabling buttons right after use.
- Buttons wire to the Wave 1 domain/persistence layer; no direct DB writes from UI.

### Task 4: Live ticking [DONE]

- Running timers update their elapsed readout continuously (egui repaint on
  tick); paused timers show their frozen value.

### Task 5: Front-end spec + verification + docs [DONE]

- Produce the front-end technical spec (4.1a) before implementing the UI tasks,
  and the front-end verification report (4.5a) after implementation.
- Update `.agent/project-structure.md`, `architecture.md`, and add an egui UI
  conventions note to `docs/` for future waves (tabs, card structure, debounce).
