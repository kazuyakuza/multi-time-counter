# Task 4 Implementation Plan — History Remove/Restore with Session Temp Table

- **Workflow step:** 4.1b only (implementation plan for step 4.2, plus 4.3–4.6 guidance)
- **Date:** 2026-12-14
- **Authority:** `.agent/todos/20261214/20261214-todo-1.md`, Task 4 only
- **Front-end spec (AUTHORITATIVE for UI/data decisions):** `.kilo/plans/20261214-feedback-task4-history-remove-restore-frontend-spec.md` (R1–R22, V1–V29, OP-T4-1..9)
- **Global decision:** `.kilo/plans/20261214-operator-feedback-batch.md`, decision 4
- **Status:** normative implementation plan; plan-only step — no code written in 4.1b

---

## 1. Task restatement

Add to the History tab: a `Remove` button per stopped card that hides the card from the
rendered History list by moving it into a session-scoped in-memory temp vector (no DB
deletion, no schema change), and a conditional `Restore` section button (shown only while
the temp vector is non-empty) that opens a real `egui::Modal` confirm prompt
`Restore <X> removed timers?` with `Yes`/`No`. `Yes` drains the temp vector back into the
visible list, re-sorts it by stop timestamp/id descending, empties the temp vector, and
runs one reconciliation `reload_from_db()`. `No`, `Escape`, and backdrop click cancel and
keep the temp vector. Restart always starts with an empty temp vector.

The 4.1a spec is the single source of truth for every UI/data decision. Where this plan
and the spec appear to differ, the spec wins and the implementer must STOP and ask the
caller. The only resolution the plan adds is in §11 (drain test 1's DB-preservation
assertion) — it is explicitly flagged for 4.5b.

## 2. High-level approach

1. **Pre-extractions first (file-cap strategy, spec R2/R9):** before adding any new
   member, extract the unchanged `AppStateSources` DTO out of `app_state.rs` into
   `src/app/app_state_sources.rs`, and extract the eight existing window-sizing/geometry
   methods plus the `monitor_screen` free function out of `tempus_deck_app.rs` into
   `src/app/tempus_deck_app/window.rs` as a private child `impl TempusDeckApp`.
2. **AppState History core (spec R2–R4):** new private child module
   `src/app/app_state/history_removals.rs` holding `HistoryRemovals` (private temp
   `Vec<StoredTimer>`, `pub(super)` struct) and an `impl AppState` block with the three
   `pub(crate)` History operations; `reload_from_db` routes the loaded stopped rows
   through the `pub(super)` partition primitive.
3. **Deferred actions (spec R5–R6):** three new `TabAction` variants, one new
   timer-keyed `DebounceAction::RemoveHistoryTimer`, two independent global 300 ms gates
   (`history_restore_prompt_last_used`, `history_restore_last_used`).
4. **Renderers (spec R7–R8):** `timer_card.rs` gets a `horizontal_wrapped` bottom row
   (`Info`, then `Remove` only on `TimerState::Stopped`); `tabs.rs` gets a conditional
   `Restore` row above the History `ScrollArea`.
5. **Dialog (spec R10–R11):** new egui-free `history_restore_dialog_state.rs` (exact
   five-operation contract) plus thin renderer `history_restore_dialog.rs` using the real
   `egui::Modal::new(egui::Id::new("history_restore_confirm")).show(ctx, ...)`
   `ModalResponse::should_close()` dismissal (verified 0.31.1 API).
6. **Drain (spec R5):** `ActionDrain` parameter object gains
   `&mut HistoryRestoreDialogState`; three exhaustive new arms, no clock reads.
7. **Shell (spec R9):** `TempusDeckApp` owns the dialog state, renders the modal after
   info windows and before the drain, passes the same state to the drain.
8. **Tests (spec R18–R20):** 16 new egui-free tests across five files, all against real
   in-memory SQLite or the injected fake `Instant` clock.
9. **Gate, review, docs, completion:** container gate after implementation and after
   every fix; concurrent 4.3 review; 4.4 docs (three files, R22 scope only); 4.5a/4.5b
   verification; 4.6 `[DONE]` + two commits (code+docs, then process artifacts).

## 3. Environment, console commands, and gate

- Host (Windows) has NO Rust/Cargo. Every Rust/Cargo command runs in the Docker
  container on the Alpine VM via the `alpine-vm` MCP tools.
- **Before every `alpine-vm_vm_run_command` call, call `alpine-vm_vm_status` first.**
- Gate command (exit code is authoritative; cargo stderr may be missing from captured
  VM output; logs land under gitignored `logs/checks/`):

  ```text
  docker compose -f /multi-time-counter/docker-compose.yml run --rm rust sh scripts/dev-checks.sh
  ```

  Pass with `alpine-vm_vm_run_command`, `timeoutMs` = 600000.
  Required result: exit code 0 and `ALL CHECKS PASSED` (fmt-check, locked check, tests,
  clippy).
- If fmt-check fails, run the formatter then re-run the gate:

  ```text
  docker compose -f /multi-time-counter/docker-compose.yml run --rm rust sh -c "cargo fmt"
  ```

- After implementation, verify the file-cap budget with:

  ```text
  docker compose -f /multi-time-counter/docker-compose.yml run --rm rust sh -c "wc -l src/app/*.rs src/app/app_state/*.rs src/app/tempus_deck_app/*.rs"
  ```

- Expected test total: 234 (current, post-Task 3) + 16 new = **≥250 tests**.
- **Never** run `cargo` on the host; never install anything globally; no new dependency
  (Cargo.toml/Cargo.lock untouched — spec R1).

## 4. Git handling (whole task cycle)

- Current branch: `feat/operator-feedback-batch` (verified). **NO branch operations, NO
  version bump, NO push.** Cargo.toml is already 0.2.0 from step 3 of the batch.
