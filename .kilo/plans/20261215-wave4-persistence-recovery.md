# Global Plan — Wave 4: Persistence Integration, Close & Crash Recovery

> **Source TODO:** `.agent/todos/20261209/20261209-todo-6-wave4-persistence-recovery.md`
> **Format:** Pattern C — `# Title` → `## Tasks` → four `###` headings = **4 tasks**.
> **Date:** 2026-12-15 · **Branch:** `feat/wave4-persistence-recovery` · **Version:** bump per the between-waves policy (0.2.0 → 0.3.0, minor for a feature wave).

## Environment Constraints (applies to ALL tasks)

- Host is Windows with NO Rust/Cargo. **Every** cargo/cargo-fmt/clippy command runs
  inside a Docker container on the Alpine VM via the `alpine-vm` MCP tools
  (`vm_status` first, then `vm_run_command` with allowlisted `docker` prefix):
  `docker compose -f /multi-time-counter/docker-compose.yml run --rm rust sh scripts/dev-checks.sh`
- Container pin `rust:1.99.1-bookworm`; VM share `/multi-time-counter`; exit code is
  authoritative (cargo stderr may be missing from MCP capture); logs under
  `logs/checks/` (gitignored).
- Gate: any `src/` change must pass `scripts/dev-checks.sh` (fmt-check, check, test,
  clippy) before a task may be marked done.

## Global Pre-Analysis

Current state (post 0.2.0 feedback batch): timestamps are persisted at every state
change (Wave 1); elapsed is recomputed from stored timestamps each frame
(`domain/elapsed.rs`); `CheckpointRepository`/`CheckpointSnapshot` exist but nothing
writes/reads them; no startup recompute step; no exit-behavior setting; no dialogs.
Architecture doc explicitly lists as Wave 4 planned items: crash checkpoint
scheduler (5-min save, clean-exit removal, startup restore prompt) and the
exit-confirm dialog. Settings UI arrives in Wave 5 — Wave 4 Task 3 implements the
setting's storage + logic only, with default "notify before close", persisted.

Key architectural decisions (encoded here; sub-agents must not re-derive):

- **D1 — Startup recompute:** boot already loads all timers from SQLite and every
  frame computes elapsed from stored timestamps via `elapsed_seconds(timer, now)`,
  so "elapsed keeps counting while closed" is satisfied by construction. Task 1's
  work = **verify and lock with integration tests** (create running/paused timers,
  mutate stored timestamps to simulate elapsed wall time, boot a fresh
  `AppState`/`reload_from_db`, assert advanced elapsed + retained events/state),
  plus a dedicated recompute-on-boot test path in `app_state` tests. No new UI.
- **D2 — Checkpoint mechanism (final chosen mechanism, to document in
  `architecture.md`):** single-row `checkpoint` table already exists
  (`CheckpointRepository`: save/load/clear). Mechanism: while
  `has_running_timers()` is true the shell/app-state layer saves a checkpoint row
  containing the wall-clock Unix timestamp at most once every 5 minutes
  (checked in-memory against the last saved value — no per-frame DB writes);
  clean exit (`on_exit`) clears the row; crash leaves the row. On startup, if a
  checkpoint row exists and `now - checkpoint_ts >= 300s`, show a pop-up
  (egui `Modal`, pattern of `history_restore_dialog`) offering to restore running
  timers. "Restore" for running timers = the timers were already persisted running
  (elapsed already correct from timestamps), so the pop-up is the operator
  crash-notice/acknowledgement plus the Wave-4 hook the brief requires; the exact
  restore semantics (acknowledge-only vs. resume-actions) are pinned in Task 2's
  per-task plan by the architector reading the brief wording
  ("offering to **restore running timers**" → Keep timers running as-is + dismiss
  = restore/keep; the dialog offers Restore-keep vs. Pause-all fallback choice).
- **D3 — Exit behavior setting:** stored as a `settings` key/value row
  (e.g. `exit.behavior`) via the existing `SettingsRepository`, default value
  written/assumed `notify` when absent. `ExitBehavior` enum (4 variants: `close`,
  `notify`, `pause_all`, `stop_all`) lives egui-free in `app/` (e.g.
  `exit_behavior.rs`) with parse/serialize + default. Close interception lives in
  the egui shell (Task 3): detect close request while timers are running; per
  option: 1 close directly; 2 show confirm dialog; 3 queue `Apply(Pause)` for all
  running timers then close; 4 queue `Apply(Stop)` for all then close. Reuses
  `Pause all`'s established per-id `Apply` queue pattern.
- **D4 — Front-end marking:** Task 2 and Task 3 introduce dialog/pop-up UI →
  front-end related (4.1a frontend spec + 4.5a verification). Tasks 1 and 4 are
  backend/test/doc only → 4.1b / 4.5b only.
