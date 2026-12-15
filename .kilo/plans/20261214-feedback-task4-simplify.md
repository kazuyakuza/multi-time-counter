# Task 4 (20261214) — Step 4.3 Code Simplification Plan

- **Role:** code-simplifier (Critical Workflow step 4.3)
- **Date:** 2026-12-14
- **Branch:** `feat/operator-feedback-batch` — implementation UNCOMMITTED; this plan makes NO commits
- **Inputs reviewed:** working-tree diff of all 13 modified/new Task 4 files, `.kilo/plans/20261214-feedback-task4-history-remove-restore.md`, `.kilo/plans/20261214-feedback-task4-history-remove-restore-frontend-spec.md` (R1–R22), `.kilo/rules/`
- **Executor:** junior developer, ZERO structural/architectural/scope discretion — execute the single step below exactly, nothing else

## Verdict

The implementation is remarkably close to the plan's verbatim code. One tiny local dedup applies (Step 1). No structural change, no new TODO file needed.

## Step 1 — Deduplicate the id-scan in `history_removals.rs` (only change)

File: `src/app/app_state/history_removals.rs`

`is_id_visible` re-implements the same `stopped_timers` id scan that the free
helper `visible_position` (same file) already provides. Delegate instead.
Semantics are identical: `Vec::any(|t| t.id() == id)` ≡ `Vec::position(|t| t.id() == id).is_some()`.
No signature, no call-site, no visibility, no behavior change.

Replace exactly:

```rust
    fn is_id_visible(&self, timer_id: i64) -> bool {
        self.stopped_timers
            .iter()
            .any(|stored_timer| stored_timer.id() == timer_id)
    }
```

with:

```rust
    fn is_id_visible(&self, timer_id: i64) -> bool {
        visible_position(self, timer_id).is_some()
    }
```

Net effect: file 103 → 100 lines; `append_not_already_visible` keeps its
single-section `!self.is_id_visible(...)` condition (plan §7.3.2 sanctioned name).

## Verification (mandatory after Step 1)

1. `vm_status`, then the full gate:
   `docker compose -f /multi-time-counter/docker-compose.yml run --rm rust sh scripts/dev-checks.sh`
   Required: exit 0 and `ALL CHECKS PASSED`, ≥250 tests.
2. `wc -l src/app/app_state/history_removals.rs` ≤ 200 (expected 100).
3. Do NOT commit. Do NOT touch any other file. If the gate fails for any reason
   outside Step 1's change, STOP and report to the caller.

## Reviewed and deliberately NOT changed (locked or compliant — do not "improve")

1. **Caps all pass** (measured): app_state.rs 199, app_state_sources.rs 14,
   history_removals.rs 103, tabs.rs 178, timer_card.rs 189, debounce.rs 112,
   action_drain.rs 169, history_restore_dialog_state.rs 51,
   history_restore_dialog.rs 63, tempus_deck_app.rs 140,
   tempus_deck_app/window.rs 95, style.rs 120, mod.rs 45,
   app_state_ordering_tests.rs 173, debounce_tests.rs 145,
   app_state_history_tests.rs 152, action_drain_history_tests.rs 168,
   history_restore_dialog_state_tests.rs 43 — all ≤200 and inside the §6 budget;
   every new method/test body ≤50 lines; no nesting >2; no >2-param function
   beyond the established param-object exceptions (`ActionDrain`,
   `HistoryRestoreDialogView`); no multi-section boolean; no commented-out or
   dead code; no extra imports (verified `use std::path::{Path, PathBuf}` in
   app_state.rs is still needed by `database_path`).
2. **Test-fixture duplication** (`visible_stopped_ids`/`stopped_ids`,
   `pause_timer`/`pause`, `local_sources`/`sources`, `create_stopped`): the
   duplicate files sit in different `#[path]` subtrees whose helpers are
   private siblings; plan §7.10.1 mandates the local transition fns by name
   and §7.10.3 mandates LOCAL fixtures in `action_drain_history_tests.rs`
   ("shared test helpers are unreachable"), while §7.10.2 limits the ordering
   file to EXACTLY one added test. Sharing them would require widening
   visibility or editing existing tests — both prohibited (plan §5, §8).
3. **`pub` on `HistoryRestoreDialogState`/`HistoryRestoreDialogView`**: plan
   §7.6 shows this exact code; both modules are private in `mod.rs` and NOT
   re-exported (spec R22/plan §7.9), so effective visibility never escapes the
   crate. Changing `pub`→`pub(crate)` would contradict the plan's verbatim
   snippets.
4. **`HISTORY_ACTION_SPACING` duplicating the 8.0 value** of
   `CARD_SECTION_SPACING`: R16 mandates exactly this one new named constant;
   reusing the card token would violate R16 and pin unrelated semantics.
5. **`partition_stopped_rows` two-vector body**: plan §7.3.2 gives it verbatim
   (locked); temp-table module design, TabAction variants, debounce keys,
   dialog text/precedence and extraction boundaries are locked per spec.
6. **No redundant clones in the remove/restore paths**: remove moves by value,
   restore uses `std::mem::take`; the only clone inside `reload_from_db`
   (running ∪ paused merge) predates Task 4 and is outside scope.
