# Task 5 — 4.3 Code Simplification Plan (code-simplifier)

- **Date:** 2026-12-14 · **Workflow step:** 4.3 (simplifier side only; no implementation, no commit)
- **Inputs reviewed:** working-tree diff of `src/app/{debounce,tabs,tempus_deck_app,action_drain,mod,debounce_tests}.rs` + new `src/app/{pause_all_button,action_drain_pause_all_test_helpers,action_drain_pause_all_tests,action_drain_repaint_test_helpers,action_drain_repaint_tests}.rs`; `.kilo/plans/20261214-feedback-task5-pause-all-q1.md`; `.kilo/plans/20261214-feedback-task5-pause-all-frontend-spec.md` (R1–R24); `.kilo/rules/`
- **Evidence run:** container `cargo fmt --check` on the exact working tree (VM MD5s match host) → FMT_CLEAN, exit 0. Read-only; no source modified.
- **Verdict:** implementation is near-verbatim to the locked plan contracts. **3 micro-items total: 1 recommended (S1), 2 optional requiring caller adjudication (S2, S3).** No structural redesign needed; no behavior changes proposed.

## 1. Locked non-goals (must NOT be touched — spec/plan authority)

1. Two-site post-drain repaint rule (R19) and the exact R18 contribution matrix (spec §7 R18; plan Step 4.2.4/4.2.5).
2. Pause-all click-time `Vec<i64>` id capture (R3 — the intermediate Vec is the spec's snapshot contract, not a removable allocation; direct iteration-while-pushing would violate R3 wording).
3. Independent global gate design in `debounce.rs` (R7) and the verbatim R13 debounce tests.
4. Spec-named tests (`pause_all_batch_pauses_only_running_and_persists_each_pause`, `empty_pause_all_batch_is_noop`, `stale_pause_after_stop_reloads_and_batch_continues`, the seven R22 names) — names and scenario coverage are locked; bodies may only change via S1–S3.
5. Per-test local four-field `ActionDrain` literal — plan Step 4.2.9 explicitly forbids a multi-arg drain-construction helper (max-args rule; ActionDrain is the param object). The 4×/7× repetition is a deliberate locked decision.
6. `action_drain_history_tests.rs` — plan Step 4.2.8 mandates byte-untouched.
7. No new style tokens, no `app_state.rs`/`style.rs` edits, no `TabAction`/`DebounceAction` changes.

## 2. Simplification items

### S1 — Remove dead binding `let _second_id` [RECOMMENDED, zero risk]

- **File:** `src/app/action_drain_repaint_tests.rs`, line 71 (inside `remove_and_restore_report_actual_acceptance`).
- **Why:** the bound value is never read again; the repo precedent `action_drain_history_tests.rs:151-152` calls `create_stopped` as a bare statement. Behavior identical (the second stopped timer is still created, which the scenario requires).
- **Exact edit** (single line, replace):
  - old: `    let _second_id = create_stopped(&mut state, UnixSeconds::new(1_700_000_100));`
  - new: `    create_stopped(&mut state, UnixSeconds::new(1_700_000_100));`
- **Budget:** file stays 199 lines; helper/test line counts unchanged.

### S2 — Move inline stopped-ids snapshot into the Pause-all helper module [OPTIONAL — caller adjudicates]

- **Why:** `action_drain_pause_all_tests.rs` lines 54 and 69 each inline `state.stopped_timers().iter().map(StoredTimer::id).collect();` — duplicated lookup logic. R12 states the helper module owns "small create/transition/event lookup helpers" and the test module owns "only the scenarios/assertions"; this move aligns with that sentence and mirrors the existing `visible_stopped_ids` in `action_drain_repaint_test_helpers.rs:82-84`.
- **Caveat:** plan Step 4.2.8 lists the helper functions as an "exact" set; this adds one, a benign deviation that Phase 4.5b adherence could flag. Apply only if the caller accepts the deviation; otherwise keep as-is (the duplication is 2 lines).
- **Exact edits (junior-ready, three steps):**
  1. In `src/app/action_drain_pause_all_test_helpers.rs`, insert between `active_ids` (ends line 72) and `event_kinds` (starts line 74), preserving one blank line between fns:
     ```rust
     pub(super) fn visible_stopped_ids(state: &AppState) -> Vec<i64> {
         state.stopped_timers().iter().map(StoredTimer::id).collect()
     }
     ```
     (`StoredTimer` is already imported at line 12; no import changes anywhere.)
  2. In `src/app/action_drain_pause_all_tests.rs` line 54, replace:
     - old: `    let stopped_before: Vec<i64> = state.stopped_timers().iter().map(StoredTimer::id).collect();`
     - new: `    let stopped_before = visible_stopped_ids(&state);`
  3. In the same file line 69, replace:
     - old: `    let stopped_after: Vec<i64> = state.stopped_timers().iter().map(StoredTimer::id).collect();`
     - new: `    let stopped_after = visible_stopped_ids(&state);`
- **Budget:** helpers 90 → 93 lines; tests 132 → 132 lines. Both ≤ 200. `empty_pause_all_batch_is_noop` body stays ≤ 50 lines (unchanged length).

### S3 — Drop provably redundant inner `#[cfg(test)]` [OPTIONAL — frees 1 line, caller adjudicates]

- **File:** `src/app/action_drain_repaint_tests.rs`, line 4 (`#[cfg(test)]` immediately above the `#[path = "action_drain_repaint_test_helpers.rs"] mod repaint_test_helpers;` declaration).
- **Why:** the file itself is compiled only through `#[cfg(test)] #[path = ...] mod repaint_tests;` (`action_drain.rs:183-185`), so the nested attribute can never change behavior — redundant code per the 4.3 checklist. Deleting only line 4 keeps the file 199 → 198 lines (margin 1 → 2 against the 200 cap).
- **Caveat:** plan Step 4.2.11's snippet includes the attribute verbatim — same adherence-deviation class as S2; skip if the caller wants strict plan-literal test scaffolding.

## 3. Verified non-findings (evidence — no action)

1. **Caps:** `tabs.rs` 195, `action_drain.rs` 185, `debounce.rs` 127, `debounce_tests.rs` 185, `tempus_deck_app.rs` 145, `mod.rs` 47, `pause_all_button.rs` 51, `..._pause_all_tests.rs` 132, `..._pause_all_test_helpers.rs` 90, `..._repaint_tests.rs` 199, `..._repaint_test_helpers.rs` 110 — all ≤ 200. `app_state.rs`/`style.rs` untouched (verified via `git status`).
2. **Method lengths:** largest new bodies — `stale_pause_after_stop_reloads_and_batch_continues` 42 lines, `empty_pause_all_batch_is_noop` 40, `drain` 18, `show_running_action_row` 10 — all ≤ 50.
3. **Depth:** max nesting is level 2 everywhere (closure inside method; `for` inside `drain`; no third-level blocks).
4. **Args:** every new fn ≤ 2 params (+`self`); `PauseAllButton`/`ActionDrain` param objects are the sanctioned exception (plan Step 4.2.2 binding detail).
5. **Boolean conditions:** the only `&&` lives in the named `pause_all_enabled(any_running, gate_open)` helper return expression (rule-compliant extraction, spec §3.2); `removed_history_timer_count() != 0`, `if repaint_required`, `if response.clicked()` are single-section.
6. **Privacy:** `mod pause_all_button;` private in `mod.rs`, no re-export; `pause_all_enabled` is a private free fn (same file shape as `timer_card.rs` free helpers); `pub` fields limited to the three param objects' established convention; test helpers `pub(super)` (minimum needed for sibling reachability).
7. **Redundant clones in the pause-all queue path:** `AppState::running_timers()` returns `&[StoredTimer]` (no clone); `StoredTimer::id(&self) -> i64` is a copy; `tabs.rs` passes `&mut *self.debounce` / `&mut *self.actions` reborrows (same pattern as existing `render_cards`, required by the borrow checker — not removable); no `.clone()` appears in any Task 5 diff hunk. The single `Vec<i64>` allocation is the R3-locked click snapshot.
8. **Dead code:** all new/changed functions and every test helper are referenced (checked cross-file; clippy `-D warnings` is part of the gate). Only S1's binding is dead.
9. **Drain non-short-circuit:** `drain` accumulates via `|=` over a `for` loop; `Iterator::any` was correctly NOT used (would short-circuit, violating R18).
10. **Two-site rule:** `tempus_deck_app.rs` has exactly two post-drain repaint sites in the R19 order; no `request_discard`, no pre-scan, renderer/drain remain egui-free.
11. **Formatting risk:** `cargo fmt --check` passes on the exact tree, so no line inflation is pending; the brace-wrapped `RemoveHistoryTimer`/`RestoreRemovedHistoryTimers` match arms are rustfmt-canonical (do not hand-collapse — would fail fmt).

## 4. Duplication between the two new test-helper files — necessity verified [ACCEPTED, no in-task action]

`action_drain_repaint_test_helpers.rs` duplicates ~10 fixture fns (~85 lines) of `action_drain_pause_all_test_helpers.rs` verbatim. Findings:

- **Not compile-forced:** `pause_all_test_helpers` is `pub(super)`-reachable from `repaint_tests` (both are siblings under `action_drain`), so a shared module would compile.
- **Mandated anyway:** spec R22 ("Put reusable local in-memory fixtures in `action_drain_repaint_test_helpers.rs`", nested `#[path]` from the repaint test file) and plan Step 4.2.10 ("own file, own copies; do not import the pause-all helper module") lock the separation; the Task 4 precedent already does the same (`action_drain_history_tests.rs:14-52` owns its own fixture copies and is plan-protected from modification).
- **Cost is test-only:** zero production impact; each drain-test file stays independently readable.
- **Escalation (report only — no TODO file was created per the overwrite-prevention rule):** a future task could consolidate all three drain-test fixture sets (history + pause-all + repaint) into ONE `#[cfg(test)]` fixtures module, removing ~130 duplicated lines. That is a medium test-layout refactor contradicting current locked decisions, so it must be a planner/TODO decision, not a 4.3 patch.

## 5. Near-cap watch (report only)

- `action_drain_repaint_tests.rs` sits at 199/200. Consequence: blank-line separation between the seven `#[test]` items (the style used by every sibling test file) is NOT applicable here — +7 lines would breach the cap. The current compressed spacing is the lesser evil and fmt-stable; record as accepted.
- Any future edit to this file must free a line first (the "at-cap" discipline used for `app_state.rs`); S1/S3 keep it at 199/198.
- `tabs.rs` at 195: healthy for this task (plan §6 headroom rule was ">200 → STOP"; fmt verified clean so no inflation pending). Wave-5 layout-switching additions will need line budget here or another thin-module extraction.

## 6. Implementer execution notes (junior-ready)

1. Apply S1 always. Apply S2 and/or S3 only if the caller explicitly approved them; otherwise skip — do not improvise variants.
2. Make edits verbatim (exact strings above); do not reformat anything else, do not add blank lines to `action_drain_repaint_tests.rs`, do not touch test names, the drain literal, or `action_drain_history_tests.rs`.
3. After any applied edit: re-run the container gate (plan §4): `docker compose -f /multi-time-counter/docker-compose.yml run --rm rust sh scripts/dev-checks.sh` — require exit 0 AND `ALL CHECKS PASSED`; then `wc -l` the touched files (expect repaint_tests 199, pause_all_tests 132, pause_all_test_helpers 93 only if S2 applied).
4. No commits in this step; the single 4.4 commit model is unchanged.
