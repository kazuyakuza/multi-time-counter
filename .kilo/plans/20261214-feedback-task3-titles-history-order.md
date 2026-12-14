# Task 3 Implementation Plan — Remove Double Titles + History Newest First

- **Workflow step:** 4.1b (implementation plan). Covers the full per-task cycle
  execution instructions for 4.2 implementation, 4.3 review, 4.4 documentation,
  4.5 adherence and 4.6 completion, mirroring the Task 1/Task 2 pattern.
- **Date:** 2026-12-14
- **Authority (in order of precedence):**
  1. `.agent/todos/20261214/20261214-todo-1.md` — Task 3 (only)
  2. `.kilo/plans/20261214-feedback-task3-titles-history-order-frontend-spec.md`
     — the 4.1a frontend spec (AUTHORITATIVE for every UI/data decision;
     R1–R13, V1–V18, OP-T3-1..5)
  3. `.kilo/plans/20261214-operator-feedback-batch.md` — decision #5 (History
     ordering) and decision #7 (delete the three heading lines)
- **Implementer restriction:** the ONLY authorized `src/` files are
  `src/app/tabs.rs`, `src/persistence/statements.rs`,
  `src/persistence/timer_reader.rs` and `src/app/app_state_ordering_tests.rs`
  (spec §6 file allowance). Everything else is fixed by this plan.

---

## 1. High-level approach

Task 3 has exactly two outcomes:

1. **Titles:** delete the three inner `ui.heading(...)` calls in
   `src/app/tabs.rs` (currently lines 93, 145, 156). The selector row
   (`Tab::label()`) is the sole tab title. `Tab::label()` itself stays.
2. **History ordering:** a dedicated stopped-state SQL query
   `ORDER BY stopped_at DESC, id DESC` selected only for `TimerState::Stopped`
   in `timer_reader.rs`; the existing reload-only rebuild then returns History
   newest-stop-first with no `app_state.rs` change (the file stays at its
   current 198 lines) and no renderer-side sorting.

Ordering coverage is added as three named tests in the existing
`app_state_ordering_tests.rs` module beside the active-list tests, using the
shared in-memory SQLite fixtures. All Rust/Cargo commands run inside the Docker
container on the Alpine VM via the `alpine-vm` MCP (`vm_status` first) — the
host has no Rust/Cargo and must never run Cargo.

Design constraints inherited from the spec (non-negotiable):

- `app_state.rs`: NO production edit (no sort, helper, field, accessor or test
  module added there). If the implementation seems to need one, the design is
  wrong — return to the dedicated-SQL approach (spec R11).
- Reload-only rebuild: `stopped_timers` is assigned only by
  `AppState::reload_from_db()`; no per-frame sort, no renderer sort, no extra
  cache, no clone, no extra repository method, no join, no index, no migration
  (spec R6/R7/R9).
- Running and Paused ID queries keep the existing ascending-id SQL.
- No dependency, no `Cargo.toml`/`Cargo.lock` change, no sizing/style change,
  no new action variant, no repaint change (spec R8/R9).

## 2. Preconditions (verify before step 1)

1. Current branch is `feat/operator-feedback-batch` (verified 2026-12-14:
   branch active, HEAD `a31ea51`). NO branch creation, switch, merge, rebase,
   or push anywhere in this plan; version stays 0.2.0 (bump already done in
   step 3 of the batch — do not touch `Cargo.toml`).
2. Working tree may contain: modified `.agent/project-info/context.md`
   (4.1a entry) and untracked
   `.kilo/plans/20261214-feedback-task3-titles-history-order-frontend-spec.md`
   (4.1a spec) plus this plan file. These are EXPECTED; do not revert or
   commit them yet — they are committed at the 4.6 completion step.
3. Read before editing (junior implementer):
   `src/app/tabs.rs`, `src/persistence/statements.rs`,
   `src/persistence/timer_reader.rs`, `src/app/app_state_ordering_tests.rs`,
   `src/app/app_state_test_helpers.rs`, `src/app/app_state.rs` (read-only —
   to know the API), `src/app/app_state_details_tests.rs` (pattern for
   `TimerDetailsUpdate`), the 4.1a spec §6, and `docs/egui-ui-conventions.md`
   §3.

## 3. Implementation steps (4.2)

### Step 3.1 — `src/app/tabs.rs`: delete the three heading calls

Three deletions, nothing else in this file. Current line numbers: 93, 145, 156.

