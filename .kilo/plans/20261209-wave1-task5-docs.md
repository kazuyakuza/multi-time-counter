# Plan — Wave 1 Task 5: Documentation & Info Updates

> Source TODO: `.agent/todos/20261209/20261209-todo-3-wave1-domain-model-persistence.md` → "Task 5"
> Global plan: `.kilo/plans/20261209-wave1-domain-model-persistence.md` → "Task 5"
> Target implementer: JUNIOR developer under 50% restriction. Execute steps in order. Do not change anything not listed here.

## 0. Preconditions

- Tasks 1–4 are complete: all `src/` code described below exists. Verify with step 4.1 (file count = 44 `.rs` files).
- Branch: work on the branch already created by Step 2 of the global plan (`feat/wave1-domain-model-persistence`). Do NOT create, switch, merge, rebase, or push branches in this task.
- Tools: use `read`, `glob`, `grep`, `edit` for files. Use `bash` only for single git commands (status/diff/add/commit), one command per call, no chaining.
- Host has no Rust/Cargo. No container run is needed for this task (docs only). Do not run `scripts/dev-checks.sh`.

## 1. Decisions (final, no open questions)

| # | Decision | Evidence |
|---|---|---|
| D1 | Update `.agent/project-structure.md` section `# Folders in src/` only. Replace the "(no folders yet ...)" line with the full real `src/` map (section 3.1). All other sections unchanged. | Current file line 5 is stale; `src/` now has `lib.rs`, `domain/`, `time/`, `persistence/`. Project-structure rule requires accuracy. |
| D2 | Replace `.agent/project-info/architecture.md` entirely with the content in section 3.2. The "planning-stage draft" status block and the "Planned Module Map" are removed. Real map replaces them. | Acceptance: domain/persistence no longer described as planning draft. |
| D3 | `docs/` gets NO edits in Wave 1. | `Cargo.toml` unchanged in Wave 1 (no new crate; `rusqlite` bundled already present from Wave 0). `scripts/dev-checks.sh` unchanged. `Dockerfile`/`docker-compose.yml` unchanged. No new user-facing command or workflow. `docs/build.md` covers only the container harness and describes no module layout. `docs/how-to-set-up-git.md` and `docs/how-to-write-todo-files.md` unrelated. |
| D4 | `README.md` gets NO edits in Wave 1. | Same evidence as D3 (no build/usage change). README "Status & Roadmap" ("app implementation is not started") remains true after Wave 1 (no UI). Known stale phrase at README line 141 ("planning-stage draft until Wave 0/1") is recorded as a follow-up in section 6, not fixed here (acceptance: only 2 files change). |
| D5 | `.agent/project-info/context.md` is NOT edited (caller-owned, updated at workflow end). | Task scope. |
| D6 | No version bump, no CHANGELOG edit, no TODO file edit, no source code edit. | Global plan (version stays 0.1.0; CHANGELOG empty until v1.0.0). |

## 2. Files changed by this task (exact list)

1. `.agent/project-structure.md` (edit)
2. `.agent/project-info/architecture.md` (full replace)

Any other modified file = task failure. Revert it (see step 5.3).

## 3. Exact content to write

### 3.1 `.agent/project-structure.md` — replace section `# Folders in src/`

Current section (lines 3–5) is:

```text
# Folders in src/

(no folders yet; `src/` holds only `main.rs`, the Wave 0 placeholder eframe window)
```

Replace those three lines (heading + blank line + placeholder line) with the block below. Keep a blank line before `# Other folders`. Use real newlines. Indentation = 2 spaces per nesting level, list markers `-`.