- **D5 — Docs:** `architecture.md` (recovery data flow + final checkpoint
  mechanism), `docs/egui-ui-conventions.md` (dialog conventions if new), and
  `.agent/project-structure.md` updated in Task 4.

## Per-Task Breakdown (each task = full 4.1–4.6 cycle)

### Task 1: Reopen recompute (timers keep counting while app is closed)
- Front-end: **NO** → 4.1b only.
- Scope: integration tests proving persisted-timestamp recompute across a simulated
  restart; verify/strengthen "timestamps persisted at moment of state change"
  (transition tests already assert this); startup shows running timers advanced.
- Expected artifacts: new `#[path]` test module(s) under `src/app/` (e.g.
  `app_state_reopen_recompute_tests.rs`); no production code expected unless a gap
  is proven.

### Task 2: Crash checkpoint
- Front-end: **YES** → 4.1a (frontend-spec) + 4.1b.
- Scope: periodic checkpoint write (≤1 per 5 min while running timers exist),
  clean-exit clear, startup detection + restore pop-up (`egui::Modal`), egui-free
  dialog state + checkpoint scheduling logic (injectable clock for tests),
  `architecture.md` mechanism documentation.

### Task 3: Exit behavior setting (data + logic)
- Front-end: **YES** → 4.1a + 4.1b.
- Scope: `ExitBehavior` egui-free enum + settings persistence + default;
  close-interception in the shell (4 behaviors); confirm dialog on `notify`;
  pause/stop-all on close reusing the per-id `Apply` queue; no settings UI (Wave 5).

### Task 4: Tests & docs
- Front-end: **NO** → 4.1b only.
- Scope: unit/integration tests for recompute-after-restart + checkpoint lifecycle
  (clock abstractions injected); container gate green; update `architecture.md`
  (recovery data flow) and `.agent/project-structure.md`.

## Execution Order (steps 2–6 of the Critical Workflow)

- Step 2: Git Feature Branch Setup (`feat/wave4-persistence-recovery`) → implementer
- Step 3: Version Update (0.2.0 → 0.3.0 per between-waves policy) → implementer
- Task 1: 4.1b Analysis & Planning → architector
- Task 1: 4.2 Implementation → implementer
- Task 1: 4.3 Code Review & Simplification → code-reviewer + code-simplifier (→ 4.3-fix implementer)
- Task 1: 4.4 Documentation → docs-specialist
- Task 1: 4.5b Overall Plan Adherence → architector
- Task 1: 4.6 Task Completion → implementer
- Task 2: 4.1a Front-end Technical Spec → frontend-specialist
- Task 2: 4.1b Analysis & Planning → architector
- Task 2: 4.2 Implementation → implementer
- Task 2: 4.3 Code Review & Simplification → code-reviewer + code-simplifier (→ 4.3-fix implementer)
- Task 2: 4.4 Documentation → docs-specialist
- Task 2: 4.5a Front-end Verification → frontend-specialist
- Task 2: 4.5b Overall Plan Adherence → architector
- Task 2: 4.6 Task Completion → implementer
- Task 3: 4.1a Front-end Technical Spec → frontend-specialist
- Task 3: 4.1b Analysis & Planning → architector
- Task 3: 4.2 Implementation → implementer
- Task 3: 4.3 Code Review & Simplification → code-reviewer + code-simplifier (→ 4.3-fix implementer)
- Task 3: 4.4 Documentation → docs-specialist
- Task 3: 4.5a Front-end Verification → frontend-specialist
- Task 3: 4.5b Overall Plan Adherence → architector
- Task 3: 4.6 Task Completion → implementer
- Task 4: 4.1b Analysis & Planning → architector
- Task 4: 4.2 Implementation → implementer
- Task 4: 4.3 Code Review & Simplification → code-reviewer + code-simplifier (→ 4.3-fix implementer)
- Task 4: 4.4 Documentation → docs-specialist
- Task 4: 4.5b Overall Plan Adherence → architector
- Task 4: 4.6 Task Completion → implementer
- Step 5: TODO File Completion (rename `-DONE`, cleanup, merge to `main`, push `origin` ONLY) → implementer

## Rules & Constraints for all sub-agents

- Container gate required for any `src/` change (alpine-vm MCP, `vm_status` first).
- 200-line cap on `src/` files; rules: single-section boolean conditions,
  max-2 params, private-by-default, no commented code, self-documenting names.
- gitignore compliance before every commit; push only `origin` (step 5 only).
- Branch/version changes restricted to steps 2/3 respectively.
- Context files each sub-agent must read: `AGENTS.md`,
  `.agent/project-info/{brief,context,architecture,tech}.md`,
  `.agent/project-structure.md`, `docs/egui-ui-conventions.md`,
  this plan, and the per-task plan.