- Gitignore compliance before every commit: read `.gitignore`, run `git status`, never
  stage `logs/`, `dist/`, `target/`, or any dependency dir; never force-add.
- Commit model (single code+docs commit, then process commit — Task 2/3 pattern):
  - **4.2 and 4.3:** make NO commits; leave the working tree dirty. Pre-existing dirty
    state (modified `.agent/project-info/context.md` from 4.1a, untracked 4.1a spec)
    stays untouched until 4.6.
  - **End of 4.4** (after docs land and the gate is green), ONE commit:
    ```text
    git add src/ docs/egui-ui-conventions.md .agent/project-structure.md .agent/project-info/architecture.md
    git commit -m "feat(app): add History Remove/Restore with session temp table (Task 4)"
    ```
  - **4.6** (see §14), a second commit:
    ```text
    git add .agent/todos/20261214/20261214-todo-1.md .kilo/plans/20261214-feedback-task4-history-remove-restore-frontend-spec.md .kilo/plans/20261214-feedback-task4-history-remove-restore.md <4.5a report path> .agent/project-info/context.md
    git commit -m "docs(process): mark Task 4 [DONE] and track history-remove-restore spec/plan/report artifacts"
    ```

## 5. Project rules encoded (apply to every file you touch)

- File cap: every `src/` file ≤200 lines; method/test bodies ≤50 lines; nesting ≤2
  levels; ≤2 parameters (established param-object exceptions only); single-section
  boolean conditions (extract named helpers/predicates when a condition needs two
  sections); members private by default; no commented-out code; no comments where a
  self-documenting name suffices (short module headers stay).
- Borrow/visibility: never widen an `AppState` or `TempusDeckApp` field. Child modules
  (`app_state::history_removals`, `tempus_deck_app::window`) access ancestor-private
  fields — that is the sanctioned mechanism.

## 6. File-cap budget (verify with the `wc -l` command in §3)

| File | Before | After (max) |
|---|---|---|
| `src/app/app_state.rs` | 198 | 199 |
| `src/app/app_state_sources.rs` (new) | — | 20 |
| `src/app/app_state/history_removals.rs` (new) | — | 200 |
| `src/app/tabs.rs` | 156 | 190 |
| `src/app/timer_card.rs` | 165 | 195 |
| `src/app/debounce.rs` | 86 | 115 |
| `src/app/action_drain.rs` | 127 | 180 |
| `src/app/history_restore_dialog_state.rs` (new) | — | 80 |
| `src/app/history_restore_dialog.rs` (new) | — | 110 |
| `src/app/tempus_deck_app.rs` | 200 | 155 |
| `src/app/tempus_deck_app/window.rs` (new) | — | 110 |
| `src/app/style.rs` | 117 | 125 |
| `src/app/mod.rs` | 38 | 50 |
| `src/app/app_state_ordering_tests.rs` | 156 | 195 |
| `src/app/debounce_tests.rs` | 99 | 145 |
| `src/app/app_state_history_tests.rs` (new) | — | 200 |
| `src/app/action_drain_history_tests.rs` (new) | — | 200 |
| `src/app/history_restore_dialog_state_tests.rs` (new) | — | 110 |

If any target is exceeded, STOP and ask the caller — do not compress unrelated logic,
expand visibility, or split unspecified files.

---

## 7. Implementation steps (execute in order; container gate at the end)

### Step 7.1 — Extract `AppStateSources` (spec R2, mandatory first)

1. Create `src/app/app_state_sources.rs` with a short module header and MOVE the
   existing DTO verbatim from `app_state.rs` lines 36–42 (including its doc comment
   "DTO exception to the max-args rule..."). Required imports:
   ```rust
   use std::path::PathBuf;

   use super::window_geometry::WindowGeometryStore;
   use crate::persistence::TimerRepository;
   ```
   The struct, field names, field order, and field visibility (`pub`) stay EXACTLY as
   they are. No logic, no tests.
2. In `src/app/app_state.rs`:
   - Delete the moved struct block (lines 36–42).
   - Add `use super::app_state_sources::AppStateSources;` beside the existing imports.
     This private `use` keeps every existing `use super::*;` test child compiling
     (glob imports from a child module pick up the parent's private `use` bindings —
     same mechanism the test helpers already rely on for `PathBuf`).
   - Rewrite the module header (lines 1–11) to ~9 lines describing the canonical
     repositories/lists PLUS visible History plus session removals; keep it concise
     enough for the 200-line cap. Do not lose the meaning of the existing header.
3. In `src/app/mod.rs`: change `mod app_state;` neighborhood by adding
   `mod app_state_sources;` (alphabetical order in the `mod` list) and split the
   re-export into:
   ```rust
   pub use app_state::AppState;
   pub use app_state_sources::AppStateSources;
   ```
   `main.rs` imports `AppStateSources` via `tempusdeck::app::...` — the public path is
   unchanged, so `main.rs` needs NO edit.

### Step 7.2 — Extract the shell window helpers (spec R9, mandatory)

1. Create `src/app/tempus_deck_app/window.rs`. In `src/app/tempus_deck_app.rs` add
   `mod window;` (private child module — resolves to `src/app/tempus_deck_app/window.rs`).
2. MOVE these eight methods and the one free function VERBATIM into `window.rs` as
   `impl TempusDeckApp` (plus the free fn) — no behavior change:
   - `apply_initial_window_size_once` — visibility becomes `pub(super)`
   - `apply_restored_size_once` — stays private
   - `fit_window_to_content` — stays private
   - `current_constraints` — stays private
   - `send_constrained_size` — stays private
   - `timer_counts` — stays private
   - `capture_geometry_snapshot` — visibility becomes `pub(super)`
   - free fn `monitor_screen` — stays private
   Only the two parent-called methods get `pub(super)`. `latest_geometry` and `on_exit`
   STAY in the parent.