1. In `render_running_tab`, delete:
   `ui.heading(Tab::Running.label());`
   The method body then starts with `self.show_creation_controls(ui);`.
2. In `render_history_tab`, delete:
   `ui.heading(Tab::History.label());`
   The method body then starts with the `egui::ScrollArea::vertical().show(...)`.
3. In `render_settings_tab`, delete:
   `ui.heading(Tab::Settings.label());`
   The method body then starts with
   `ui.label("Settings (implemented in Wave 5).");`
4. Do NOT remove `Tab::label()` (the selector row uses it), do NOT add a
   replacement label/spacer/separator/style constant, do NOT change the doc
   comment beyond the heading fact (the current module doc does not mention
   headings — leave it untouched).
5. Verify: the file drops from 159 to 156 lines; `grep -n "ui.heading"` on
   `src/app/tabs.rs` returns nothing; no other `ui.heading` calls ever existed
   in this file, so the selector, card names and Info-window titles are
   unaffected.

Expected result after 3.1:

```rust
fn render_running_tab(&mut self, ui: &mut egui::Ui) {
    self.show_creation_controls(ui);
    egui::ScrollArea::vertical().show(ui, |scroll_ui| {
        self.render_active_cards(scroll_ui);
    });
}
```

### Step 3.2 — `src/persistence/statements.rs`: add the stopped-state query

After the existing constant `SELECT_TIMER_IDS_BY_STATE_SQL` (currently
lines 16–17), add exactly this new `pub(super)` constant (spec R6, verbatim
SQL):

```rust
pub(super) const SELECT_STOPPED_TIMER_IDS_BY_STATE_SQL: &str =
    "SELECT id FROM timers WHERE state = ?1 ORDER BY stopped_at DESC, id DESC";
```

Notes encoded:

- Primary key = `timers.stopped_at DESC` (the persisted stop timestamp,
  written transactionally by `UPDATE_TIMER_STATE_SQL` on stop and validated
  against the final stop event on rehydration). NOT creation id and NOT
  event-row id.
- Tie-breaker = `id DESC` (larger creation id first for equal stop
  timestamps). Lexicographic ISO `YYYY-MM-DDTHH:MM:SSZ` matches
  chronological order — no cast, function or join is added.
- Parameter shape unchanged (`?1` = encoded state), selected column unchanged
  (only `id`).
- Leave every other constant in the file untouched.

### Step 3.3 — `src/persistence/timer_reader.rs`: state-based query selection

Two edits:

1. Extend the import at the top:

   ```rust
   use super::statements::{
       SELECT_EVENTS_BY_TIMER_SQL, SELECT_STOPPED_TIMER_IDS_BY_STATE_SQL,
       SELECT_TIMER_BY_ID_SQL, SELECT_TIMER_IDS_BY_STATE_SQL,
   };
   ```

   (keep the existing alphabetical rustfmt ordering; `cargo fmt` inside the
   container will confirm).

2. In `load_timer_ids_by_state`, select the query with an exhaustive `match`
   and keep the rest of the function byte-identical:

   ```rust
   pub(super) fn load_timer_ids_by_state(
       connection: &Connection,
       state: TimerState,
   ) -> Result<Vec<i64>, StorageError> {
       let timer_ids_sql = match state {
           TimerState::Stopped => SELECT_STOPPED_TIMER_IDS_BY_STATE_SQL,
           TimerState::Running | TimerState::Paused => SELECT_TIMER_IDS_BY_STATE_SQL,
       };
       let mut statement = connection
           .prepare(timer_ids_sql)
           .map_err(StorageError::from_rusqlite)?;
       let rows = statement
           .query_map(params![encode_state(state)], |row| row.get::<_, i64>(0))
           .map_err(StorageError::from_rusqlite)?;
       rows.collect::<Result<Vec<i64>, rusqlite::Error>>()
           .map_err(StorageError::from_rusqlite)
   }
   ```

Encoded decisions:

- `TimerState` is already imported in this file; the match is exhaustive over
  all three variants, so a future state variant forces a compile error here.
- One shared binding/row-collection path after query selection (no duplicated
  query execution code).
- No join, no event-table ordering, no second stopped-list query, no new
  public method; `TimerRepository::list_by_state` and its signature are
  untouched (it already delegates to `load_timer_ids_by_state`).
- File stays below 200 lines (155 + ~4).

### Step 3.4 — `src/app/app_state_ordering_tests.rs`: History ordering tests

Four additions to the existing module (currently 109 lines; the result stays
under the 200-line cap):

