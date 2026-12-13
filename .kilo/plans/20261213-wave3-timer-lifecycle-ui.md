# Global Plan — Wave 3: Full Timer Lifecycle UI (Actions, Backdating, Info Window)

> Source TODO: `.agent/todos/20261209/20261209-todo-5-wave3-timer-lifecycle-ui.md` (Pattern C — 5 tasks).
> Date: 2026-12-13. Workflow: `.kilo/commands/critical-workflow.md`.
> Container rule: all Rust/Cargo commands run on the Alpine VM via `alpine-vm` MCP
> (`vm_status` first) inside Docker: `docker compose -f /multi-time-counter/docker-compose.yml run --rm rust sh scripts/dev-checks.sh`.

## Global Pre-Analysis

Current state (from CONTEXT.md / architecture.md): Wave 1 (domain+persistence) and
Wave 2 (+UI polish) merged to `main` at version 0.1.0; 157 tests green; container
gate `ALL CHECKS PASSED`. Available building blocks Wave 3 can reuse:

- `domain/`: `Timer::start` (creation IS start), `InitialOffset` (HH/MM/SS backdating)
  via `TimerStartRequest`; `pause`/`resume`/`stop` transitions; `rename`/`set_comment`
  (editable in ANY state); `TimerEvent` list (all pause/resume cycles recorded);
  `elapsed_seconds`; `HourlyRate`.
- `persistence/`: `TimerRepository::apply_transition` writes change + event row in one
  step (immediate persistence requirement already satisfied at storage level).
- `app/`: `AppState` (egui-free; `create_timer`, `apply`, `has_running_timers`,
  `active_timers_newest_first`), `tabs.rs` (3 tabs, `TabAction` queue drained
  post-render), `timer_card.rs` (Started line always shown; Stopped line on stopped
  cards), `debounce.rs` (300 ms gates per (timer, action) + creation gate), `style.rs`
  (single source of visual constants), live ticking 250 ms running-only.
- Time display: `format_iso_utc` renders ISO UTC timestamps; History already shows
  both Started and Stopped ISO dates.

Key technical constraints (from architecture.md Working Notes):
- Boundary rules: domain stays egui/rusqlite-free; UI never touches DB directly;
  new items get `mod` + `pub use` in owning `mod.rs`; SQL text only in `persistence/`.
- Repaint cadence: single `request_repaint_after(TICK_INTERVAL_MS)` call site, only
  while `has_running_timers()`.
- Debounce pattern: `allow` → render enabled/disabled → on click `mark_used` + queue.
- Style rule: no hard-coded sizes in rendering files — constants in `app/style.rs`.
- No per-frame DB reads; clock discipline via `clock.rs`.
- Gate: every `src/` change must pass `scripts/dev-checks.sh` in the container.

Front-end related: **all 5 tasks are front-end related** (TODO header states it) →
each implementation cycle runs 4.1a (frontend-specialist spec) then 4.1b
(architector plan), and verification runs 4.5a then 4.5b.

Version: **no bump** — precedent from Wave 2 (stays 0.1.0 until MVP v1.0.0, Wave 6).

Open technical decision (recorded for 4.1a/4.1b to resolve, no planner pre-choice):
how the "second window" is realized in egui/eframe (in-app floating `egui::Window`
vs separate OS viewport via `show_viewport_*`). The frontend spec + implementation
plan MUST pick exactly one, weighing state access (`&mut AppState` in immediate
mode) vs the brief's "second window" wording, and record the decision + rationale
in the spec.

## Git / Version Setup

- Step 2 (implementer): `git status` → commit any unstaged work; ensure on `main`;
  create + switch to `feat/wave3-timer-lifecycle-ui`. Branch creation restricted to this step.
- Step 3 (implementer): no version bump (see above). Restricted to this step.
- Git push restricted to Step 5; push to `origin` ONLY.

## Per-Task Cycles (each task → its own 4.1–4.6 cycle)

### Cycle A — TODO Task 1: Initial time (backdating) input  [front-end]