3. `window.rs` imports:
   ```rust
   use eframe::egui;

   use super::TempusDeckApp;
   use crate::app::window_geometry::WindowGeometry;
   use crate::app::window_sizing::{
       constrain_size, content_size, minimum_size, SizeConstraints, TimerCounts,
   };
   ```
   (`crate::app::window_sizing`/`window_geometry` resolve because the child module is a
   descendant of `app`.) Add a short module header describing the extraction.
4. In the parent `tempus_deck_app.rs`: delete the moved methods/fn and their now-unused
   imports (`constrain_size`, `content_size`, `minimum_size`, `SizeConstraints`,
   `TimerCounts`); KEEP `WindowGeometry` (the `latest_geometry` field type). Run the gate
   (§3) — this is a behavior-neutral move and must pass with zero test changes.

### Step 7.3 — AppState History core (spec R2–R4)

1. In `src/app/app_state.rs` add (near the top, after the imports):
   ```rust
   mod history_removals;
   ```
   Private child module; resolves to `src/app/app_state/history_removals.rs`.
2. Create `src/app/app_state/history_removals.rs`:
   - `use std::collections::HashSet;`, `use crate::persistence::{StorageError, StoredTimer};`,
     `use super::AppState;`, `use crate::domain::UnixSeconds;`
   - Temp-table type (struct visible to the parent only; the vector stays private):
     ```rust
     #[derive(Default)]
     pub(super) struct HistoryRemovals {
         removed: Vec<StoredTimer>,
     }
     ```
   - Reload partition primitive (the ONLY `pub(super)` method — spec R2):
     ```rust
     impl HistoryRemovals {
         pub(super) fn partition_stopped_rows(
             &mut self,
             loaded: Vec<StoredTimer>,
         ) -> Vec<StoredTimer> {
             if self.removed.is_empty() {
                 return loaded;
             }
             let removed_ids: HashSet<i64> = self.removed.iter().map(StoredTimer::id).collect();
             let mut visible = Vec::new();
             let mut replacement = Vec::new();
             for stored_timer in loaded {
                 if removed_ids.contains(&stored_timer.id()) {
                     replacement.push(stored_timer);
                 } else {
                     visible.push(stored_timer);
                 }
             }
             self.removed = replacement;
             visible
         }
     }
     ```
   - `impl AppState` block with EXACTLY these three `pub(crate)` methods (spec §3.2):
     - `removed_history_timer_count(&self) -> usize` — returns
       `self.history_removals.removed.len()` (O(1), no clone/DB read).
     - `remove_history_timer(&mut self, timer_id: i64) -> bool` — semantics per R3:
       1. find the first visible stopped row with that id; absent ⇒ return `false`;
       2. defensively return `false` without touching anything when the id is already
          in temp (single-section checks — extract named free helpers
          `visible_position(&AppState, i64) -> Option<usize>` and
          `already_removed(&AppState, i64) -> bool`, both private free fns in this
          module, so no compound condition appears inline);
       3. otherwise `self.stopped_timers.remove(position)` BY VALUE (no clone) and push
          into `self.history_removals.removed`; return `true`. No reload, no DB access,
          remaining visible rows keep their relative order.
     - `restore_removed_history_timers(&mut self) -> Result<(), StorageError>` —
       semantics per R4:
       1. temp empty ⇒ return `Ok(())` immediately (no sort, no reload);
       2. `std::mem::take` the whole temp vector (temp is now empty BEFORE any DB read);
       3. append each drained row to `self.stopped_timers` only when no visible row has
          that id (deduplicate; private helper
          `append_not_already_visible(&mut self, Vec<StoredTimer>)`);
       4. sort the visible vector ONCE by stop timestamp descending, id descending:
          private helper `sort_visible_history_newest_first` using
          `sort_unstable_by` with a private key fn
          `history_position_key(&StoredTimer) -> (Option<UnixSeconds>, i64)` returning
          `(timer().stopped_at(), id())`, compared reversed (`right.cmp(&left)`) —
          matches the existing `stopped_at DESC, id DESC` SQL order;
       5. call `self.reload_from_db()` exactly once and return its result.
   - Private helper method `is_id_visible(&self, timer_id: i64) -> bool` may be added
     only if needed for the dedup loop's single-section condition.
3. In `src/app/app_state.rs`:
   - Add the field `history_removals: HistoryRemovals,` (last field, private).
   - In `AppState::new` initialize `history_removals: HistoryRemovals::default(),`
     BEFORE `state.reload_from_db()?` (spec R1: empty temp exists at boot reload).
   - In `reload_from_db`, replace the stopped line with:
     ```rust
     let loaded_stopped = self.repository.list_by_state(TimerState::Stopped)?;
     self.stopped_timers = self.history_removals.partition_stopped_rows(loaded_stopped);
     ```
     Running/paused/merged-active ordering, query count, and error propagation stay
     untouched. The empty-temp path returns the loaded vector directly (fast path).
   - Do NOT change `stored_timer_by_id` — it already searches active ∪ visible stopped
     only, so removed ids are unopenable through a stale `OpenInfo` (spec §3.2).
   - Do NOT expose the temp slice from any accessor.
   - Add the test module declaration at the bottom, matching the existing pattern:
     ```rust
     #[cfg(test)]
     #[path = "app_state_history_tests.rs"]
     mod history_tests;
     ```

### Step 7.4 — Debounce gates (spec R6)

In `src/app/debounce.rs`:
1. Add `RemoveHistoryTimer` to `DebounceAction` (timer-keyed variant; domain
   `TimerAction` untouched).
