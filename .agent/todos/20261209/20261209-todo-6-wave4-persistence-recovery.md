# Wave 4 — Persistence Integration, Close & Crash Recovery

> **Context (applies to all tasks):** All Rust/Cargo commands must execute inside a
> Linux container on the Alpine VM (host has no Rust/Cargo). Alpine VM running with
> the project at `/multi-time-counter`; Docker + Compose ONLY on the VM; agents use
> the `alpine-vm` MCP — `vm_status` first. Run checks via
> `docker compose -f /multi-time-counter/docker-compose.yml run --rm rust sh scripts/dev-checks.sh`.
> Depends on: Wave 3 (lifecycle UI). Authority: `.agent/project-info/brief.md`.

## Tasks

### Task 1: Reopen recompute (timers keep counting while app is closed) [DONE]

- All start/pause/resume/stop timestamps are persisted at the moment of the state
  change (already guaranteed by Wave 1/3 — verify and strengthen with integration
  tests).
- On app startup, elapsed time for every non-stopped timer is recomputed from the
  persisted timestamps; the UI shows running timers already advanced.

### Task 2: Crash checkpoint [DONE]

- The app periodically saves a checkpoint timestamp (every 5 minutes) while timers
  are running.
- The checkpoint is removed on clean exit.
- On startup: if a checkpoint exists and its diff time exceeds 5 minutes, show a
  pop-up offering to **restore running timers**; the mechanism refines the brief's
  crash-safety note (document the final chosen mechanism in `architecture.md`).

### Task 3: Exit behavior setting (data + logic) [DONE]

- Implement the exit-behavior setting storage (enabled by default = "notify before
  close") with the four options from the brief:
  1. Do nothing (close directly)
  2. Notify before close (confirm dialog) — default
  3. Pause all running timers
  4. Stop all running timers
- When the user tries to close the app while timers are running and the option is
  "notify", show a confirm dialog; options 3/4 apply their action automatically on
  close; option 1 closes directly.
- (UI settings controls for this option arrive in Wave 5; here the setting must be
  functional with the default value and persisted.)

### Task 4: Tests & docs [DONE]

- Unit/integration tests for recompute-after-restart and the checkpoint lifecycle
  (clock/time abstractions injected for testability).
- Container harness must pass; update `architecture.md` (recovery data flow) and
  `project-structure.md`.
