# Wave 5 Task 3 — Code Review Fix Plan (cycle 1) — [CRITICAL]

- **Workflow step:** Task 3, 4.3 code review follow-up (fixes only)
- **Date:** 2026-12-21
- **Branch:** `feat/wave5-settings-hourly-rate` (version `0.4.0`)
- **Reviewed commits:** `19faeec` (A), `555524e` (B)
- **Executor:** implementer (junior, under 50% restriction — apply only the pinned edits below; do not widen scope)
- **Scope:** `src/` edits for the two findings below only. No docs, TODO, spec/plan edits, dependency changes, Task 4 work, or push.

## Findings

| # | Severity | Finding | Requirement |
|---|---|---|---|
| 1 | CRITICAL | With hourly rate mode **OFF** (the default), `TabView::show_new_timer_button` unconditionally resolves `self.creation_rate_draft.resolved_rate()`. At boot the draft is seeded checked with the default amount `0.0`, and `HourlyRate::new(0.0)` is valid (`src/domain/hourly_rate.rs`), so every timer created while the mode is off stores `hourly_rate = 0.0`, and its card shows `Rate: ¤ 0.00/h — Total: ¤ 0.00` (and its info window shows rate/cost rows). This occurs even with fresh default settings. | TODO Task 3 ("Mode is an app setting, OFF by default"; rate decision applies "when the mode is active"); spec R1, R4, V1, V4, OP-T3-1 ("Fresh settings (mode off): … Create several timers: no card shows a rate/total row; … the DB rows contain no rate values") |
| 2 | CRITICAL | `src/app/action_drain.rs` is **201 physical lines** (left by the new `#[cfg(test)]` import restore), exceeding the hard 200-line file cap. | `.kilo/rules/max-lines-per-file.md`; spec R15; 4.1b plan §1/§6 contingency 3/§9 (`action_drain.rs` projected ~193; STOP if >200) |

## Fix steps

### Step 1 — Mode-gated rate resolution (Finding 1)

1. In `src/app/creation_rate_draft.rs`, insert this method immediately after `resolved_rate` and before `reconcile_rate` (file grows 66 → ~77 lines):

```rust
    /// Mode-gated decision (R1/R4/R10): while the mode is disabled no rate is
    /// captured, even though the retained draft still holds its decision.
    pub fn resolved_rate_for_mode(&self, mode_enabled: bool) -> Option<f64> {
        if !mode_enabled {
            return None;
        }
        self.resolved_rate()
    }
```

2. In `src/app/tabs.rs`, inside `show_new_timer_button`, replace:

```rust
                hourly_rate: self.creation_rate_draft.resolved_rate(),
```

with:

```rust
                hourly_rate: self.creation_rate_draft.resolved_rate_for_mode(
                    self.app_state.settings().hourly_rate_mode_enabled(),
                ),
```

File grows 163 → ~166 lines. No other change in `tabs.rs` (the mode check in `show_creation_controls` stays; the draft is still retained across mode toggles).

3. In `src/app/creation_rate_draft_tests.rs`, append (file grows 58 → ~65 lines):

```rust
#[test]
fn resolved_rate_is_none_when_mode_is_disabled() {
    let draft = CreationRateDraft::new(25.0);
    assert_eq!(draft.resolved_rate_for_mode(false), None);
    assert_eq!(draft.resolved_rate_for_mode(true), Some(25.0));
}
```

Behavior after the fix: mode ON → checked+valid draft yields `Some(amount)`, unchecked/invalid yields `None`; mode OFF → payload is always `None` (timer created unrated; no card/info rate content), while the draft keeps its retained checked/amount state for the next mode enable. No domain/persistence/drain/AppState change.

Planner note (not an implementer action): the 4.1a spec (§2.1.4, R10) and 4.1b plan (Step 5.1 `show_new_timer_button`) omitted the mode gate; the planner should pin it in the spec/plan artifacts so 4.5a verification cites the corrected contract.

### Step 2 — Restore `action_drain.rs` to ≤200 lines (Finding 2)

1. In `src/app/action_drain.rs`, replace the import block (currently lines 20–24):

```rust
use crate::domain::TimerAction;

#[cfg(test)]
use crate::domain::OffsetSegments;
use crate::persistence::{TimerDetailsUpdate, TimerTransition};
```

with exactly:

```rust
use crate::domain::TimerAction;
use crate::persistence::{TimerDetailsUpdate, TimerTransition};
```

(removes 3 lines: 201 → 198).

2. In `src/app/action_drain_repaint_tests.rs`, replace line 12:

```rust
use crate::domain::{EventKind, TimerState, UnixSeconds};
```

with:

```rust
use crate::domain::{EventKind, OffsetSegments, TimerState, UnixSeconds};
```

(file stays 116 lines).

3. In `src/app/action_drain_pause_all_test_helpers.rs`, replace line 7:

```rust
use crate::domain::{EventKind, UnixSeconds};
```

with:

```rust
use crate::domain::{EventKind, OffsetSegments, UnixSeconds};
```

(file stays 89 lines).