2. Add two fields beside `creation_last_used`, initialized to `None` in BOTH
   constructors (`new` and the `#[cfg(test)] with_now_fn`):
   ```rust
   history_restore_prompt_last_used: Option<Instant>,
   history_restore_last_used: Option<Instant>,
   ```
3. Add four methods reusing the private `gate_open` and the 300 ms `DEBOUNCE_WINDOW`
   (same shape as `allow_creation`/`mark_creation_used`):
   ```rust
   pub fn allow_history_restore_prompt(&self) -> bool
   pub fn mark_history_restore_prompt_used(&mut self)
   pub fn allow_history_restore(&self) -> bool
   pub fn mark_history_restore_used(&mut self)
   ```
   No sentinel timer id; never reuse one gate for prompt and confirmation.
4. Update the module header to mention the two independent global Restore gates.

### Step 7.5 — Deferred TabActions + renderers (spec R5, R7, R8)

1. `src/app/tabs.rs` — add EXACTLY three variants to `TabAction` (no payload beyond the
   id; no `StoredTimer`, count, draft, or repository object):
   ```rust
   /// Hide one visible stopped History card in the session temp table.
   RemoveHistoryTimer {
       timer_id: i64,
   },
   /// Open the Restore confirmation prompt (a zero count never opens it).
   OpenHistoryRestoreDialog,
   /// Confirmed bulk restore of every removed timer (queued only by the modal Yes).
   RestoreRemovedHistoryTimers,
   ```
2. `src/app/tabs.rs` — in `render_history_tab`, BEFORE the existing
   `egui::ScrollArea::vertical().show(...)` call, insert
   `self.show_restore_controls(ui);` and add the new private method:
   ```rust
   fn show_restore_controls(&mut self, ui: &mut egui::Ui) {
       if self.app_state.removed_history_timer_count() == 0 {
           return;
       }
       let enabled = self.debounce.allow_history_restore_prompt();
       let response = ui.add_enabled(enabled, egui::Button::new("Restore"));
       if response.clicked() {
           self.debounce.mark_history_restore_prompt_used();
           self.actions.push(TabAction::OpenHistoryRestoreDialog);
       }
       ui.add_space(style::HISTORY_ACTION_SPACING);
   }
   ```
   Keep the exact existing `No stopped timers.` empty text (also when all stopped rows
   are hidden) and the existing scroll region. Zero count renders NO row, spacer, or
   label. No second heading, no removed-count label. `TabView` fields unchanged.
3. `src/app/timer_card.rs` — replace the direct `render_info_button` call in `show`
   with a bottom action row (spec R7):
   ```rust
   fn render_bottom_actions(&mut self, ui: &mut egui::Ui) {
       ui.horizontal_wrapped(|row| {
           self.render_info_button(row);
           if let TimerState::Stopped = self.stored_timer.timer().state() {
               self.render_remove_button(row);
           }
       });
   }
   ```
   Add `render_remove_button` — the mandatory debounce pattern, same shape as
   `render_info_button`:
   ```rust
   fn render_remove_button(&mut self, ui: &mut egui::Ui) {
       let timer_id = self.stored_timer.id();
       let enabled = self.debounce.allow(timer_id, DebounceAction::RemoveHistoryTimer);
       let response = ui.add_enabled(enabled, egui::Button::new("Remove"));
       if response.clicked() {
           self.debounce.mark_used(timer_id, DebounceAction::RemoveHistoryTimer);
           self.actions.push(TabAction::RemoveHistoryTimer { timer_id });
       }
   }
   ```
   Rules: `Remove` renders ONLY on `TimerState::Stopped`; Running/Paused keep Info
   alone and never render Remove; both are ordinary full-word `egui::Button`s with the
   existing Button text style and default colors; no icon-only Remove, tooltip, or
   per-card style override; visible text is the accessibility label; keep
   `CARD_HEIGHT_ESTIMATE` at 208 (one wrapping row). Update the module header.
4. `src/app/style.rs` — add exactly ONE new constant (spec R16) with a doc line
   pinning it to R16 of the Task 4 spec:
   ```rust
   /// Vertical gap after the History Restore action row and between the modal
   /// prompt and its Yes/No row (R16, Task 4 operator-feedback spec).
   pub const HISTORY_ACTION_SPACING: f32 = 8.0;
   ```
   No other style token, font, color, or sizing value changes.

### Step 7.6 — Dialog state + modal renderer (spec §3.3, R10–R11)

1. Create `src/app/history_restore_dialog_state.rs` — egui-free; stores NO timer, count
   snapshot, repository, or egui type:
   ```rust
   #[derive(Default)]
   pub struct HistoryRestoreDialogState {
       open: bool,
       pending_no_focus: bool,
   }
   ```
   Implement EXACTLY this behavioral contract (spec §3.3):
   - `pub fn open(&mut self, removed_count: usize) -> bool` — zero count:
     `self.dismiss()` (defensively closes any stale open state) and return `false`;
     already open with a nonzero count: return `false` WITHOUT resetting the focus
     state; closed with a nonzero count: set `open = true`, `pending_no_focus = true`,
     return `true`.
   - `pub fn is_open(&self) -> bool`
   - `pub fn take_no_focus_request(&mut self) -> bool` — return the pending flag once,
     then clear it (true only on the first frame after each closed-to-open transition).
   - `pub fn confirm(&mut self) -> bool` — if open: close, clear pending focus, return
     `true` (permission to queue Restore); already closed: return `false`, queue nothing.
   - `pub fn dismiss(&mut self)` — close and clear pending focus without requesting
     Restore.
   Declare its test module at the bottom:
   ```rust
   #[cfg(test)]
   #[path = "history_restore_dialog_state_tests.rs"]
   mod tests;
   ```