```text
# Folders in src/

- src/ - application source code (crate `tempusdeck`)
  - lib.rs - library root; declares `pub mod domain`, `pub mod persistence`, `pub mod time` (library target keeps the domain public while main.rs does not use it yet)
  - main.rs - binary entry point; Wave 0 placeholder eframe window (`TempusDeckApp`), unchanged in Wave 1
  - domain/ - framework-free timer model (no egui or rusqlite imports)
    - mod.rs - module declarations and public re-exports
    - timer.rs - `Timer` entity (private fields): start, from_record, accessors, rename, set_comment; declares the editability tests module
    - timer_transitions.rs - `pause`, `resume`, `stop` methods on `Timer` and their transition tests
    - timer_state.rs - `TimerState` and `TimerAction`; allowed transition table (`after_action`)
    - timer_event.rs - `EventKind` and `TimerEvent` (kind + UnixSeconds timestamp)
    - timer_start_request.rs - `TimerStartRequest` input for creating a timer
    - timer_record.rs - `TimerRecord` rehydration input and validation (ordering, stop time vs state, event replay vs state); includes timer_record_tests.rs
    - timer_record_tests.rs - tests for `TimerRecord` validation (compiled via `#[path]` from timer_record.rs)
    - timer_editability_tests.rs - tests for name/comment editability and stop freezing (compiled via `#[path]` from timer.rs)
    - initial_offset.rs - `InitialOffset` (HH/MM/SS backdating offset) with `OffsetSegment` and `OffsetSegments`
    - hourly_rate.rs - `HourlyRate` validated value
    - unix_seconds.rs - `UnixSeconds` timestamp value type
    - elapsed.rs - `elapsed_seconds(timer, now)`: elapsed time from stored timestamps minus paused spans
    - domain_error.rs - `DomainError` typed errors
  - time/ - pure time helpers
    - mod.rs - module declarations and public re-exports
    - time_units.rs - `SECONDS_PER_MINUTE`, `SECONDS_PER_HOUR`, `SECONDS_PER_DAY`
    - time_error.rs - `TimeError` typed errors (includes `BothSegmentsHidden`)
    - segment_visibility.rs - `SegmentVisibility`: validated HH/SS visibility; both hidden is rejected
    - hhmmss.rs - `format_hhmmss` renders seconds as HH:MM:SS using a SegmentVisibility
    - civil_date.rs - calendar date arithmetic (leap years, day counts) used by the ISO helpers
    - iso_date_time.rs - `format_iso_utc` and `parse_iso_utc` for fixed-width ISO UTC text
    - iso_fields.rs - field-level validation for ISO text (layout, separators, digit ranges)
  - persistence/ - SQLite persistence via rusqlite (bundled)
    - mod.rs - module declarations and public re-exports
    - schema.rs - `apply_schema` (versioned by PRAGMA user_version, `SCHEMA_VERSION` = 1), `enable_foreign_keys`; the only place with DDL
    - statements.rs - named SQL statements for all DML and queries
    - storage_codes.rs - encode/decode of state, event kind and timestamps stored as SQL text
    - storage_error.rs - `StorageError` typed storage errors
    - timer_update_error.rs - `TimerUpdateError` for rejected timer updates
    - timer_repository.rs - `TimerRepository`: save, load_by_id, list_by_state, apply_transition
    - timer_reader.rs - reads timer rows and rehydrates them into domain timers
    - timer_transition.rs - `TimerTransition` request (action + timestamp)
    - event_insert.rs - internal carrier for one event row insert
    - stored_timer.rs - `StoredTimer` (row id + Timer)
    - settings_repository.rs - `SettingsRepository`: key/value get and set
    - checkpoint_repository.rs - `CheckpointRepository`: single-row save, load, clear
    - checkpoint_snapshot.rs - `CheckpointSnapshot` DTO for the single-row checkpoint
    - tests/ - in-memory SQLite tests (compiled only with cfg(test))
      - mod.rs - test module declarations
      - fixtures.rs - shared test helpers (timestamps, requests, open repository)
      - timer_round_trip_tests.rs - full timer state round trips
      - timer_transition_tests.rs - transition, foreign-key and cascade tests
      - settings_repository_tests.rs - settings persistence tests
      - checkpoint_repository_tests.rs - checkpoint persistence tests
- planned (not yet present): app/ (Wave 2+, egui UI), settings/ (Wave 5)
```

### 3.2 `.agent/project-info/architecture.md` — full replacement

Replace the whole file with exactly this content (real newlines, same heading levels):

```text
# Architecture

> **Status (after Wave 1):** the timer domain model and the SQLite persistence core are
> implemented and unit-tested. The egui UI (`app/`), the settings module (`settings/`),
> the crash-checkpoint scheduler and Windows packaging are planned and not yet implemented.
> The source of truth for scope is `brief.md`.

## Module Map (src/)

Crate `tempusdeck`. `src/lib.rs` exposes `domain`, `persistence` and `time`.
`src/main.rs` is the binary entry point (Wave 0 placeholder window; no UI wiring yet).

- `domain/` (implemented) — framework-free timer model; imports only `crate::time` and std.
  - `Timer` entity with private fields: name, comment, timezone captured at start,
    optional `HourlyRate`, created/started/stopped times (`UnixSeconds`), ordered
    `TimerEvent` list, `TimerState`.
  - State machine (`TimerState`, `TimerAction`): running → paused | stopped;
    paused → running | stopped; stopped is final. Invalid transitions return
    `DomainError::InvalidTransition`.
  - Creation: `Timer::start` creates the timer directly in `running`. Backdating via
    `InitialOffset` (HH/MM/SS) moves the started time back.
  - Elapsed time: `elapsed_seconds` computed from stored timestamps minus paused spans.
  - Rehydration: `TimerRecord` → `Timer::from_record` validates stored data.
  - Typed errors: `DomainError`.
