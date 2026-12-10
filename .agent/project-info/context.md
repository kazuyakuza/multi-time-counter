# Context

## Current Work Focus

Wave 1 (Timer Domain Model & SQLite Persistence Core) is **implemented, validated
and merged** (2026-12-09/10, Critical Workflow session): framework-free domain
model (`src/domain/`), std-only time formatting/parsing (`src/time/`), SQLite
persistence layer (`src/persistence/`), full coverage matrix, and docs updates.
Container gate green (`ALL CHECKS PASSED`, exit 0, 120 tests). Next: Wave 2
(egui app shell).

## Recent Changes

- Wave 1 executed on branch `feat/wave1-domain-model-persistence` (merged to
  `main`, pushed to `origin main`; feature branch deleted). All 5 TODO tasks
  marked `[DONE]`; TODO file renamed `...-DONE.md`.
- `src/domain/` (14 files): `Timer` entity (created directly in Running;
  backdating at creation; per-timer timezone; immutable optional hourly rate),
  transition table in `timer_state.rs` (`after_action`, 4 allowed pairs),
  transitions in `timer_transitions.rs`, elapsed computation from persisted
  timestamps in `elapsed.rs` (paused frozen at last event), rehydration via
  `Timer::from_record(TimerRecord)` + `validate_record` (event replay), typed
  `DomainError`. Timezone is a caller-supplied String (OS reading is Wave 2/3).
  Injected `UnixSeconds` clock — no system-clock calls in the domain.
- `src/time/` (8 files): `SegmentVisibility` validated type (HH/SS never both
  hidden), `format_hhmmss` (3 renderings, `-` prefix, uncapped hours), strict
  20-byte `parse_iso_utc` + `format_iso_utc` (moved from domain), shared
  `time_units.rs` constants, Hinnant civil-date math in `civil_date.rs`,
  `TimeError`.
- `src/persistence/` (14 files + tests/): schema v1 (`PRAGMA user_version`),
  tables `timers`/`timer_events`/`settings`/`checkpoint` per TODO;
  `StorageError`/`TimerUpdateError` typed errors; `TimerRepository`
  (save/load_by_id/list_by_state/apply_transition, transaction-per-write,
  caller-supplied timestamps), `SettingsRepository`, `CheckpointRepository`
  (single row, id=1); DML only in `statements.rs`; in-memory SQLite round-trip
  tests under `src/persistence/tests/`. Repos take a caller-supplied
  `Connection` — data-dir resolution is Wave 2 (app boot).
- Coverage (Task 4): exhaustive 9-pair transition matrix, exact event
  timestamps across 2 cycles, elapsed across pauses incl. backdated starts,
  name/comment editability in all states + readonly-after-stop, visibility
  invariant over all flag pairs. Gate: `ALL CHECKS PASSED` (120 tests).
- Docs: `.agent/project-structure.md` and
  `.agent/project-info/architecture.md` rewritten to the real module map
  (incl. "Working Notes for AI Agents"); commit
  `docs(wave1): fix doc accuracy for persistence boundary and transition request`.
- Version stays 0.1.0 (no bump — documented decision in the Wave 1 global plan).
- Known deferred items: README.md line ~141 still says "planning-stage draft
  until Wave 0/1" (Wave 6 docs pass); consolidated time-constant dedup done in
  Task 2; era-branch refactor of `civil_date_from_days` deferred; data-dir
  resolution and app wiring are Wave 2; checkpoint restore logic is Wave 4;
  defaults for settings are Wave 5.

## Immediate Next Steps

1. Start a NEW chat session and run the Critical Workflow on the next undone
   wave TODO file (Wave 2 — egui app shell; check `.agent/todos/20261209/` for
   the next non-DONE file).
2. Process waves strictly in order (each wave depends on the previous ones).
3. Do NOT add changelog entries until the working MVP (v1.0.0) exists (Wave 6).
4. Each wave runs on its own `feat/<name>` branch.
5. Wave 2 must read `.agent/project-info/architecture.md` "Working Notes for
   AI Agents" (test placement, mod registration, container gate).

## Environment Facts

- Host: Windows; NO Rust/Cargo on host. All Rust/Cargo work happens in a Docker
  container on the Alpine VM via the `alpine-vm` MCP (`vm_status` first).
- VM share path: `/multi-time-counter`. Container pin: `rust:1.99.1-bookworm`
  (modern base; img-scroller-style) + rustfmt + clippy + MinGW-w64 x86_64 +
  `x86_64-pc-windows-gnu` target.
- VM share is a VirtualBox vboxsf mount owned `root:vboxsf` (gid 103), mode 770:
  Docker containers must run as root (compose service sets no `user:`); a
  non-root `-u uid:gid` pair cannot read the share.
- MCP caveat: cargo stderr may be missing from captured VM output — the command
  exit code is authoritative; logs under `logs/checks/` (gitignored).
- Reference projects: `C:\repo\img-scroller\` (egui + same container harness,
  including `scripts/dev-checks.sh` and `scripts/build-windows.sh` patterns) and
  [rust-youtube-streamer](https://github.com/kazuyakuza/rust-youtube-streamer) README
  build sections.