2. Create `src/app/history_restore_dialog.rs` — thin renderer, NO tests:
   ```rust
   /// Param-object exception to the max-args rule: everything one modal frame
   /// needs; the count is read live every frame and never captured.
   pub struct HistoryRestoreDialogView<'a> {
       pub state: &'a mut HistoryRestoreDialogState,
       pub removed_count: usize,
       pub debounce: &'a mut DebounceClock,
       pub actions: &'a mut Vec<TabAction>,
   }
   ```
   Structure `show` into small methods so every body stays ≤50 lines and nesting ≤2:
   ```rust
   pub fn show(&mut self, ctx: &egui::Context) {
       if self.removed_count == 0 {
           self.state.dismiss();
           return;
       }
       let modal_response = egui::Modal::new(egui::Id::new("history_restore_confirm"))
           .show(ctx, |modal_ui| self.render_confirm_content(modal_ui));
       if modal_response.should_close() {
           self.state.dismiss();
       }
   }
   ```
   - `render_confirm_content(&mut self, modal_ui: &mut egui::Ui)`: one Body label with
     EXACT text `format!("Restore {} removed timers?", self.removed_count)` (this exact
     plural wording even when the count is 1), then
     `modal_ui.add_space(style::HISTORY_ACTION_SPACING);`, then
     `modal_ui.horizontal_wrapped(|row| { self.render_yes_button(row); self.render_no_button(row); })`.
   - `render_yes_button(&mut self, row: &mut egui::Ui)`: gate
     `self.debounce.allow_history_restore()` → `row.add_enabled(...)` with
     `egui::Button::new("Yes")` → on click `mark_history_restore_used()` then
     `if self.state.confirm() { self.actions.push(TabAction::RestoreRemovedHistoryTimers); }`
     (queue ONLY when `confirm` returns true).
   - `render_no_button(&mut self, row: &mut egui::Ui)`: `let response = row.button("No");`
     then `if self.state.take_no_focus_request() { response.request_focus(); }` then
     `if response.clicked() { self.state.dismiss(); }` — No queues nothing. The one-shot
     focus request lives here so no per-frame focus request exists.
   - Precedence (R11): Yes (inside the closure) first; then No; then
     `modal_response.should_close()` as the final dismissal — No and `should_close()`
     never queue Restore and never alter temp. Do NOT consume Escape separately or
     implement outside-hit testing; `should_close()` owns backdrop click and
     Escape-when-topmost.
   - PROHIBITED (R10): `egui::Window`, `.open(...)`, a titlebar close control, a custom
     `Area`, custom backdrop color, `show_viewport_*`, a second `ViewportBuilder`, any
     title/explanatory label/timer list/checkbox/editor/close icon/error row/loading
     state, a captured count in `TabAction` or dialog state.

### Step 7.7 — ActionDrain (spec R5)

In `src/app/action_drain.rs`:
1. Add the parameter-object field (import
   `use super::history_restore_dialog_state::HistoryRestoreDialogState;`):
   ```rust
   pub history_restore_dialog: &'a mut HistoryRestoreDialogState,
   ```
2. Add three exhaustive match arms in `drain` (queue order preserved; existing arms
   unchanged):
   ```rust
   TabAction::RemoveHistoryTimer { timer_id } => self.drain_remove_history_timer(timer_id),
   TabAction::OpenHistoryRestoreDialog => self.drain_open_history_restore_dialog(),
   TabAction::RestoreRemovedHistoryTimers => self.drain_restore_removed_history_timers(),
   ```
3. New private methods — NONE of them reads a clock:
   ```rust
   /// Remove: in-memory only; on `true` run the existing info-window
   /// synchronization so the now-invisible id's session closes (unsaved drafts
   /// discarded, no implicit save). On `false`: nothing else. No reload.
   fn drain_remove_history_timer(&mut self, timer_id: i64) {
       if self.app_state.remove_history_timer(timer_id) {
           self.synchronize_info_windows();
       }
   }

   /// Open dialog with the CURRENT removed count; a zero count stays closed.
   /// No timer sync, no reload, no clock read.
   fn drain_open_history_restore_dialog(&mut self) {
       let removed_count = self.app_state.removed_history_timer_count();
       self.history_restore_dialog.open(removed_count);
   }

   /// Confirmed Restore: dismiss the dialog defensively, restore (its
   /// `StorageError` is ignored under the no-new-error-surface policy — the
   /// in-memory restore already happened), then synchronize info windows
   /// exactly once. No second reload.
   fn drain_restore_removed_history_timers(&mut self) {
       self.history_restore_dialog.dismiss();
       let _ = self.app_state.restore_removed_history_timers();
       self.synchronize_info_windows();
   }
   ```
4. Existing Create/Apply/OpenInfo/Save paths and their clock/reload behavior stay
   untouched. Update the module header.

### Step 7.8 — Shell integration (spec R9)

In `src/app/tempus_deck_app.rs`:
1. Import `use super::history_restore_dialog::HistoryRestoreDialogView;` and
   `use super::history_restore_dialog_state::HistoryRestoreDialogState;`.
2. Add the field (UI-session state, NOT in `AppState`, NOT in egui memory):
   ```rust
   history_restore_dialog: HistoryRestoreDialogState,
   ```
   Initialize `HistoryRestoreDialogState::default()` in `with_state` (closed at boot).
3. Add the renderer call method (same 3-parameter shape as the existing
   `show_info_windows` — established param precedent for shell-internal render calls):
   ```rust
   fn show_history_restore_dialog(&mut self, ctx: &egui::Context, actions: &mut Vec<TabAction>) {
       if !self.history_restore_dialog.is_open() {
           return;
       }
       let mut view = HistoryRestoreDialogView {
           state: &mut self.history_restore_dialog,
           removed_count: self.app_state.removed_history_timer_count(),
           debounce: &mut self.debounce,
           actions,
       };
       view.show(ctx);
   }
   ```