- `time/` (implemented) — pure helpers, no timer state.
  - `format_hhmmss` renders seconds as HH:MM:SS. `SegmentVisibility` controls the
    optional HH and SS segments; "both hidden" is unrepresentable (`TimeError::BothSegmentsHidden`).
  - `format_iso_utc` / `parse_iso_utc` convert `UnixSeconds` to and from fixed-width ISO
    UTC text used for storage and display (std only, no date library).
- `persistence/` (implemented) — SQLite via `rusqlite` (bundled).
  - `schema.rs`: versioned schema (`SCHEMA_VERSION` = 1) with tables `timers`,
    `timer_events`, `settings`, `checkpoint`; foreign keys enabled per connection.
  - `statements.rs` holds all DML/query SQL; `storage_codes.rs` encodes/decodes stored values.
  - Repositories: `TimerRepository` (save, load, list by state, timestamped transitions),
    `SettingsRepository` (key/value), `CheckpointRepository` (single-row snapshot).
  - DTOs: `StoredTimer`, `TimerTransition`, `CheckpointSnapshot`.
  - Typed errors: `StorageError`, `TimerUpdateError`.
  - Tests: in-memory SQLite under `persistence/tests/`.
- `app/` (planned, Wave 2+) — egui UI: Running / History / Settings tabs, per-timer cards,
  info window, dialogs (exit confirm, restore prompt).
- `settings/` (planned, Wave 5) — the user's settings choices (segment visibility, layout
  orientation, exit behavior, hourly-rate defaults). Segment-visibility validation already
  lives in `time/`.

## Data Flow

1. User action (button) → domain method (`pause`, `resume`, `stop`) → state transition
   and new event in memory → `TimerRepository::apply_transition` writes the change and
   its event row in one step.
2. Timestamps are written to SQLite at every state change; elapsed time is always
   recomputed from stored timestamps (app close/crash safe).
3. Crash checkpoint: storage exists (`CheckpointRepository`). The 5-minute save schedule,
   the clean-exit removal and the startup restore prompt are planned (Wave 4).
4. UI reads state from the domain/persistence layer each frame (immediate mode) — planned, Wave 2+.

## Boundary Rules

- The domain layer must not depend on egui or rusqlite types (testable in isolation).
- Domain `Timer` fields stay private; state changes only through its transition methods.
- Persistence exchanges domain values through `TimerRecord` (in) and `StoredTimer` (out);
  SQL text encoding lives only in `persistence/`.
- UI never mutates the database directly — always through the persistence interface.
- Timezone: captured per timer at start; running timers keep their initial timezone
  even if the machine's timezone changes.

## Critical Paths

- Timer lifecycle correctness (state machine + event recording) — implemented in Wave 1;
  exercised by Wave 3 UI.
- Crash/close recovery (checkpoint + recompute) — storage in Wave 1; scheduling in Wave 4.
- Settings invariants (segments never both hidden; rate immutability) — segment rule
  implemented in Wave 1; settings UI in Wave 5.
```

## 4. Implementer steps (exact order)

### 4.1 Verify source tree matches section 3.1

1. Run `glob` with pattern `src/**/*.rs`. Expected: exactly 44 files: `src/lib.rs`, `src/main.rs`, 14 under `src/domain/`, 8 under `src/time/`, 14 directly under `src/persistence/` (excluding `tests/`), 6 under `src/persistence/tests/`.
2. Compare the list with section 3.1. Every file in the glob result must appear in section 3.1 by exact name.
3. If a file is missing from section 3.1 (Tasks 1–4 added one): add one line for it in the matching folder block of 3.1 (same indentation, `- <file> - <one-line summary>`). Derive the summary from the first `//!` doc line or the main `pub` item of that file (read the file with `read`). Do not invent behavior.
4. If a file in section 3.1 does not exist in the glob result: remove its line. Stop and report to the caller if a whole folder is missing.
5. Read the first 15 lines of `src/time/civil_date.rs` and `src/time/hhmmss.rs`. If the description in section 3.1 contradicts the code, adjust only that one summary line to match the code.

### 4.2 Edit `.agent/project-structure.md`

1. `read` the file (full).
2. Using `edit`, replace the exact old text:
   `# Folders in src/\n\n(no folders yet; \`src/\` holds only \`main.rs\`, the Wave 0 placeholder eframe window)`
   with the block from section 3.1 (after applying any adjustments from 4.1).
3. Keep every other line unchanged (`# Other folders`, `# Root files`, all bullets).
4. Confirm the `# Other folders` bullet for `docs/` and `scripts/` is unchanged.

### 4.3 Replace `.agent/project-info/architecture.md`

