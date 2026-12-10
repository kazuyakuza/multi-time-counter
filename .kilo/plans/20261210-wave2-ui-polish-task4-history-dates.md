# Task 4 Implementation Plan — History Shows Both ISO Dates (Wave 2 Follow-up)

> Sub-step 4.1b of the Critical Workflow for TODO Task 4
> (`.agent/todos/20261210/20261210-todo-1-wave2-ui-polish.md` §"Task 4").
> Global plan (D-E binding): `.kilo/plans/20261210-wave2-ui-polish.md`.
> Spec revision R4 (binding): `.kilo/plans/20261209-wave2-app-shell-tabs-frontend-spec.md` §R4, §V28.
> Target implementer: JUNIOR developer under 50% restriction (step 4.2 only).
> Front-end related task: the Critical Workflow applies 4.1a (done — R4 above) and
> later 4.5a verification; this plan covers ONLY the 4.2 implementation sub-step.

## 1. Task Statement (verbatim source of truth)

> ### Task 4: History shows both ISO dates
> - History cards must show BOTH the started ISO date/time AND the stopped
>   ISO date/time (currently only the stop date is shown).

## 2. Fixed Decisions (do NOT re-decide)

- **D-E (global plan):** history card adds the `Started: <iso>` line above
  `Stopped: <iso>` (reuses `time::format_iso_utc` of the start timestamp;
  `-` fallback rule as today). No state-model change.
- **R4 (spec):** replace the state-exclusive timestamp renderer with an
  unconditional first line `Started: <format_iso_utc(timer.started_at())>`
  for every card state; for `TimerState::Stopped` only, render a second line
  immediately below it: `Stopped: <format_iso_utc(stopped_at)>`, preserving
  the existing `"-"` fallback when `stopped_at()` is `None`. Labels and
  capitalization stay exactly `Started:` / `Stopped:`. Both lines use the
  18 px Body style (default egui Body — no explicit size call on these lines).
- **Carry-forward constraints from Task 3's 4.5b (MUST be honored):**
  1. The `Started:` line goes ABOVE the `Stopped:` line inside
     `TimerCard::show`, conditional on the timer's stopped state — NO new card
     variants, NO new `TimerCard` params, NO second renderer; do NOT touch the
     active-list wiring in `tabs.rs`.
  2. Card metrics frozen: `style` constants, `CARD_SECTION_SPACING` calls,
     name/elapsed/separator layout, trailing `add_space(style::CARD_SPACING)`.
     Content-only edit of `render_timestamp` (+ its module doc line).
  3. Styling stays via `super::style` only; no `pub use style;`; Q1 untouched.

## 3. Scope

**In scope (exactly one source file):** `src/app/timer_card.rs` — the
`render_timestamp` method body and the module doc header sentence that
describes the timestamps.

**Out of scope (explicit — implementer MUST NOT touch):**
- `src/app/tabs.rs` (History tab rendering path and `render_cards` are
  unchanged; the card already renders for stopped timers).
- `src/app/style.rs`, `src/domain/**`, `src/persistence/**`, `src/time/**`.
- Task 5 window sizing, Task 6 docs/spec/verification artifacts, active-list
  order (Task 3 done), card metrics/spacing, Q1 repaint semantics.
- Any test file: rendering files are untested per project conventions
  (spec §1.3 "egui files stay thin renderers"; D-H). No new tests; no pure
  helper emerges from this change (the method remains egui-side formatting
  only), so no test placement is required.

## 4. Pre-Implementation Facts (verified in current code)

- `src/app/timer_card.rs` is 112 lines (< 200 limit; change is net ±2 lines).
- `Timer::started_at() -> UnixSeconds` exists (`src/domain/timer.rs` line 91)
  and `Timer::stopped_at() -> Option<UnixSeconds>` exists (line 95). Both are
  already imported/used in `timer_card.rs` via `timer.` calls.