Pre-analysis: domain backdating already exists (`InitialOffset` +
`TimerStartRequest`); work is the UI: before starting a NEW timer, editable
HH/MM/SS fields (default 00:00:00, reset per new timer); start uses the offset so
elapsed starts at the set value (stored start date shifted back). Likely touches
`app/tabs.rs` (New timer area), `app/app_state.rs` (create_timer input), possibly
new `app/initial_time_input.rs` widget + tests; constants in `style.rs`.

Steps: 4.1a frontend-spec → 4.1b architector plan → 4.2 implementer → 4.3
code-reviewer + code-simplifier (fix plan → implementer) → 4.4 docs-specialist →
4.5a frontend verify → 4.5b architector adherence → 4.6 implementer `[DONE]` + commit.

### Cycle B — TODO Tasks 2 + 3 grouped: Info window + visibility rules  [front-end]

Grouped: both are per-timer data visibility concerns (info window content and the
readonly/always-visible rules it must obey).

Pre-analysis: Task 2 — "info" button on each card opens the second window with
name, comment, start ISO, stop ISO (if stopped), ALL pause/resume events with ISO
dates, timezone, hourly rate/cost when set; name+comment editable in ANY state,
everything else readonly (esp. once stopped). Task 3 — running: name + start ISO
always visible; stopped: end ISO always visible; History rows fully readonly except
name+comment (Wave 2 polish already shows Started/Stopped lines — verify against
rule, adjust if needed). Likely touches `app/timer_card.rs` (info button),
new `app/info_window.rs` (+tests), editability via domain `rename`/`set_comment`
with `TimerUpdateError` handling, constants in `style.rs`.

Steps: same 4.1a → 4.1b → 4.2 → 4.3 → 4.4 → 4.5a → 4.5b → 4.6 cycle.

### Cycle C — TODO Task 4: Debounce & action wiring polish  [front-end]

Pre-analysis: verification/polish task — ensure every lifecycle action (start with
backdating, pause, resume, stop) is wired to the domain layer, persisted
immediately (via `apply_transition`), and buttons remain disabled a few
milliseconds after use (300 ms debounce already in place — verify all actions incl.
start-with-backdating go through `DebounceClock` + `mark_used`, and that queued
`TabAction`s persist before/without needing extra interaction). May be mostly
tests + small fixes; may end with a short fix plan instead of code changes.

Steps: same full cycle (spec may be a short verification-oriented spec).

### Cycle D — TODO Task 5: Front-end spec + verification + docs  [front-end]

Pre-analysis: umbrella task — consolidate wave-level front-end technical spec
(4.1a artifacts) and verification report (4.5a artifacts), confirm container
harness green (`scripts/dev-checks.sh`), and update `.agent/project-structure.md`
+ `.agent/project-info/architecture.md` (+ `docs/egui-ui-conventions.md` if UI
conventions changed). Also the final `.agent/project-info/context.md` update
(required closing step).

Steps: same full cycle; 4.4 (docs) is the core of this cycle.

## Task Execution Sequence (task tool invocations)

- Step 2: Git Feature Branch Setup => implementer
- Step 3: Version Update (no bump decision) => implementer
- Cycle A: Task 1 — 4.1a => frontend-specialist; 4.1b => architector; 4.2 =>
  implementer; 4.3 => code-reviewer + code-simplifier (then fix => implementer);
  4.4 => docs-specialist; 4.5a => frontend-specialist; 4.5b => architector; 4.6 => implementer
- Cycle B: Tasks 2+3 — same sub-step chain
- Cycle C: Task 4 — same sub-step chain
- Cycle D: Task 5 — same sub-step chain
- Step 5: TODO File Completion => implementer (rename TODO `-DONE`, clean tmp files,
  commit, merge `feat/wave3-timer-lifecycle-ui` to `main`, delete branch, push
  `main` to `origin` only)
- Step 6: Finish (summary + next-TODO handoff text)

## Error Handling / Escalation

- Sub-agent failure → resume/retry with smaller steps; 3 review-cycle cap in 4.3;
  persistent failure → escalate to user.
- Known open Wave-2 items NOT in Wave 3 scope (do not touch silently): Q1
  stale-frame escalation (planner amendment territory), sizing estimate-drift,
  monitor-None risk, README Wave-6 pass, `dev-checks.sh --all-targets`, Q2 APPDATA
  fallback. Checkpoint scheduling/restore = Wave 4; settings UI = Wave 5.