These are the only action-drain child test modules that relied on the parent's test-only `OffsetSegments` import through `use super::*`; `action_drain_creation_tests.rs` already imports `OffsetSegments` explicitly. Verify with `rg -n "OffsetSegments" src/app/action_drain*`.

### Step 3 — Verification and commit

1. Re-check touched file line counts: `creation_rate_draft.rs` (~77), `creation_rate_draft_tests.rs` (~65), `tabs.rs` (~166), `action_drain.rs` (must be **≤200**, expected 198), `action_drain_repaint_tests.rs` (116), `action_drain_pause_all_test_helpers.rs` (89). Every `src/` file ≤200 lines; every function/test body ≤50 lines; depth ≤2; ≤2 args.
2. Container gate (Alpine VM; `alpine-vm_vm_status` first; host Cargo prohibited), run exactly:

```text
docker compose -f /multi-time-counter/docker-compose.yml run --rm rust sh scripts/dev-checks.sh
```

Required: exit code 0 and `ALL CHECKS PASSED` (fmt-check, locked check, tests, clippy). Expected test count: **388** (387 + 1 new test).
3. Read `.gitignore`, run `git status`, stage ONLY the six files touched by Steps 1–2, and commit once (e.g. `fix(rate): gate creation rate on mode and restore file cap`). No amend, no push. Do not stage the untracked plan/spec files; do not touch docs, TODO, Cargo files, or Task 4.

## Reviewed deviations accepted without action (for the record)

1. **`Response::labelled_by` + `.fixed_decimals(CREATION_RATE_DECIMALS)` in `creation_rate_input.rs`:** accepted. `Response::labelled_by` is the established repo pattern for labelling editors (`settings_hourly_rate.rs:63,75`, `info_window.rs:119,125`, `initial_time_input.rs:88`), and `fixed_decimals(CREATION_RATE_DECIMALS)` mirrors Task 1's rate editor and keeps the spec-declared constant used. Local detail; the checkbox label still names the editor (R14) and the two-decimal display matches R5/R7. No action.
2. **`#[cfg(test)]` import restore in `app_state.rs` and `action_drain.rs`:** technique accepted (the `#[path]` test children import domain types through `use super::*`; keeping production builds warning-free requires the test-only gate). In `app_state.rs` (182 lines) no action. In `action_drain.rs` the technique caused the 201-line cap breach — fixed by Finding 2, not by reverting the test imports.
3. **Pre-authorized `tempus_deck_app/views.rs` contingency:** accepted. Extraction of `show_info_windows` / `show_history_restore_dialog` is verbatim with `pub(super)` visibility, `mod views;` declared, call sites unchanged; parent `tempus_deck_app.rs` is 172 lines, `views.rs` 46 lines. Matches 4.1b plan §6.1.
4. **Commit A (`19faeec`) not independently compilable:** accepted as a **plan inconsistency**, not an implementer overstep. The implementer followed the pinned commit file lists and §7 module split literally; the plan placed `tabs.rs` (which imports `creation_rate_input::CreationRateInput`) in commit A while placing `creation_rate_input.rs` and its `mod` declaration in commit B. Final tree compiles and the gate passed; history must not be amended/rewritten. Future plans should place `creation_rate_input.rs` + its declaration in A or move the `tabs.rs` creation-row edit to B.
5. **Proactive `cargo fmt` before commits:** accepted. No unrelated files or assertions changed; both commits contain only Task 3 files; gate green.

## Other review evidence (no action)

- Explicitly unchanged files have empty diff `7381048..555524e`: `src/domain/`, `src/persistence/`, `src/settings/`, `debounce.rs`, `style.rs`, `info_window_details.rs`, `info_window_state.rs`, `initial_time_draft.rs`, `initial_time_input.rs`, `window_sizing.rs`, `main.rs` (R3/R6/R8/R12/R13/D1/D2/D3).
- 29 `ActionDrain {` test literals across the 8 fixture files updated mechanically with `creation_rate_draft: &mut rate_draft,`; the two `CreateTimer` literals in `action_drain_repaint_tests.rs` gained `hourly_rate: None,`; no assertion weakened (D4).
- Required new tests present and named as planned: `creation_rate_draft_tests.rs` (7), `app_state_creation_tests.rs` (4 — rated persistence/restart, unrated `None`, invalid rate rejected with nothing created, legacy `create_timer` stores `None`), `action_drain_creation_tests.rs` (3 — payload reaches domain, success resets both drafts, failure preserves both drafts + repaint false), `settings_rate_tests.rs` (+2 — defaults-save reconciles amount only, mode toggle never touches the draft; existing preservation/reconcile tests unchanged), `card_rate_row_tests.rs` (6 — pinned format, zero cost, `Err`/`Ok(None)` ⇒ `unavailable`, no-rate ⇒ no row, display-only symbol).
- Card row placement (after `From:`, before optional `To:`), pinned text format, `TIMER_TIMESTAMP_TEXT_SIZE`, zero cost math (reuses `counted_cost`), info-window zero diff, debounce reuse with `debounce.rs` untouched, and settings drain reconcile-only-on-defaults-success all match the spec/plan.
- Reviewer performed read-only inspection only: no `src/` edits, no gate run, no commit.