- Stopped timers always have a start time recorded: `Timer::start` sets
  `started_at` (creation IS start) and `stop` (`apply_transition` →
  `record_stop_time`) does not clear it; `from_record` requires `started_at`
  as a plain field. Therefore no `-` fallback is needed or allowed for the
  `Started:` line — the existing unconditional running-path expression
  `format_iso_utc(timer.started_at())` is reused verbatim.
- Current `render_timestamp` (lines 65–79) renders state-exclusively:
  `Stopped` → `Stopped: <iso>` only; all other states → `Started: <iso>`.
  This is the only method being edited.
- Running/paused path: the `_ =>` arm already prints `Started: <iso>`; the
  new code keeps that exact line unconditionally, so Running/Paused output is
  byte-identical.
- `TimerState` remains used after the edit (`render_buttons` matches on it),
  so imports stay valid.

## 5. Implementation Steps (tiny, ordered)

### Step 1 — Pre-flight git/branch check (STOP condition)

1. Run `git rev-parse --abbrev-ref HEAD` (Windows host shell, single command).
   - MUST be exactly `feat/wave2-ui-polish`. If not: STOP, do nothing, report
     the branch name back to the caller. No checkout/branch creation here
     (branch setup is restricted to Critical Workflow step 2).
2. Run `git status --short` (read-only). Note unstaged entries. Expected
   noise that MUST NOT be staged in Step 6: `logs/` and `*.log` (gitignored),
   `.playwright-mcp/`, the modified spec file
   `.kilo/plans/20261209-wave2-app-shell-tabs-frontend-spec.md` (spec
   revision), other tasks' plan/verification `.md` files under `.kilo/plans/`.
   Untracked source files other than `src/app/timer_card.rs` must not exist;
   if any appear, STOP and report instead of staging them.
3. Read `.gitignore` (project root) to reconfirm compliance (gitignore rule).

### Step 2 — Edit `src/app/timer_card.rs`

**2a. Module doc header (self-documenting accuracy only).** Current line 2:

```rust
//! One timer card: display name, live HH:MM:SS elapsed readout, start (or
```

Replace the first sentence of the doc header so it reads (lines 1–3):

```rust
//! One timer card: display name, live HH:MM:SS elapsed readout, start ISO
//! date/time (plus, for stopped timers, the stop ISO date/time beneath it),
//! and the state-valid action buttons with debounce.
```

(Keep the remainder of the doc comment lines exactly as-is; only these three
lines change.)

**2b. `render_timestamp` — the functional change.** Replace the entire current
method body (lines 65–79) with this exact final code:

```rust
    fn render_timestamp(&self, ui: &mut egui::Ui) {
        let timer = self.stored_timer.timer();
        ui.label(format!("Started: {}", format_iso_utc(timer.started_at())));
        if let TimerState::Stopped = timer.state() {
            let stop_text = timer
                .stopped_at()
                .map(format_iso_utc)
                .unwrap_or_else(|| "-".to_string());
            ui.label(format!("Stopped: {stop_text}"));
        }
    }
```

Properties to preserve exactly (reviewer will diff against these):
- First label is unconditional — every card state renders
  `Started: <format_iso_utc(timer.started_at())>` (same string shape as the
  old running/paused arm).
- The `Stopped:` line is conditional on `TimerState::Stopped` (single-section
  `if let` — complies with the single-section boolean rule).
- `"-"` fallback preserved only for `stopped_at() == None` (same
  `map(format_iso_utc).unwrap_or_else(|| "-".to_string())` shape).
- No `Small`, no `Monospace`, no `.size(...)` on either line: both lines are
  default egui Body (18 px via app-wide `style::apply`).
- `timer_card.rs` stays rendering-only: no params added to `TimerCard`, no new
  methods, no second renderer, `show()` untouched (spacing calls and button
  rendering remain as-is).

### Step 3 — Static self-verification (before the gate)

1. `src/app/timer_card.rs` total lines ≤ 200 (expected ≈ 112–114). Report the
   actual count in the completion summary.