1. `read` the file (full).
2. Overwrite it with `write`, content = section 3.2 (apply any adjustments from 4.1 to the `domain/`, `time/`, `persistence/` bullets only if the code contradicts them).
3. Confirm the first line is `# Architecture` and that the text `planning-stage draft` does NOT appear anywhere in the file.

## 5. Verification

### 5.1 Content checks (read-only)

1. `grep` for `planning-stage|no folders yet|Planned Module Map|\(planned\)` in `.agent/project-info/architecture.md`. Expected: `(planned` matches only the `app/` and `settings/` bullets; no `planning-stage` match.
2. `grep` for `no folders yet` in `.agent/project-structure.md`. Expected: no match.
3. `read` both files in full. Check each `src/` path mentioned exists (use the 4.1 glob list). Check each `domain/`, `time/`, `persistence/` item name exists.
4. Confirm `.agent/project-structure.md` still contains the headings `# Folders in src/`, `# Other folders`, `# Root files` once each.

### 5.2 Scope check (git, one command per call)

1. `git status --porcelain` — expected: exactly two lines, ` M .agent/project-structure.md` and ` M .agent/project-info/architecture.md` (leading status letter may differ only if the file is new; both files are tracked, so expect ` M`). Any other entry = task failure → go to 5.3.
2. `git diff --stat` — expected: only the two files above.
3. Read `.gitignore` (already known: it ignores `logs/`, `target/`, `dist/`, `.git-credentials`, `.kilo/agent-manager.json`, etc.). Confirm none of the two files match.

### 5.3 Revert if out of scope

If any file other than the two listed in section 2 is modified: `git restore -- <that file>` (single file per call). Do NOT use `git checkout .` or `git reset --hard`.

## 6. Follow-ups recorded (NOT part of this task)

- `README.md` line 141 says architecture.md is a "planning-stage draft until Wave 0/1". After this task that phrase is stale. Fix in the final docs pass (Wave 6). Do not edit in Wave 1.
- `.agent/project-info/context.md` (caller-owned) must be updated at workflow end to mention the new architecture map. Not this task.

## 7. Git actions

1. Confirm the branch: `git branch --show-current` — expected `feat/wave1-domain-model-persistence`. If different, STOP and report; do not switch.
2. Stage only the two files (explicit paths, one `git add` per file):
   - `git add .agent/project-structure.md`
   - `git add .agent/project-info/architecture.md`
3. `git status --porcelain` — expected: exactly two staged entries (`M ` prefix), nothing unstaged.
4. Commit with exactly this message (single line, conventional commit style):
   `git commit -m "docs(wave1): update structure map and architecture for domain/persistence"`
5. `git log --oneline -1` — confirm the new commit subject.
6. Do NOT push. Do NOT tag. Do NOT bump the version. Do NOT amend. Do NOT use `--no-verify`.

## 8. Code review step (4.3 of the cycle)

- Reviewer checks: (a) every path in both docs exists; (b) architecture.md has no planning-draft wording; (c) structure map covers all 44 `.rs` files; (d) only two files in the commit; (e) wording is in English, concise, no apologies or filler.
- If the reviewer requests a fix, apply it with `edit` on the same two files only, re-run section 5, then `git commit --amend` is FORBIDDEN: instead stage the fix and create a new commit with message `docs(wave1): fix structure map review notes`.

## 9. Acceptance criteria

1. `.agent/project-structure.md` lists every `src/**/*.rs` file (44 files) either by name or in an accurate summary, with the `domain/`, `time/`, `persistence/` (and `persistence/tests/`) folder blocks present; the "no folders yet" line is gone; all other sections are byte-identical to before.
2. `.agent/project-info/architecture.md` describes domain, time and persistence as implemented; contains no "planning-stage draft" text; still lists `app/` and `settings/` as planned; keeps the Data Flow, Boundary Rules and Critical Paths sections.
3. `git diff --stat` for the commit shows exactly 2 files changed. No change to `docs/`, `README.md`, `CHANGELOG.md`, `Cargo.toml`, `Cargo.lock`, `scripts/`, `src/`, `.agent/project-info/context.md`, or any TODO file.
4. Commit exists on `feat/wave1-domain-model-persistence` with the exact subject `docs(wave1): update structure map and architecture for domain/persistence`.
5. No push, no version change, no branch operation was performed.

## 10. Exclusions (explicit)

- `.agent/project-info/context.md` — caller-owned.
- `CHANGELOG.md` — empty until v1.0.0.
- `.agent/todos/**` — TODO file is updated by the caller/Step 5.
- `src/**`, `Cargo.toml`, `Cargo.lock`, `scripts/**`, `Dockerfile`, `docker-compose.yml` — no change.
- `docs/**` and `README.md` — no change (decisions D3, D4).
