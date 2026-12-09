# Architecture

> **Status: planning-stage draft.** No implementation exists yet. This file will be
> updated after Wave 0/1 land with the real module map. The source of truth for scope
> is `brief.md`.

## Planned Module Map (src/)

- `main.rs` — app entry; boots the egui native window and the persistence layer.
- `domain/` (planned) — timer model and pure business logic, framework-free:
  - Timer entity: name, comment, start/stop timestamps, timezone, hourly rate
    (optional), pause/resume event list, state machine (running → paused → stopped;
    only valid transitions allowed).
  - Elapsed-time computation from persisted timestamps (not accumulated counters).
  - Backdating: an initial-time offset shifts the stored start date back.
- `persistence/` (planned) — SQLite via `rusqlite`: timers, events, settings,
  crash-checkpoint. All timestamps are persisted at state changes.
- `app/` (planned) — egui UI: main window with Running / History / Settings tabs,
  per-timer cards, info window, dialogs (exit confirm, restore prompt).
- `settings/` (planned) — time-segment visibility (HH/SS never both hidden),
  layout orientation, exit behavior, hourly rate mode defaults.

## Data Flow

1. User action (button) → domain command → state transition + event row.
2. Timestamps are written to SQLite at every state change; elapsed time is always
   recomputed from stored timestamps (app close/crash safe).
3. Crash checkpoint: saved every 5 minutes, removed on clean exit; on startup a
   checkpoint older than 5 minutes triggers the restore prompt.
4. UI reads state from the domain/persistence layer each frame (immediate mode).

## Boundary Rules

- The domain layer must not depend on egui or rusqlite types (testable in isolation).
- UI never mutates the database directly — always through the persistence interface.
- Timezone: captured per timer at start; running timers keep their initial timezone
  even if the machine's timezone changes.

## Critical Paths

- Timer lifecycle correctness (state machine + event recording) — Wave 1/3.
- Crash/close recovery (checkpoint + recompute) — Wave 4.
- Settings invariants (segments never both hidden; rate immutability) — Wave 5.