4. In `eframe::App::update`, insert between `show_info_windows` and `drain_actions`:
   ```rust
   self.show_history_restore_dialog(ctx, &mut actions);
   ```
   The resulting order becomes exactly (spec R9): sizing → geometry capture → display
   now → central tabs → info windows → History restore modal → one ActionDrain →
   running-only repaint. No second native viewport; the single post-drain
   `request_repaint_after(TICK_INTERVAL_MS)` running-only site is untouched.
5. Extend `drain_actions`'s existing `ActionDrain` construction with
   `history_restore_dialog: &mut self.history_restore_dialog,`.
6. Update the module header (modal in the update order; window helpers in the child).

### Step 7.9 — mod.rs wiring

In `src/app/mod.rs`: add `mod history_restore_dialog;` and
`mod history_restore_dialog_state;` in alphabetical order in the private `mod` list.
Do NOT publicly re-export History/dialog internals. Update the module-map header line.

### Step 7.10 — Tests (spec R18–R20; all egui-free, real in-memory SQLite / fake clock)

Run the gate (§3) after ALL steps 7.1–7.10 (one combined gate run). Then write tests:

1. **New file `src/app/app_state_history_tests.rs`** (module `app_state::history_tests`;
   reuse the shared fixtures exactly like `app_state_ordering_tests.rs` does:
   `use super::test_helpers::{in_memory_repository, sources, zero_segments};` plus
   `use super::*;`). Four tests, EXACT names:
   - `remove_hides_timer_without_deleting_db_row` — create/stop two timers; Remove one;
     assert its visible id is absent, `removed_history_timer_count()` is 1, the other
     visible id/order unchanged, and
     `state.repository.list_by_state(TimerState::Stopped)` still contains both rows
     (accessible: the test module is a descendant of `app_state`). Repeat the same
     Remove: assert `false`, no duplicate, no order change.
   - `reload_keeps_removed_timer_hidden_and_temp_counted` — two stopped rows + one
     active row; Remove one stopped row; `reload_from_db()`; assert hidden + count 1 +
     remaining History order unchanged. Then pause/resume the active row and
     `update_details` the visible stopped row, repeating the assertions after EACH
     operation. Keep every test body ≤50 lines by using small local transition helpers
     (local `stop_timer`, `pause_timer`, `resume_timer`, `update_name_comment` fns in
     this test file).
   - `restore_reloads_all_rows_and_empty_restore_is_noop` — after a Remove, call
     `restore_removed_history_timers()`; assert every original id visible exactly once,
     temp count 0. Call it again: assert `Ok(())`, unchanged ids/count, no duplicates.
   - `restart_starts_with_empty_temp_and_reloads_removed_rows` — Remove one row and
     assert hidden; then destructure the state (no `Drop` impl):
     ```rust
     let AppState { repository, .. } = state;
     let mut restarted = AppState::new(sources(repository)).unwrap();
     ```
     assert temp count 0 and every persisted stopped id visible (same in-memory
     connection, no temp file).
   Access note: `HistoryRemovals`'s private vector is NOT reachable from this sibling
   module — use the `pub(crate)` `removed_history_timer_count()` accessor.
2. **Extend `src/app/app_state_ordering_tests.rs`** with EXACTLY one test:
   - `history_restore_reinstates_stop_timestamp_order` — reuse `three_timer_state` and
     the local `stop` helper: stop C at `1_700_000_100`, A at `1_700_000_300`, then B at
     `1_700_000_300`; assert initial History `[B, A, C]` (A/B tie broken by B's greater
     id). `remove_history_timer(A)` then `(C)` leaves visible `[B]`; call
     `restore_removed_history_timers()`; assert EXACT `[B, A, C]`, no duplicates, temp
     count 0. Do NOT weaken the existing three History tests.
3. **New file `src/app/action_drain_history_tests.rs`** (declared from
   `action_drain.rs` via the `#[path]` pattern:
   ```rust
   #[cfg(test)]
   #[path = "action_drain_history_tests.rs"]
   mod history_tests;
   ```
   ). This module is NOT a descendant of `app_state`, so the shared test helpers are
   unreachable — build LOCAL fixtures in this file (real in-memory SQLite, no egui):
   a local `local_sources(repository: TimerRepository) -> AppStateSources` building a
   `WindowGeometryStore::new(SettingsRepository::new(Connection::open_in_memory().unwrap()).unwrap())`,
   `"Europe/Lisbon".to_string()`, `PathBuf::from("unused.sqlite3")`, and a local state
   constructor; use the REAL `InfoWindows`, `InitialTimeDraft`, and
   `HistoryRestoreDialogState` and build the full four-field `ActionDrain`. Four tests,
   EXACT names:
   - `remove_action_closes_removed_info_window_only` — create two timers, stop both,
     open BOTH info sessions (via `info_windows.open(...)` with
     `stored_timer_by_id`), drain `RemoveHistoryTimer` for one id; assert only that
     session closed, the card is hidden, temp count 1, the other session stays open.
     Then drain a stale `OpenInfo` for the removed id and assert its session remains
     closed while the other remains open.
     **Resolution encoded for 4.5b (plan decision, spec deviation note):** the literal
     "assert the DB stopped rows remain" is impossible in this module without widening
     private `AppState` fields (the shared repository-assertion helpers live inside the
     `app_state` test subtree). The DB-preservation assertion for Remove is therefore
     owned by `app_state_history_tests::remove_hides_timer_without_deleting_db_row`
     (same Remove operation, repository access available), and this drain test adds a
     privacy-compliant indirect DB proof at its end: call
     `restore_removed_history_timers()` and assert the removed id is visible again
     exactly once — the reconciliation reload replaces the visible vector with DB
     contents, so visibility proves the row still existed. Record this in the 4.5a/4.5b
     reports.
   - `dialog_confirm_restores_and_closes` — Remove via drain; drain
     `OpenHistoryRestoreDialog` and assert `is_open()`; call dialog `confirm()` (⇒
     `true`) and drain the resulting `RestoreRemovedHistoryTimers`; assert closed
     dialog, every removed id visible, temp count 0.
   - `dialog_cancel_keeps_temp_and_reopen_count` — Remove, open via drain, call
     `dismiss()` WITHOUT queueing Restore; assert closed dialog + still hidden ids +
     temp count 1; drain `OpenHistoryRestoreDialog` again and assert it opens again
     (the count is re-read live each time).
   - `open_dialog_with_empty_temp_is_noop` — drain `OpenHistoryRestoreDialog` with zero
     removals and assert the dialog stays closed; drain `RestoreRemovedHistoryTimers`
     and assert no visible/state change (temp still 0, ids unchanged).