2. Confirm `tabs.rs` diff is empty (`git diff --stat` shows only
   `src/app/timer_card.rs`).
3. Confirm running/paused path untouched by inspection: the unconditional
   `Started:` label is identical to the previous `_` arm's label expression.

### Step 4 — Container gate (alpine-vm MCP; exit code authoritative)

1. Call `alpine-vm_vm_status` FIRST (mandatory; before any VM command).
2. Run the full dev-check harness (single command, no chaining):

```
docker compose -f /multi-time-counter/docker-compose.yml run --rm rust sh scripts/dev-checks.sh
```

3. Acceptance: the command's exit code is 0 AND the combined output ends with
   `ALL CHECKS PASSED` (this covers fmt-check, `cargo check --locked`,
   `cargo test --locked` (existing 144 tests), `cargo clippy --locked -- -D
   warnings`). If anything fails: STOP, do NOT commit, report the failing
   check name from the log path `logs/checks/dev-checks-<ts>.log` content
   shown in the output. Never stage `logs/`.

### Step 5 — Windows release cross-build check (link sanity)

Run via the VM (vm_status already confirmed in Step 4; single command):

```
docker compose -f /multi-time-counter/docker-compose.yml run --rm -e CARGO_TARGET_X86_64_PC_WINDOWS_GNU_LINKER=x86_64-w64-mingw32-gcc rust cargo build --locked --release --target x86_64-pc-windows-gnu
```

Acceptance: exit code 0 (release Windows binary still links; no new
dependencies or subsystem changes are involved, so objdump subsystem checks
are NOT required here — those belong to Task 1). On failure: STOP, report.

### Step 6 — Commit (single commit; gitignore-compliant)

1. Run `git status --short`; confirm only `src/app/timer_card.rs` is to be
   staged. Do NOT use `git add .` or `git add -A`.
2. Stage exactly: `git add src/app/timer_card.rs` (single command).
3. Verify nothing gitignore-matching is staged: `git status --short` again;
   if `logs/`, `.playwright-mcp/`, spec revision, or other plan artifacts
   appear staged, unstage them (`git restore --staged <path>`) and re-verify.
4. Commit with this exact message:

```
feat(app): show started and stopped dates on history cards
```

5. Confirm the commit: `git status --short` shows a clean staging area
   (unstaged artifacts may remain; they were pre-existing).

### Step 7 — Completion signal

Report to the caller, explicitly:
- What was done: `render_timestamp` now renders `Started:` unconditionally and
  `Stopped:` only for stopped timers (above/below order as specified);
  module doc line updated; gate `ALL CHECKS PASSED` (exit 0); Windows release
  cross-build exit 0; single commit created on `feat/wave2-ui-polish`.
- What was NOT done: no tests added (rendering is untested per conventions —
  state this explicitly), no `tabs.rs`/domain/style changes, no Task 5/6
  work, no Q1 changes, no TODO `[DONE]` mark (that is step 4.6, a separate
  sub-agent task), no push (restricted to step 5 of the workflow).
- The `timer_card.rs` line count after the edit.

## 6. Review Points for 4.3 (informational — separate sub-agent steps)

- Diff must contain ONLY `src/app/timer_card.rs`; only `render_timestamp` +
  the 3 doc header lines changed.
- R4 conformance: labels `Started:` / `Stopped:`, Started-first order,
  `-` stop fallback, Body sizing, zero buttons on history cards (unchanged).
- V28 (spec §R7) is the operator-facing acceptance item for 4.5a.

## 7. Risk Notes

- Minimal risk: pure content-only label change in one egui renderer; no
  domain, persistence, timing, or layout-metric changes; card height grows
  slightly for history cards only in the operator GUI (Task 5's
  `CARD_HEIGHT_ESTIMATE = 176.0` already includes "History dates" — do not
  touch it here).
- If the branch, gate, or cross-build check fails at any point: pause and
  report to the caller per Critical Workflow error handling; do NOT retry
  with variations, do NOT commit partial work.