1. Extend the persistence import at the top:

   ```rust
   use crate::persistence::{TimerDetailsUpdate, TimerTransition};
   ```

2. Add the ID helper beside `active_ids` (same style):

   ```rust
   fn stopped_ids(state: &AppState) -> Vec<i64> {
       state
           .stopped_timers()
           .iter()
           .map(|stored_timer| stored_timer.id())
           .collect()
   }
   ```

3. Add exactly these three named tests (names, actions, timestamps and
   expected IDs are fixed by spec R10; reuse the existing `three_timer_state`,
   `pause`, `resume`, `stop` helpers):

   ```rust
   #[test]
   fn history_list_sorts_out_of_order_stops_by_stop_timestamp() {
       let (mut state, a_id, b_id, c_id) = three_timer_state();
       stop(&mut state, b_id, UnixSeconds::new(1_700_000_200));
       assert_eq!(stopped_ids(&state), vec![b_id]);
       stop(&mut state, a_id, UnixSeconds::new(1_700_000_300));
       assert_eq!(stopped_ids(&state), vec![a_id, b_id]);
       stop(&mut state, c_id, UnixSeconds::new(1_700_000_100));
       assert_eq!(stopped_ids(&state), vec![a_id, b_id, c_id]);
   }

   #[test]
   fn history_list_breaks_equal_stop_timestamps_by_id_descending() {
       let (mut state, a_id, b_id, c_id) = three_timer_state();
       stop(&mut state, a_id, UnixSeconds::new(1_700_000_100));
       stop(&mut state, b_id, UnixSeconds::new(1_700_000_100));
       stop(&mut state, c_id, UnixSeconds::new(1_700_000_100));
       assert_eq!(stopped_ids(&state), vec![c_id, b_id, a_id]);
   }

   #[test]
   fn history_list_order_survives_pause_resume_and_details_reloads() {
       let (mut state, a_id, b_id, c_id) = three_timer_state();
       stop(&mut state, b_id, UnixSeconds::new(1_700_000_100));
       stop(&mut state, a_id, UnixSeconds::new(1_700_000_200));
       assert_eq!(stopped_ids(&state), vec![a_id, b_id]);
       pause(&mut state, c_id, UnixSeconds::new(1_700_000_300));
       resume(&mut state, c_id, UnixSeconds::new(1_700_000_400));
       assert_eq!(stopped_ids(&state), vec![a_id, b_id]);
       state
           .update_details(TimerDetailsUpdate {
               timer_id: a_id,
               name: "Renamed A".into(),
               comment: "Updated comment".into(),
           })
           .unwrap();
       assert_eq!(stopped_ids(&state), vec![a_id, b_id]);
   }
   ```

Encoded decisions:

- `three_timer_state()` creates ids `a < b < c` (creation order). Test 1
  proves the PRIMARY key is stop timestamp, not creation id descending
  (creation-id-desc would yield `[c_id, b_id, a_id]`) and not stop-event
  insertion order. Every stop timestamp (1_700_000_100+) is later than each
  timer's own start (~1_700_000_000..020), so no domain/persistence constraint
  is bypassed.
- Test 2 proves the id-DESC tie-breaker independently of insertion order.
- Test 3 proves reload-triggering edits (pause/resume of an active timer,
  `update_details` on a stopped timer — name/comment only, never blank) keep
  History order `[a_id, b_id]`.
- Each test body is well below the 50-line cap; nesting stays at the existing
  style (≤2 levels).
- The five pre-existing active-list tests remain UNCHANGED.
- Do NOT add an empty-list History test (covered by existing app-state tests),
  a UI test, or a persistence-level test here — the spec's file allowance does
  not include `src/persistence/tests/`; the existing
  `list_by_state_returns_only_matching_timers` test stays as is (single
  stopped timer → order-agnostic → keeps passing).

### Step 3.5 — NO other code edits

Prohibited in this task (verified against the spec §6 allowance):

- `src/app/app_state.rs` — no edit at all (198-line budget).
- `src/app/style.rs`, `src/app/window_sizing.rs`, `src/app/timer_card.rs`,
  `src/app/tempus_deck_app.rs`, `src/app/action_drain.rs`, `src/main.rs` —
  untouched.
- `src/domain/`, `src/time/` — untouched.
- `src/persistence/tests/` — untouched.
- `Cargo.toml`, `Cargo.lock`, `docker-compose.yml`, `Dockerfile`,
  `scripts/dev-checks.sh` — untouched.

