# Global Plan — Wave 1: Timer Domain Model & SQLite Persistence Core

> Source TODO: `.agent/todos/20261209/20261209-todo-3-wave1-domain-model-persistence.md`
> Format: Pattern C (`## Tasks` → 5 `###` headings = 5 tasks). Each task gets its own 4.1–4.6 cycle.
> Workflow: `.kilo/commands/critical-workflow.md` (steps 2–6 orchestrated here).

## Global Pre-Analysis (technical & architecture)

- Environment: host Windows, NO Rust/Cargo. All cargo work runs in the Docker
  container on the Alpine VM (`alpine-vm` MCP; call `vm_status` before any command;
  only allowlisted prefixes: docker, sh, ls, cat, ps, df, free, uname, pwd, whoami).
  Check command: `docker compose -f /multi-time-counter/docker-compose.yml run --rm rust sh scripts/dev-checks.sh`.
  VM exit code is the authoritative success evidence.
- Crate: `tempusdeck` 0.1.0, edition 2021, toolchain `rust:1.99.1-bookworm` (container), Cargo.lock tracked, all cargo commands use `--locked`.
- Dependencies: `rusqlite 0.37.0 (bundled)` already in Cargo.toml from Wave 0 — no new crates required for Wave 1 (chrono NOT needed: ISO timestamps are produced/stored as plain strings with std-only formatting/parsing helpers; keeps domain framework-free and lockfile untouched).
- New modules (all under `src/`, respecting max-lines/max-args/max-depth rules):
  - `src/domain/`: timer entity, state machine (typed errors, no panics), elapsed computation from persisted timestamps, backdating offset, per-timer timezone.
  - `src/time/` or `src/format/` (Task 2): HH:MM:SS formatting with a validated `SegmentVisibility` type (never HH+SS both hidden), ISO string helpers.
  - `src/persistence/`: rusqlite repositories for `timers`, `timer_events`, `settings`, `checkpoint`; in-memory SQLite unit tests; typed storage errors.
  - `main.rs` (Wave 0 placeholder) may be minimally updated only to keep `cargo check` green if needed to wire nothing yet — UI wiring is Wave 2+; prefer NO main.rs changes beyond compile fixes.
- Front-end determination: **none of the 5 tasks are front-end related** (pure domain/persistence/tests/docs). Skip 4.1a and 4.5a for all tasks.
- Git: branch `feat/wave1-domain-model-persistence` off `main` (step 2). Version stays 0.1.0 → step 3 is a no-op unless a task adds a feature worth a minor bump; per semver, Wave 1 adds no released functionality yet (no UI), so patch no-bump decision: keep 0.1.0, commit message only if required — plan: **no version bump** (documented decision).
- Completion gate: `ALL CHECKS PASSED` (exit 0) in container before wave completion.

## Per-Task Cycles

### Task 1 — Timer domain model (`src/domain/`)
- Pre-analysis: types `TimerId`, `TimerState`, `Timer` with private members; transition methods returning `Result<_, DomainError>`; created directly in `running` state; backdating offset applied at creation; pause/resume spans recorded as events with ISO timestamps.
- 4.1b architector → plan file `.kilo/plans/20261209-wave1-task1-domain-model.md`; 4.2 implementer; 4.3 reviewer+simplifier; 4.4 docs; 4.5b architector; 4.6 implementer ([DONE] mark + commit).

### Task 2 — Time formatting helpers
- Pre-analysis: `SegmentVisibility` validated constructor (cannot have HH and SS hidden simultaneously); `format_hhmmss(seconds, visibility)`; ISO format/parse helpers (std-only, no chrono).
- Cycle 4.1–4.6, plan `.kilo/plans/20261209-wave1-task2-time-formatting.md`.

### Task 3 — SQLite persistence layer (`src/persistence/`)
- Pre-analysis: schema `timers`, `timer_events`, `settings` (key/value), `checkpoint` (single-row); typed `StorageError`; repository API opens db in platform data dir via a caller-supplied path (keeps tests in-memory); round-trip unit tests on in-memory SQLite; runs in container harness.
- Cycle 4.1–4.6, plan `.kilo/plans/20261209-wave1-task3-persistence.md`.

### Task 4 — Domain unit tests
- Pre-analysis: forbidden/allowed transitions matrix, multi pause/resume cycles, elapsed across pauses incl. backdated start, name/comment editability in all states, segment-visibility invariant. May extend tests from Tasks 1–3 rather than duplicate.
- Cycle 4.1–4.6, plan `.kilo/plans/20261209-wave1-task4-domain-tests.md`.

### Task 5 — Documentation & info updates
- Pre-analysis: update `.agent/project-structure.md`, `.agent/project-info/architecture.md` (real module map replaces planning draft), `docs/` only if build/usage changed (expected: no build change).
- Cycle 4.1–4.6, plan `.kilo/plans/20261209-wave1-task5-docs.md`.

## Step Order (task tool invocations)

- Step 2: Git Feature Branch Setup => implementer
- Step 3: Version Update => implementer (expected no-op: keep 0.1.0, documented)
- Task 1: 4.1b => architector → 4.2 => implementer → 4.3 (reviewer+simplifier, then fix) → 4.4 => docs-specialist → 4.5b => architector → 4.6 => implementer
- Task 2: (same 4.1–4.6 cycle)
- Task 3: (same 4.1–4.6 cycle)
- Task 4: (same 4.1–4.6 cycle)
- Task 5: (same 4.1–4.6 cycle)
- Step 5: TODO File Completion => implementer (rename `-DONE`, cleanup, merge to `main`, push `origin` if set)
- Step 6: finish + update `.agent/project-info/context.md`
