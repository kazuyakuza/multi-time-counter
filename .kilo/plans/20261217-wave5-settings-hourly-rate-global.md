# Wave 5 — Global Plan: Settings Tab, Hourly Rate Mode & Layout Orientation

TODO: `.agent/todos/20261209/20261209-todo-7-wave5-settings-hourly-rate.md` (Pattern C: `## Tasks` → 4 `###` headings = 4 tasks).

## Global Pre-Analysis

- **State of the world**: Wave 4 fully closed out (`main` @ `8b4d258`, pushed to `origin`, tree clean). Version 0.3.0. 304 container tests green. Settings tab is a placeholder; `settings/` module planned; `SegmentVisibility` (never-both-hidden) exists in `time/`; `HourlyRate` validated value exists in `domain/`; `ExitBehavior`/`ExitBehaviorStore` exist (Wave 4 Task 3); orientation formulas + `fit_window_to_content` + `orientation` field exist as the Wave 5 hook (20261214 Task 1); `counted_cost` derivation already exists in `info_window_state.rs`; `Timer` already holds optional `HourlyRate` (Wave 1) but creation currently never sets it.
- **Environment**: host has no Rust/Cargo — all cargo commands via `alpine-vm` MCP (`vm_status` first) inside `rust:1.99.1-bookworm` container: `docker compose -f /multi-time-counter/docker-compose.yml run --rm rust sh scripts/dev-checks.sh`. Exit code authoritative.
- **Authority**: `.agent/project-info/brief.md` (Time Display Setting, Hourly Rate Mode, Visual Layout, portable settings file beside the .exe). Precedence DB-vs-file decided in Task 1's 4.1 plan.
- **Front-end related tasks**: Task 1, Task 2, Task 3 (UI). Task 4 is a meta/audit task (its spec-before/verification-after requirements are satisfied by Tasks 1–3's 4.1a/4.5a cycles; Task 4's own cycle covers invariants tests + docs refresh).
- **New settings mechanism (Task 1 plan decides)**: portable settings FILE next to the .exe + SQLite `settings` table. Expected shape (architect decision encoded per task plan): egui-free `settings/` module with a `PortableSettingsStore` (TOML/INI-style key/value text file, resolved relative to `std::env::current_exe().parent()` with a data-dir fallback), DB writes keep using `SettingsRepository`; precedence decided in Task 1's 4.1b plan and encoded before implementation.
- **Version bump**: step 3 bumps `Cargo.toml` 0.3.0 → **0.4.0** (minor, feature wave), commit `chore: bump version to 0.4.0`. The About line displays it via `env!("CARGO_PKG_VERSION")`.
- **Branch**: `feat/wave5-settings-hourly-rate` (created in Step 2 only; push restricted to Step 5 — `origin` ONLY).

## Plan Steps (each = one `task` invocation)

- Step 2: Git Feature Branch Setup => implementer
- Step 3: Version Update (0.3.0 → 0.4.0) => implementer

### Task 1: Settings tab UI — front-end related
- Task 1: 4.1a Front-end Technical Spec => frontend-specialist (`settings-tab-controls`)
- Task 1: 4.1b Implementation Plan => architector
- Task 1: 4.2 Implementation => implementer
- Task 1: 4.3 Code Review (code-reviewer) + Simplification (code-simplifier); fixes => implementer
- Task 1: 4.4 Documentation => docs-specialist
- Task 1: 4.5a Front-end Verification => frontend-specialist
- Task 1: 4.5b Plan Adherence => architector
- Task 1: 4.6 Task Completion ([DONE] + commit) => implementer

### Task 2: Layout orientation applies to the whole app — front-end related
- Task 2: 4.1a Front-end Technical Spec => frontend-specialist (`orientation-entire-app`)
- Task 2: 4.1b Implementation Plan => architector
- Task 2: 4.2 Implementation => implementer
- Task 2: 4.3 Code Review + Simplification; fixes => implementer
- Task 2: 4.4 Documentation => docs-specialist
- Task 2: 4.5a Front-end Verification => frontend-specialist
- Task 2: 4.5b Plan Adherence => architector
- Task 2: 4.6 Task Completion => implementer

### Task 3: Hourly rate mode (per-timer behavior) — front-end related
- Task 3: 4.1a Front-end Technical Spec => frontend-specialist (`hourly-rate-mode`)
- Task 3: 4.1b Implementation Plan => architector
- Task 3: 4.2 Implementation => implementer
- Task 3: 4.3 Code Review + Simplification; fixes => implementer
- Task 3: 4.4 Documentation => docs-specialist
- Task 3: 4.5a Front-end Verification => frontend-specialist
- Task 3: 4.5b Plan Adherence => architector
- Task 3: 4.6 Task Completion => implementer