## 4. Container verification gate (4.2, after every code step)

1. Call `alpine-vm_vm_status` FIRST. If the VM is not running/reachable,
   report the blocker to the caller — do not attempt host Cargo.
2. Run the full gate inside the Alpine VM (timeout generous, e.g. 900000 ms):

   ```text
   docker compose -f /multi-time-counter/docker-compose.yml run --rm rust sh scripts/dev-checks.sh
   ```

   Required result: exit code 0 with `ALL CHECKS PASSED` (rustfmt --check,
   cargo check --locked, cargo test --locked, clippy). The exit code is
   authoritative; cargo stderr may be missing from captured VM output (known
   MCP caveat — logs under `logs/checks/`, gitignored).
3. Also verify the file-size constraints inside the VM (single `sh -c`):

   ```text
   sh -c "wc -l /multi-time-counter/src/app/tabs.rs /multi-time-counter/src/persistence/statements.rs /multi-time-counter/src/persistence/timer_reader.rs /multi-time-counter/src/app/app_state_ordering_tests.rs /multi-time-counter/src/app/app_state.rs"
   ```

   Expected: `tabs.rs` 156, `timer_reader.rs` ~159, `statements.rs` ~41,
   `ordering tests` ~163 — all < 200; `app_state.rs` exactly 198 (unchanged).
4. Confirm the three new test names appear in the test summary output
   (`history_list_sorts_out_of_order_stops_by_stop_timestamp`,
   `history_list_breaks_equal_stop_timestamps_by_id_descending`,
   `history_list_order_survives_pause_resume_and_details_reloads`) and that
   the total test count rises by 3 over the pre-task count.
5. Re-run the gate after any fix until exit 0. Never run cargo on the host.

## 5. Self-verification against the spec matrix (record in the completion report)

Walk V1–V18 of the 4.1a spec and record PASS/FAIL with file/line or gate-log
evidence. GUI-only items (anything needing a rendered window: V12 long-list
scroll behavior, V18) are recorded honestly as PENDING for the operator
(OP-T3-1..OP-T3-5), never claimed from container output. Container success is
never represented as Windows GUI validation.

## 6. Review step (4.3)

Code-reviewer ∥ code-simplifier, both reading this plan + the 4.1a spec +
the diff (`git diff` only — nothing is committed yet). Fixed review checklist:

- Only the four allowed files changed in `src/`.
- `app_state.rs` untouched at 198 lines; no sorting/DB access in
  `stopped_timers()` or `tabs.rs` (V11, V15).
- SQL constant matches R6 verbatim; only `Stopped` selects it (V8, V9).
- Three new tests match R10 names/scenarios; five old tests unchanged (V14).
- Findings → 4.3-fix by the implementer → re-run the full container gate
  (step 4) after any fix.

## 7. Documentation step (4.4) — only directly affected descriptions

Exact edits, nothing else (spec R13):

1. `docs/egui-ui-conventions.md` §3:
   - "Tab content shape: a heading, optional creation controls …" →
     "Tab content shape: optional creation controls (Running: the initial-time
     input row above the \"New timer\" button), then a vertical
     `egui::ScrollArea` list. No inner tab headings: the selector row is the
     sole tab title (20261214 Task 3)." and drop the word "headings" from the
     following "Keep headings and creation controls outside the scroll region"
     sentence.
   - The initial-time bullet: "one `ui.horizontal_wrapped` row sits between
     the heading and \"New timer\"" → "one `ui.horizontal_wrapped` row sits
     above \"New timer\"".
   - Stable running-list order bullet: "it reappears in History (ascending id,
     unchanged order)" → "it reappears in History ordered newest stop first
     (`stopped_at DESC, id DESC` ties broken by id descending; reload-only
     rebuild — never per frame — 20261214 Task 3)".
   - "Real examples": "render_running_tab / render_history_tab (heading →
     creation controls → `ScrollArea`)" → "(creation controls → `ScrollArea`
     for Running; `ScrollArea` directly after the selector separator for
     History)".
2. `.agent/project-structure.md`:
   - `tabs.rs` entry: remove "heading →" from the Running description and
     replace "read-only History tab (stopped cards)" with "History tab
     (stopped cards, newest stop first via the dedicated stopped-state query;
     reload-only ordering)".
   - `app_state_ordering_tests.rs` entry: add "plus the three History
     newest-first ordering tests (stop timestamp primary, id-descending ties,
     reload stability)".
   - `statements.rs` entry: add "(incl. the dedicated
     `SELECT_STOPPED_TIMER_IDS_BY_STATE_SQL` ordering History by
     `stopped_at DESC, id DESC`)".
   - `timer_reader.rs` entry: append "selecting the stopped-state ID query for
     `TimerState::Stopped`".
