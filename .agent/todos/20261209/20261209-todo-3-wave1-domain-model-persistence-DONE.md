# Wave 1 — Timer Domain Model & SQLite Persistence Core

> **Context (applies to all tasks):** All Rust/Cargo commands must execute inside a
> Linux container on the Alpine VM (host has no Rust/Cargo). Alpine VM running with
> the project at `/multi-time-counter`; Docker + Compose ONLY on the VM; agents use
> the `alpine-vm` MCP — `vm_status` first. Run checks via
> `docker compose -f /multi-time-counter/docker-compose.yml run --rm rust sh scripts/dev-checks.sh`.
> Depends on: Wave 0 (skeleton + harness). Authority for requirements: `.agent/project-info/brief.md`.

## Tasks

### Task 1: Timer domain model (framework-free, `src/domain/`) [DONE]

- Timer entity with properties: name (optional; default = ISO date/time of creation),
  comment (optional), start/stop ISO timestamps, timezone captured at start,
  hourly rate (optional, immutable once set), pause/resume event list, state.
- State machine with exactly the allowed transitions: running → paused | stopped;
  paused → running (resume) | stopped; stopped is final. Any other transition is a
  domain error (typed, explicit error types; no panics).
- Lifecycle note: a timer is CREATED directly in the `running` state — "start" is
  the creation action; there is no pre-start stored state. Backdating is applied
  at creation time (Wave 3 adds the UI input for it).
- Elapsed time computed from persisted timestamps (start + accumulated paused
  spans), never from an in-memory counter — app close/crash safe by design.
- Backdating support: an initial-time offset (HH/MM/SS) shifts the stored start
  date back so elapsed time starts at the offset value.
- Timezone rule: each timer keeps the local timezone captured at start, even if
  the machine's timezone later changes (per-timer property).

### Task 2: Time formatting helpers [DONE]

- Format any timer value as HH:MM:SS with configurable visibility of the HH and SS
  segments (MM always shown; HH and SS never hidden together — enforce with a
  validated segment-visibility type, not just an if).
- ISO date/time formatting/parsing helpers for storage and display.

### Task 3: SQLite persistence layer (`src/persistence/`) [DONE]

- `rusqlite` with the `bundled` feature; database file located in a
  platform-appropriate local data dir (no cloud, no sync).
- Schema: `timers` (id, name, comment, state, start/stop timestamps, timezone,
  initial offset, hourly rate nullable, currency symbol nullable),
  `timer_events` (timer id, event type: started/paused/resumed/stopped, ISO
  timestamp), `settings` (key/value), `checkpoint` (single-row state snapshot
  used in Wave 4).
- Typed storage errors; all writes are timestamp-accurate at the moment of the
  state change.
- Unit tests for storage round-trips (in-memory SQLite) run inside the container
  harness.

### Task 4: Domain unit tests [DONE]

- Tests covering: state transition legality (each allowed and each forbidden
  transition), multiple pause/resume cycles recorded, elapsed-time computation
  across pauses (including backdated starts), name/comment editability rules
  (editable in all states; everything else readonly once stopped), segment
  visibility invariant (never both HH and SS hidden).
- Container harness must pass (`ALL CHECKS PASSED`) before wave completion.

### Task 5: Documentation & info updates [DONE]

- Update `.agent/project-structure.md`, `.agent/project-info/architecture.md`
  (replace planning-draft notes for domain/persistence with the real map), and
  `docs/` if a user-facing build/usage change occurred.