### Task 4: Tests + docs closeout — NOT front-end (4.1b/4.5b only)
- Task 4: 4.1b Implementation Plan => architector
- Task 4: 4.2 Implementation (invariant tests, harness pass, docs) => implementer
- Task 4: 4.3 Code Review + Simplification; fixes => implementer
- Task 4: 4.4 Documentation => docs-specialist
- Task 4: 4.5b Plan Adherence => architector
- Task 4: 4.6 Task Completion => implementer

- Step 5: TODO File Completion (rename `-DONE`, tmp cleanup, merge to `main`, push `origin` ONLY) => implementer
- Step 6: Finish (context.md update + handoff text) => planner

## Per-Task Pre-Analysis (technical & architecture decisions to encode)

### Task 1 — Settings tab UI
- New egui-free settings domain: `settings/` crate module — `AppSettings` value (segment visibility `SegmentVisibility`, orientation, exit behavior, hourly-rate mode enabled + default symbol + default rate), a portable-file store (name/format decided here, e.g. `tempusdeck-settings.txt` beside the exe via `current_exe().parent()`, `%APPDATA%` fallback mirroring `data_dir.rs`), and precedence vs the SQLite `settings` rows (candidate: file wins on read for user-editable fields; every UI save writes BOTH file and DB).
- New `app/` renderers: settings tab rows (HH/SS toggles with the enforce-one-hidden invariant in UI — disabling the second toggle when one is already hidden — plus domain enforcement via `SegmentVisibility`), orientation selector (radio), exit-behavior selector (four options, default notify), hourly-rate section (mode checkbox enabling symbol + rate fields), About section LAST: single read-only Body line `TempusDeck v0.4.0` via `env!("CARGO_PKG_VERSION")`.
- Settings changes must re-run orientation-dependent wiring (`fit_window_to_content` hook) — full wiring is Task 2, Task 1 only stores/loads.
- New `TabAction` variants for settings changes drained through `ActionDrain`; settings persistence must NOT do per-frame DB reads (save only on explicit control change).
- 200-line/50-line/depth/arg caps; `style.rs` tokens only; debounce gates for any toggle-style controls if needed.

### Task 2 — Orientation applies to the whole app
- Wire the stored orientation into the shell's private `orientation` field; on change re-fit via the existing `fit_window_to_content` hook (one-shot, min-then-target commands) so the ENTIRE app re-renders vertical or horizontal; no persisted layouts beyond the existing geometry persistence; user repositions/resizes.
- Verify Running, History AND Settings tabs all honor the orientation (list arrangement + formulas already exist and are tested).

### Task 3 — Hourly rate mode per-timer behavior
- Mode off by default; when on, creation UI (initial-time row area) gains rate pre-filled default + use-rate checkbox + editable rate field at start time only; `create_timer` path passes `HourlyRate` into `TimerStartRequest`/`Timer` (domain already holds it); immutable afterwards (no setter — domain `Timer` has none).
- Unchecked ⇒ no rate stored ⇒ no rate/cost display anywhere (cards next to From line + info window `counted_cost` already exist — verify display wiring); mode toggle never erases existing per-timer rate data.
- Live total = rate × counted time on running cards.

### Task 4 — Tests + docs closeout
- Unit tests for the invariants: never-both-hidden (settings layer + UI-disable predicate), rate immutability (attempt-after-stop / no-setter proof), mode toggle preserving existing rate data, portable-file round trip + precedence.
- Full harness green; update `architecture.md`, `project-structure.md`, `docs/egui-ui-conventions.md` (settings sections), refresh `.agent/project-info/context.md`.

## Constraints carried into every sub-task prompt
- All cargo via alpine-vm MCP, `vm_status` first; container gate = `scripts/dev-checks.sh` (exit code authoritative).
- Rules: max 200 lines/file, ≤50 lines/method, ≤2 args, ≤2 depth, private members, no commented code, self-documenting names, single-section boolean conditions, style tokens only, no per-frame DB reads, egui-free logic modules + `#[path]` tests.
- Branch creation restricted to Step 2; version bump restricted to Step 3; push restricted to Step 5 (`origin` ONLY).
- Operator/GUI validation is NOT possible in-container; OP checklists recorded as PENDING in verification reports.