3. `.agent/project-info/architecture.md`:
   - The `tabs.rs` dispatch sentence (currently "selector row plus Running
     (heading → the initial-time HH/MM/SS input row → \"New timer\" → single
     merged active list rendered newest first), read-only History (stopped
     cards) and Settings placeholder"): remove "heading →", and describe
     History as "stopped cards ordered newest stop first
     (`stopped_at DESC, id DESC`, selected by a dedicated stopped-state SQL
     statement in `statements.rs`)".
4. Do NOT touch README, CHANGELOG, brief.md, product.md, Task 4/5 items,
   roadmap files, or any other doc section.

## 8. Project-info closing update

Before the completion signal, append the Task 3 4.2–4.6 entry to
`.agent/project-info/context.md` ("Recent Changes"): code summary (three
heading deletions, dedicated stopped-state SQL `ORDER BY stopped_at DESC,
id DESC`, three new ordering tests), gate result (`ALL CHECKS PASSED`, exit 0,
final test count), docs refreshed, and that OP-T3-1..5 remain PENDING for the
operator. Note the existing uncommitted 4.1a entry in the same file stays.

## 9. Completion step (4.6)

1. Mark Task 3 `[DONE]` in
   `.agent/todos/20261214/20261214-todo-1.md` — change only the Task 3
   heading line (`### Task 3: Remove double titles + History newest first` →
   `### Task 3: Remove double titles + History newest first [DONE]`);
   every other byte of the file stays untouched
   (`overwrite-todo-file-prevention` rule).
2. Gitignore compliance (mandatory rule): read `.gitignore`, run `git status`,
   and ensure no ignored artifact (`logs/checks/`, `dist/`, target outputs)
   is staged. Stage ONLY intended files.
3. Commit 1 — feature + docs + artifacts (mirrors Task 2's `feat(app)` commit):

   ```text
   feat(app): remove duplicate tab headings and order History newest first (Task 3)
   ```

   Contents: the four `src/` files, `docs/egui-ui-conventions.md`,
   `.agent/project-structure.md`,
   `.agent/project-info/architecture.md`,
   `.agent/project-info/context.md`,
   `.kilo/plans/20261214-feedback-task3-titles-history-order-frontend-spec.md`
   (4.1a spec) and this plan file, plus any Task 3 verification/simplify
   reports produced by 4.3/4.5a at commit time.
4. Commit 2 — process marker (mirrors Task 2's `docs(process)` commit):

   ```text
   docs(process): mark Task 3 [DONE] and track titles-history-order spec/plan artifacts
   ```

   Contents: `.agent/todos/20261214/20261214-todo-1.md` (the `[DONE]` line)
   and any plan/spec artifact not already included in commit 1.
5. Prohibited: push (any remote), branch creation/switch/merge, version bump,
   `git commit --amend` of a failed commit (create a new commit instead),
   force-add of ignored files.

## 10. Rules encoded for the implementer

- Max 2 nesting levels; methods ≤ 50 lines; files ≤ 200 lines (verified in
  the gate step); self-documenting names; no comments beyond the existing
  doc-comment style; no commented-out code; members private by default
  (the new SQL constant is `pub(super)` exactly as the file's convention).
- Single-section boolean conditions rule: not triggered by this task (no new
  conditions beyond the exhaustive `match`).
- Max-args rule: no new multi-arg methods introduced.
- Preserve existing code: nothing outside the four allowed files is modified;
  no unrelated behavior removed.
- Military-mode communication in reports; exit code authoritative for all
  container commands; `vm_status` before every `vm_run_command` batch.

## 11. Out of scope (do NOT touch in Task 3)

Task 4 Remove/Restore temp table, Task 5 Pause all, Settings functionality,
History search/filter/deletion, orientation switching, window resizing, card
restyle changes, version bump (already done in batch step 3), README/changelog,
new dependencies, index/schema migration, and any `app_state.rs` change.

---

## Verification record (4.1b planning step)

This is a planning artifact: no code, test, gate or doc change was performed
while writing it. The 4.1a spec file and this plan are committed only at the
4.6 completion step (per the batch's artifact-tracking pattern).