4. **New file `src/app/history_restore_dialog_state_tests.rs`** (module declared in
   step 7.6). Four tests, EXACT names, pure state assertions:
   - `empty_temp_cannot_open_dialog` — `open(0)` returns `false` and `is_open()` stays
     `false`.
   - `confirm_closes_and_returns_restore_permission_once` — `open(2)` true; first
     `confirm()` returns `true` and closes; a stale second `confirm()` returns `false`
     with no reopen.
   - `dismiss_closes_without_restore_and_clears_focus` — open, `dismiss()`, assert
     closed and `take_no_focus_request()` returns `false` (pending focus cleared);
     temp behavior is covered by the drain integration test above.
   - `no_focus_is_requested_once_per_open` — after `open(nonzero)`:
     `take_no_focus_request()` true then false; `open` again while already open does
     NOT rearm it; `dismiss()` then a fresh `open` rearms it exactly once.
5. **Extend `src/app/debounce_tests.rs`** using the existing `fake_clock`/`advance`
   helpers; EXACT names:
   - `remove_history_gate_has_the_same_300ms_window` — after
     `mark_used(id, DebounceAction::RemoveHistoryTimer)`: `allow` false at 299 ms,
     true at 300 ms.
   - `restore_prompt_and_confirm_gates_have_the_same_300ms_window` — independently
     exercise `allow_history_restore_prompt`/`mark_history_restore_prompt_used` AND
     `allow_history_restore`/`mark_history_restore_used` at 299/300 ms.
   - `restore_prompt_confirm_creation_and_timer_keys_are_independent` — marking any one
     of prompt, confirm, creation, or Remove leaves every unrelated key open; in
     particular prompt-open never disables Yes and Yes never disables prompt-open.
   All existing transition/OpenInfo/SaveDetails/creation tests remain and pass.

### Step 7.11 — Gate

Run the full gate (§3) with `vm_status` first. Required: exit 0, `ALL CHECKS PASSED`,
≥250 tests. Fix fmt/clippy/test failures ONLY inside Task 4 scope; if a failure needs a
judgment call or reveals an ambiguity in this plan, STOP and ask the caller. Rerun the
gate after every fix.

---

## 8. Prohibitions (hard scope boundaries — spec R1, R22)

- NO DB deletion/UPDATE/INSERT for Remove/Restore; NO `TimerRepository::save`,
  `apply_transition`, `update_details`, `SettingsRepository`, schema, SQL statement
  (`statements.rs`), `SCHEMA_VERSION`, or checkpoint change.
- NO SQLite temp table, settings row, file persistence of removed ids, or shutdown
  cleanup; NO `Cargo.toml`/`Cargo.lock` change; NO new dependency.
- NO changes to `main.rs`, `window_sizing.rs`, `window_geometry.rs`, `clock.rs`,
  `info_window*.rs`, `initial_time*.rs`, any frozen style/sizing value,
  `CARD_HEIGHT_ESTIMATE` (stays 208), `on_exit`, boot wiring, `TabView`/`TimerCard`
  fields, or existing test expectations.
- NO brief.md/product.md edit (that wording belongs to the batch documentation Task 6).
- NO `Pause all`, History search/filter, permanent deletion, Settings, checkpoint
  dialogs, orientation switching, Q1 fixes, new `request_repaint` sites, or per-frame
  sorts/DB reads/`StoredTimer` clones.
- No commented-out code anywhere; unrelated code preserved.

## 9. Code review (step 4.3)

- Assign `code-reviewer` and `code-simplifier` CONCURRENTLY (separate `task` calls).
- Give both: this plan path, the 4.1a spec path, the TODO Task 4 text, and the changed
  file list from §6.
- Reviewer checks: adherence to R1–R22 and this plan (names, visibility, order,
  prohibitions), file/method caps, single-section booleans, no commented code.
- Simplifier: only local simplifications; anything structural ⇒ new TODO file per the
  overwrite-todo rule — NOT created here; report to the caller instead.
- Both save any required fix plan to
  `.kilo/plans/20261214-feedback-task4-review-fixes.md` and return its path (or a clear
  "not required").
- The implementer applies fixes in a follow-up sub-task; re-run the gate (§3) after
  every fix batch. Max 3 review cycles, then escalate to the user.

## 10. Documentation updates (step 4.4, spec R22 — ONLY these three files)

1. `docs/egui-ui-conventions.md`:
   - §2 Contents: add the new section listed below if one is added.
   - §3 Tab structure: the conditional full-word `Restore` row sits ABOVE the History
     `ScrollArea` (outside scrolling, reachable with long lists and when every visible
     card is removed); zero temp renders no row/spacer; exact `No stopped timers.`
     empty text kept.
   - §4 TimerCard composition: Stopped cards render `Info` then `Remove` in one
     `horizontal_wrapped` tertiary bottom row; Running/Paused keep Info alone; Remove is
     full-word, default styling, its own timer-keyed gate; `CARD_HEIGHT_ESTIMATE`
     unchanged at 208.
   - §5 Debounce: the new `RemoveHistoryTimer` timer-keyed variant plus the two
     independent global 300 ms gates `allow_history_restore_prompt` /
     `allow_history_restore` (never a sentinel id; prompt and confirmation never disable
     each other); No/Escape/outside/tab-switch are not debounced.
   - §7 Immediate-mode data flow: the fixed update order gains the History restore
     modal after info windows and before the drain; the three new `TabAction` variants
     and their no-clock drain semantics (Remove closes only the removed timer's info
     session; Restore dismisses the dialog, ignores the reload `StorageError`, syncs
     info windows once).
   - §8 Test placement: the new `#[path]` test files (`app_state_history_tests.rs`,
     `action_drain_history_tests.rs`, `history_restore_dialog_state_tests.rs`) and the
     extended `app_state_ordering_tests.rs`/`debounce_tests.rs`.
   - §11 Style policy: add `HISTORY_ACTION_SPACING` 8.0 (Task 4, pinned by R16).
   - New final section "## 13. History Remove/Restore (`egui::Modal`)": the real
     `egui::Modal` usage (stable id `history_restore_confirm`, default centered
     foreground area, input-blocking backdrop, no `Window`/viewport substitutes), the
     `should_close()` dismissal precedence (Yes → No → backdrop/Escape), the one-shot
     `request_focus()` on No per opening, the in-memory reload partition/restore
     ordering rule (remove hides only; reload partitions; restore drains → dedups →
     sorts → one reconciliation reload), the Remove-closes-info policy, and the
     restart-empties-temp semantics.
2. `.agent/project-structure.md`: add entries for the new files
   (`src/app/app_state_sources.rs`, `src/app/app_state/` + `history_removals.rs`,
   `src/app/history_restore_dialog_state.rs` + its tests,
   `src/app/history_restore_dialog.rs`, `src/app/tempus_deck_app/` + `window.rs`,
   `src/app/app_state_history_tests.rs`, `src/app/action_drain_history_tests.rs`) and
   update the descriptions of `app_state.rs`, `tabs.rs`, `timer_card.rs`, `debounce.rs`,
   `debounce_tests.rs`, `action_drain.rs`, `tempus_deck_app.rs`, `mod.rs`,
   `app_state_ordering_tests.rs`, `style.rs` to reflect the Task 4 responsibilities.
3. `.agent/project-info/architecture.md`: record the session-only in-memory temp table
   (never persisted; empty at boot by construction), NO DB deletion/schema change,
   the extended action order, the Remove-closes-info/Restore-reopens-nothing policy,
   and that repaint/sizing invariants are unchanged.
4. Update `.agent/project-info/context.md` (Recent Changes + Current Work Focus) with
   the Task 4 implementation, gate result, and the pending OP-T4-1..9 operator checks
   (project-info closing step).
5. Do NOT touch `README.md`, `CHANGELOG.md`, `brief.md`, `product.md`, or the Wave 5
   TODO file.

## 11. Verification (steps 4.5a/4.5b — pointers only; executed by their own agents)

- 4.5a (frontend-specialist) verifies the implementation against the 4.1a spec's
  V1–V29 with file/line or test-log evidence and carries OP-T4-1..9 as honest
  PENDING operator items (container success is NEVER Windows GUI evidence). Report
  saved as a 4.5a report file under `.kilo/plans/`.
- 4.5b (architector) checks adherence to this plan; the one pre-declared deviation to
  verify is the drain-test DB-preservation resolution in §7.10.3 (accept: privacy rule
  forbids widening `AppState` fields; equivalent coverage exists in
  `remove_hides_timer_without_deleting_db_row`).

## 12. Verification matrix → evidence map (from spec V1–V29)

| Evidence | Covers |
|---|---|
| Gate exit 0 / `ALL CHECKS PASSED` (§3) | V26; compile-level facts of V2, V7, V13, V14 |
| `app_state_history_tests.rs` 4 tests | V1, V3, V4, V5, V19, V23 |
| `history_restore_reinstates_stop_timestamp_order` | V6, V18, V23 |
| `action_drain_history_tests.rs` 4 tests | V5, V7, V8, V17, V24 |
| `history_restore_dialog_state_tests.rs` 4 tests | V24 |
| `debounce_tests.rs` 3 new tests | V9, V10, V25 |
| `wc -l` budget table (§3, §6) | V27 |
| Docs diffs (§10) | V28 |
| 4.5a report OP-T4-1..9 PENDING | V29; GUI evidence of V11, V12, V14–V16, V20 |
| Code inspection (reviewers, 4.3) | V21, V22 and cap/visibility rules of V27 |

## 13. Definition of done for step 4.2 (implementer exit criteria)

- All steps 7.1–7.10 applied; every structural decision matches §7 exactly.
- Gate: exit 0, `ALL CHECKS PASSED`, ≥250 tests.
- `wc -l` check (§3) within the §6 budget.
- No file outside the §6/§10 lists modified; `git status` clean of unexpected files.
- Clear summary: what was done, what was NOT done.

## 14. Completion (step 4.6)

1. In `.agent/todos/20261214/20261214-todo-1.md` change ONLY the Task 4 heading to
   `### Task 4: History Remove/Restore with temp table [DONE]`; preserve every other
   byte of the file (overwrite-todo rule).
2. Confirm the 4.4 code+docs commit exists (§4); if the tree holds only process
   artifacts, make the second commit exactly as listed in §4.
3. Verify `git status` shows no gitignored file staged and no leftover temp file.
4. NO push, NO branch merge, NO version bump — those belong to later workflow steps.
