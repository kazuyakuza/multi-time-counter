# Task 4 Front-end Technical Specification — History Remove/Restore with Session Temp Table

- **Workflow step:** 4.1a only
- **Date:** 2026-12-14
- **Authority:** `.agent/todos/20261214/20261214-todo-1.md`, Task 4 only
- **Related decision:** `.kilo/plans/20261214-operator-feedback-batch.md`, decision 4 and its History risk note
- **Status:** normative implementation specification; no implementation or runtime verification is performed by this document

## 1. Scope and technical baseline

Task 4 adds session-only removal from the visible History list and a confirmed restore of every removed timer. It does not delete persisted history.

| Concern | Fixed baseline |
|---|---|
| Application | TempusDeck, native Windows desktop; no web frontend |
| Language | Rust 1.99.1, edition 2021 |
| GUI | `eframe`/`egui` 0.31.1, immediate mode |
| Persistence | SQLite through `rusqlite` 0.37.0; schema version and SQL statements remain unchanged |
| TypeScript/CSS/routing/network API | Not applicable |
| Styling | Existing egui text styles, default fonts/colors/theme, and `src/app/style.rs` constants |
| State/rendering | egui-free `AppState` and dialog logic; thin egui renderers; deferred `TabAction` drain |
| Validation | Container-only formatter/compiler/tests/clippy; Windows GUI checks are operator-run |

The following existing behavior remains binding except where this specification explicitly amends it:

- History is ordered by `stopped_at DESC, id DESC` at the repository query and is rebuilt only at action/reload boundaries, never sorted per frame.
- `TabView` and `TimerCard` remain parameter objects. No positional argument lists are introduced.
- Every persisted lifecycle/details operation keeps its current behavior. Remove and Restore are not lifecycle transitions.
- The shell renders cards, then info windows, then drains actions. Task 4 inserts the restore modal after info windows and before the drain.
- The single post-drain running-only 250 ms repaint remains the only periodic repaint. No blanket repaint and no Q1 workaround is added.
- Window geometry, orientation, native resize behavior, and all frozen window-sizing values remain unchanged.

## 2. Fixed design decisions

1. **Temp table:** an `AppState` member containing `HistoryRemovals`, whose sole stored collection is `Vec<StoredTimer>`. It is constructed empty for every process and is never persisted.
2. **Visibility:** `AppState::stopped_timers()` remains the visible-History slice. Remove moves a `StoredTimer` from that vector to the temp vector; it performs no repository call.
3. **Reloads:** a normal DB reload partitions the freshly loaded stopped rows into visible and already-removed rows, so a reload cannot accidentally unhide a session removal.
4. **Restore:** non-empty Restore first drains and merges the temp vector into the visible vector in memory, restores History order, and only then performs one reconciliation `reload_from_db()`. The temp vector is already empty before that reload.
5. **Dialog:** use the real `egui::Modal` API in egui 0.31.1, not a second native viewport and not a hand-painted overlay. `Modal::new(id).show(ctx, ...)` supplies a centered foreground popup and an input-blocking backdrop.
6. **Dismissal:** No, Escape, and click-outside all mean cancel: close the dialog, keep every temp entry, and queue no Restore. Yes closes the dialog and queues the actual Restore action.
7. **Info-window policy:** Remove closes that timer's info window and discards unsaved drafts. Restore never reopens it automatically.
8. **Debounce:** Remove uses a timer-keyed `DebounceAction`. The Restore section button and the dialog's Yes button use two independent global 300 ms gates so opening the prompt cannot disable immediate confirmation.
9. **File-cap strategy:** extract the existing `AppStateSources` DTO and the shell's existing window-sizing/geometry methods before adding the new members. Do not solve the caps by expanding visibility or compressing unrelated logic.

## 3. Component and module contracts

### 3.1 New and changed production files

| File | Required responsibility |
|---|---|
| `src/app/app_state_sources.rs` **new** | Own the unchanged public `AppStateSources` DTO extracted from `app_state.rs`; no logic or tests. |
| `src/app/app_state.rs` | Keep canonical repositories/lists. Add the private `HistoryRemovals` member, construct it empty, and partition stopped rows during reload. Declare the private child module and the new app-state History test module. |
| `src/app/app_state/history_removals.rs` **new** | Egui-free temp-vector logic plus `impl AppState` History operations. As a child of `app_state`, it can access `AppState` private fields without making them `pub(super)` or `pub(crate)`. |
| `src/app/tabs.rs` | Add the three deferred actions; render the conditional History Restore control outside the card scroll region. Keep `TabView` fields unchanged. |
| `src/app/timer_card.rs` | Add Remove only to Stopped cards in the existing tertiary bottom action row. Keep `TimerCard` fields unchanged. |
| `src/app/debounce.rs` | Add the Remove timer-key variant and independent Restore-prompt/Restore-confirm global gates, all using the existing 300 ms window and injected clock. |
| `src/app/action_drain.rs` | Drain the new actions with no clock reads; own dialog-open/close dispatch and info-window synchronization at Remove/Restore boundaries. Add the dialog-state reference to its existing parameter object. |
| `src/app/history_restore_dialog_state.rs` **new** | Egui-free shell-session state: closed/open, empty-count rejection, one-shot No-focus request, confirm/dismiss transitions. It stores no timer, count snapshot, repository, or egui type. |
| `src/app/history_restore_dialog.rs` **new** | Thin `egui::Modal` renderer. Read the live removed count, emit Yes/No, queue only confirmed Restore, and map No/Escape/outside to dismissal. |
| `src/app/tempus_deck_app.rs` | Own `HistoryRestoreDialogState`; render the modal after info windows; pass it through `ActionDrain`; retain final repaint and exit behavior. |
| `src/app/tempus_deck_app/window.rs` **new** | Receive the extracted existing first-frame sizing, content-fit, constraints, timer-count, geometry-capture, and monitor helpers as `impl TempusDeckApp`; no behavior change. |
| `src/app/style.rs` | Add the single Task 4 spacing token specified in R16. Existing text, card, dialog-unrelated, and sizing metrics remain frozen. |
| `src/app/mod.rs` | Privately declare the new flat modules; re-export `AppState` and `AppStateSources` from their new respective private modules. Do not publicly re-export History/dialog internals. |

### 3.2 AppState API contract

Implement these methods in `app_state/history_removals.rs`, not in renderers:

| Method | Visibility | Contract |
|---|---|---|
| `removed_history_timer_count(&self) -> usize` | `pub(crate)` | O(1) temp-vector length; no DB read or clone. |
| `remove_history_timer(&mut self, timer_id: i64) -> bool` | `pub(crate)` | Move one visible stopped row to temp; `true` only when a visible row was moved. Unknown/already-hidden ids are `false` no-ops. |
| `restore_removed_history_timers(&mut self) -> Result<(), StorageError>` | `pub(crate)` | Empty temp: immediate `Ok(())`, no sort/reload. Non-empty: drain, deduplicate, order, then one reconciliation reload. |

Existing accessors retain their signatures:

- `stopped_timers()` exposes visible stopped rows only.
- `stored_timer_by_id()` searches active plus visible stopped rows only. A removed id cannot be opened through a stale `OpenInfo` action.
- No accessor exposes the temp slice or permits renderer mutation.

### 3.3 Dialog contracts

`HistoryRestoreDialogState` has exactly these behavioral operations; local helper names may be idiomatic only where the behavior is unchanged:

- `open(removed_count: usize) -> bool`: open only for a nonzero count; return whether a closed dialog was opened. A zero-count request leaves the state closed (dismissing any stale open state) and never opens. Reopening an already-open dialog with a nonzero count returns false and does not reset its focus state.
- `is_open(&self) -> bool`: read-only predicate.
- `take_no_focus_request(&mut self) -> bool`: return true once after each closed-to-open transition, then false until a later reopen.
- `confirm(&mut self) -> bool`: if open, close, clear pending focus, and return true as permission to queue Restore; if already closed, return false and queue nothing.
- `dismiss(&mut self)`: close and clear pending focus without requesting Restore.

`HistoryRestoreDialogView` is a parameter object containing only:

- `&mut HistoryRestoreDialogState`
- the current `removed_history_timer_count()` value
- `&mut DebounceClock`
- `&mut Vec<TabAction>`

The prompt reads that live count every frame. It never captures `<X>` in `TabAction` or dialog state.

## 4. Normative requirements

### R1 — Session scope and DB non-deletion are absolute

- `HistoryRemovals::default()` is empty and is initialized before the boot `reload_from_db()`.
- Remove and Restore must not call `TimerRepository::save`, `apply_transition`, `update_details`, any DELETE/UPDATE/INSERT statement, `SettingsRepository`, schema code, or checkpoint code.
- Remove performs zero DB reads and zero DB writes. Restore's only DB access is its single read-only reconciliation reload after the in-memory restore.
- No SQLite temp table, settings row, file, schema migration, `SCHEMA_VERSION` change, `Cargo.toml`/`Cargo.lock` change, or shutdown cleanup is introduced.
- Closing or crashing drops the vector naturally. A new `AppState` always starts with an empty temp vector and reloads every persisted stopped row.

### R2 — Preserve field privacy with a child History module

Create `src/app/app_state/history_removals.rs` as a private child of `app_state`:

- `HistoryRemovals` is visible only to its parent module and wraps a private `Vec<StoredTimer>`; derive `Default`.
- The child `impl AppState` may access `stopped_timers` and `history_removals` directly because Rust child modules can access ancestor-private items. Do not widen those fields.
- Only the reload-partition primitive needs `pub(super)` visibility to the parent. AppState operations called by the drain use the `pub(crate)` visibility in §3.2.
- Move `AppStateSources` unchanged to `app_state_sources.rs`; import it into `app_state.rs` so existing `use super::*` test children continue to compile. Change `app/mod.rs` to re-export it from `app_state_sources` while keeping the module private.
- Update the `app_state.rs` module header to describe visible History plus session removals, keeping the header concise enough for the 200-line cap.

This child-module choice is mandatory: a flat sibling implementation would require widening `AppState` fields and is noncompliant.

### R3 — Remove and reload-partition semantics

`remove_history_timer` must:

1. Find the first matching id in visible `stopped_timers`; return false if absent.
2. Remove that exact `StoredTimer` by value without cloning it.
3. Push it into temp unless that id is already present (defensive duplicate prevention), preserving every remaining visible row's relative order.
4. Return true without reloading or touching any other list.

`reload_from_db()` must load stopped rows using the existing repository call and then pass the loaded vector through `HistoryRemovals` before assigning `stopped_timers`:

- Empty temp: return the loaded vector directly, with no extra partition allocation.
- Non-empty temp: first build a temporary `std::collections::HashSet<i64>` from the temp ids, then iterate the SQL-ordered loaded rows once; append ids present in that set to a replacement temp vector and all others to the visible vector. The set is action/reload-local, never a second stored collection.
- Replace temp with that replacement vector and drop the temporary set. This refreshes removed snapshots from DB, preserves SQL History order inside temp after a reload, and drops a removed id only if it no longer exists in persisted stopped rows.
- Running, paused, merged-active ordering, query count, and error propagation remain unchanged.

### R4 — Restore is in-memory first, ordered, idempotent, and then reloaded

For a non-empty temp vector:

1. Drain every temp entry, leaving temp empty before any DB read.
2. For each drained row, append it to visible stopped rows only if that id is not already visible. This makes a repeated/already-reloaded restore incapable of creating duplicates.
3. Sort the visible vector once at this action boundary by actual stop timestamp descending, then timer id descending. Compare `timer().stopped_at()` in reverse and break equality with reverse `id()`; do not use creation order, temp insertion order, or stop-event row id.
4. Call `reload_from_db()` exactly once. With temp empty, the existing stopped SQL query returns all persisted stopped rows in the same order and the fast path returns them directly.
5. Return the reload result. If the read-only reload fails, the already-restored in-memory vector and empty temp remain in force; the drain surfaces no new error widget and does not issue a second reload.

For empty temp, return `Ok(())` immediately with no vector work and no reload. This empty-action guard is required even though the UI makes the action unreachable.

Restoration is therefore an in-memory membership operation; the reload reconciles canonical persisted content and is not a deletion, a condition for emptying temp, or permission to resurrect hidden rows on earlier reloads.

### R5 — Deferred TabActions and exact drain wiring

Add exactly:

- `TabAction::RemoveHistoryTimer { timer_id: i64 }`
- `TabAction::OpenHistoryRestoreDialog`
- `TabAction::RestoreRemovedHistoryTimers`

No variant carries a `StoredTimer`, count, draft reference, or repository object.

Extend `ActionDrain`'s existing parameter object with `&mut HistoryRestoreDialogState` and handle the variants in queue order:

- **Remove:** call `remove_history_timer`. On `true`, run the existing info-window synchronization so the now-invisible id is closed; on `false`, do nothing else. Do not reload and do not read a clock.
- **Open dialog:** call `HistoryRestoreDialogState::open` with the current removed count. Empty count stays closed. No timer synchronization, reload, or clock read.
- **Confirmed Restore:** dismiss the dialog defensively, call `restore_removed_history_timers`, ignore its `StorageError` under the established no-new-error-surface policy after the in-memory restore, then synchronize info windows once. Read no clock and issue no second reload.

The existing Create/Apply/OpenInfo/Save paths and their clock/reload behavior remain unchanged.

### R6 — Debounce keys and independence

- Add `DebounceAction::RemoveHistoryTimer` to the existing timer-keyed enum. Do not change domain `TimerAction`.
- Keep `BUTTON_DEBOUNCE_MS` private and exactly 300 ms; reuse `DEBOUNCE_WINDOW` and the injected `Instant` function for every new gate.
- Add independent `history_restore_prompt_last_used` and `history_restore_last_used` optional instants beside the creation gate, initialized to `None` in both constructors.
- Add `allow_history_restore_prompt` / `mark_history_restore_prompt_used` for the History section's Restore button.
- Add `allow_history_restore` / `mark_history_restore_used` for the modal Yes button.
- Do not use a sentinel timer id for either global Restore gate. Do not reuse one gate for prompt and confirmation: the two actions must not disable each other.
- Every accepted Remove, Restore-prompt, and Restore-confirm click follows allow → render enabled/disabled → mark → queue. No, Escape, outside dismissal, tab selection, and info-window Close are UI dismissal/navigation and are not debounced.

### R7 — Remove button per History card

Amend only the Stopped card's tertiary action composition:

- Keep top-to-bottom card order: name → counter row → From/To timestamps → tertiary actions.
- Replace the single bottom-row renderer with a `horizontal_wrapped` bottom row. Render `Info` first, then `Remove` only for `TimerState::Stopped`.
- Running and Paused cards retain Info alone and must never render Remove. Stopped cards retain no lifecycle glyph buttons.
- Both actions are ordinary full-word `egui::Button`s using the existing Button text style and default colors; no icon-only Remove, custom card color, or per-card style override.
- Remove uses `allow(timer_id, DebounceAction::RemoveHistoryTimer)`, `ui.add_enabled`, `mark_used`, then queues `RemoveHistoryTimer { timer_id }`.
- The visible text `Remove` is its accessibility label; do not add a separate icon tooltip requirement. Info behavior and its independent gate remain unchanged.
- The one-row-at-normal-width composition keeps `CARD_HEIGHT_ESTIMATE` at 208. `horizontal_wrapped` handles constrained width; no card/window metric is retuned.

### R8 — Conditional Restore section button

In `render_history_tab`, before the existing vertical card `ScrollArea`:

- If removed count is zero, render no Restore row, placeholder, label, or spacer.
- If nonzero, render one full-word button with exact text `Restore` in a leading action row, followed by `style::HISTORY_ACTION_SPACING`.
- The button remains outside the scroll region so it is reachable with long History and when every visible card has been removed.
- Gate it with `allow_history_restore_prompt`; on click mark that gate and queue `OpenHistoryRestoreDialog`.
- Keep the existing scroll region and exact `No stopped timers.` text for an empty visible list, including when all stopped rows are temporarily hidden. Do not add a second heading or removed-count label.
- Tab switching itself does not clear temp or dialog state.

### R9 — Shell ownership and mandatory shell extraction

`TempusDeckApp` owns `HistoryRestoreDialogState` as UI-session state, initialized closed in `with_state`; it is not stored in `AppState` or egui memory.

Before adding that member, extract the following existing methods/free helper unchanged into `src/app/tempus_deck_app/window.rs` as a private child `impl TempusDeckApp`:

- `apply_initial_window_size_once`
- `apply_restored_size_once`
- `fit_window_to_content`
- `current_constraints`
- `send_constrained_size`
- `timer_counts`
- `capture_geometry_snapshot`
- `monitor_screen`

Only the two methods called by the parent (`apply_initial_window_size_once` and `capture_geometry_snapshot`) need `pub(super)`; helpers remain private. The child may access the parent's private shell fields; do not widen them. Move the associated now-unused imports, retain `latest_geometry` and `on_exit` in the parent, and preserve sizing behavior exactly.

The parent update order becomes: sizing → geometry capture → display now → central tabs → info windows → History restore modal → one ActionDrain → running-only repaint. Construct `HistoryRestoreDialogView` with its parameter object and pass the same dialog state to the drain. No second native viewport or viewport callback is permitted.

### R10 — Real egui 0.31.1 Modal and exact content

Use `egui::Modal::new(egui::Id::new("history_restore_confirm")).show(ctx, ...)` with its default area, popup frame, and backdrop:

- egui 0.31.1 re-exports `Modal` at crate root. Its default area is centered, foreground, interactable, and `UiKind::Modal`; its backdrop blocks input to the rest of the UI. These are verified 0.31.1 API facts, not permission to substitute a `Window`.
- Do not use `egui::Window`, `.open(...)`, a titlebar close control, a custom `Area`, a custom backdrop color, `show_viewport_*`, or a second `ViewportBuilder`.
- If the live count is zero, defensively dismiss any stale open state and render no modal. Otherwise render a Body label with exact text `Restore <X> removed timers?`, where `<X>` is the current nonzero decimal count. Use this exact plural wording even when `X == 1`.
- Add `style::HISTORY_ACTION_SPACING`, then a `horizontal_wrapped` row containing full-word `Yes` followed by `No`.
- Yes uses the independent Restore-confirm gate and `ui.add_enabled`; an accepted click marks that gate, calls state `confirm`, and queues `RestoreRemovedHistoryTimers` only when `confirm` returns true.
- No calls `dismiss` and queues nothing.
- The modal has no extra title, explanatory label, timer list, checkbox, text editor, close icon, error row, or loading state.

### R11 — Dismissal precedence and keyboard/accessibility behavior

- Obtain the `ModalResponse` and use its real `should_close()` method. In 0.31.1 it returns true for backdrop click, or for Escape when this is the topmost modal and no popup is open.
- Resolve user intent in this precedence: Yes first; otherwise No; otherwise `should_close()` as dismiss. No and `should_close()` therefore never queue Restore and never alter temp.
- Do not separately consume Escape or implement outside-hit testing; `should_close()` already owns both behaviors.
- On each closed-to-open transition, call `request_focus()` once on the No response using `take_no_focus_request`; do not request focus every frame. No is the safe initial action.
- Yes and No remain standard keyboard-focusable egui buttons. Tab navigation and Enter/Space activation must work; Escape cancels. The full-word Remove/Restore/Yes/No labels are the accessible names.
- Background pointer interaction is blocked by the Modal backdrop. Info windows may remain open behind it, but cannot be interacted with until it closes.

### R12 — Info-window interplay

- Removing a visible stopped timer whose info window is open closes that session during the post-render Remove drain. Unsaved name/comment drafts and any inline save error are discarded with no additional confirmation and no implicit save.
- Other timers' info windows remain open and retain their sessions/drafts under the existing synchronization rules.
- Because `stored_timer_by_id` excludes temp rows, a stale `OpenInfo` for an already-removed id is a silent no-op with no DB read.
- Restoring does not reopen a previously closed info window. The restored card can open a fresh session through Info, initialized from the latest persisted/reloaded values.
- Opening the restore modal does not close unrelated info windows.

### R13 — Ordering and reload stability

- Removing leaves all remaining visible cards in their current relative order; no sort is performed on Remove.
- Pause/resume/create/details/defensive reloads preserve every still-removed id in temp and preserve visible History ordering.
- Restore reinserts every removed row by stop timestamp/id ordering, not at the front, back, or old removal position.
- Repeated Remove of an already-hidden id and repeated Restore with empty temp are no-ops; neither creates duplicate ids.
- No sorting occurs in `tabs.rs`, `timer_card.rs`, the dialog renderer, or any per-frame path. The only new sort is the non-empty Restore action sort; ordinary reload order remains the existing stopped SQL query.

### R14 — Restart and shutdown semantics

- App open constructs temp empty before boot reload; there is no persisted removed-id list to read or clean.
- Clean exit and crash require no Task 4 code. Do not change `on_exit`, checkpoint behavior, boot wiring in `main.rs`, or window-geometry persistence.
- Within one process, tab switches, info edits, and DB reloads do not reset temp. Only a non-empty confirmed Restore drains it, independently of the reconciliation reload outcome; process destruction also drops it.
- After process restart, all previously removed persisted stopped rows reappear and the Restore section button is absent until a new Remove occurs.

### R15 — Responsive layout, window sizing, and repaint

- There are no web breakpoints. Existing native resizing and vertical scrolling handle long History; the Restore row stays fixed outside that scroll region.
- Card actions wrap at constrained width through `horizontal_wrapped`; the modal sizes to its short content using the default centered area.
- Do not auto-resize on Remove, Restore, dialog open, or dialog close. `timer_counts()` continues to count visible stopped rows, but the one-shot initial sizing means later changes cause no native resize.
- Do not alter `window_sizing.rs`, `main.rs`, launch geometry, minimum sizes, orientation code, `CARD_HEIGHT_ESTIMATE`, `WINDOW_VERTICAL_CHROME`, or any frozen sizing test/value.
- No new `request_repaint`, `request_repaint_after`, timer, thread, or polling loop is added. Debounce re-enable follows the existing input/running-repaint policy.

### R16 — Styling tokens and visual acceptance

Add exactly one new constant to `style.rs`:

- `HISTORY_ACTION_SPACING: f32 = 8.0` — vertical gap after the History Restore action row and between modal prompt and Yes/No row.

Use the existing Body style for the prompt and `No stopped timers.`, Button style for all new full-word buttons, default Modal frame/backdrop, and default egui font families/colors/theme. No new fixed modal width/height, font, color, margin constant, global text-style mutation, or additional style token is allowed.

### R17 — Errors, loading, and performance budget

- There is no remote endpoint, async request, loading spinner, progress state, toast, or new error label.
- Remove is infallible for unknown ids and performs no allocation beyond temp growth. Non-empty reload partitioning is expected O(loaded stopped rows + removed rows), using the temporary HashSet and two partition vectors; empty-temp reloads take the direct fast path with neither allocation.
- Restore is O(stopped rows log stopped rows) only on a non-empty confirmed action and performs one existing reload, not a per-frame sort/read.
- Dialog count is O(1), dialog rendering occurs only while open, and no frame-time `StoredTimer` clones or DB reads are introduced.
- No dependency is added. Existing running-only repaint, query counts, and repository boundaries remain intact.

### R18 — Required AppState and ordering tests

Add `src/app/app_state_history_tests.rs` through the existing `#[path]` pattern and reuse `app_state_test_helpers.rs`. Keep fixtures small and use real in-memory SQLite. Add these scenarios:

1. **`remove_hides_timer_without_deleting_db_row`** — create/stop two timers; Remove one; assert its visible id is absent, temp count is one, the other visible id/order is unchanged, and `state.repository.list_by_state(TimerState::Stopped)` still contains both rows. Repeat the same Remove and assert false/no duplicate/no order change.
2. **`reload_keeps_removed_timer_hidden_and_temp_counted`** — create two stopped rows and one active row; Remove one stopped row and invoke `reload_from_db`; assert the id remains hidden, temp count remains one, and remaining History order is unchanged. Pause then resume the active row, update details for the visible stopped row, and repeat those assertions after each operation. Use small local transition helpers to keep the test body under 50 lines.
3. **`restore_reloads_all_rows_and_empty_restore_is_noop`** — after a Remove, call `restore_removed_history_timers`; assert all original ids are visible exactly once and temp is zero. Call it again and assert `Ok(())`, unchanged ids/count, and no duplicates.
4. **`restart_starts_with_empty_temp_and_reloads_removed_rows`** — Remove and assert hidden; move the private `repository` out of `state` inside this child test (destructure `AppState`, which has no `Drop`), reconstruct with `AppState::new(sources(repository))`, and assert temp zero plus every persisted stopped id visible. This uses the same in-memory connection and creates no temp file.

Extend `src/app/app_state_ordering_tests.rs` with:

5. **`history_restore_reinstates_stop_timestamp_order`** — reuse `three_timer_state`/`stop`: stop C at `1_700_000_100`, A at `1_700_000_300`, then B at `1_700_000_300`; assert initial History `[B,A,C]` because A/B tie and B has the greater id. Remove A then C to leave `[B]`, restore the bulk temp table, and assert exact `[B,A,C]`, no duplicates, and empty temp. This one scenario proves primary stop-time ordering, id-descending ties after restore, and independence from temp removal order; do not weaken the existing three History tests.

All existing AppState tests remain unchanged and must pass.

### R19 — Required egui-free drain and dialog tests

Add `src/app/action_drain_history_tests.rs` through `action_drain.rs`'s `#[path]` test pattern. Use real in-memory AppState fixtures local to this integration-test module and the real `InfoWindows`, `InitialTimeDraft`, and `HistoryRestoreDialogState`:

1. **`remove_action_closes_removed_info_window_only`** — open two stopped timers' sessions, drain Remove for one, assert only that id closes, the card is hidden, temp count is one, and the DB stopped rows remain. Drain a stale OpenInfo for the removed id and assert its session remains closed while the other session remains open.
2. **`dialog_confirm_restores_and_closes`** — Remove, drain OpenHistoryRestoreDialog and assert open, call dialog `confirm` and drain the resulting RestoreRemovedHistoryTimers action, then assert closed dialog, restored visible ids, and empty temp.
3. **`dialog_cancel_keeps_temp_and_reopen_count`** — Remove, open, call `dismiss` without queueing Restore, assert closed dialog plus unchanged hidden ids/temp count; reopen and assert the same count is used.
4. **`open_dialog_with_empty_temp_is_noop`** — drain OpenHistoryRestoreDialog with zero removals and assert closed; drain RestoreRemovedHistoryTimers and assert no visible/state change.

Add `src/app/history_restore_dialog_state_tests.rs` through the state module's `#[path]` pattern:

5. **`empty_temp_cannot_open_dialog`** — `open(0)` returns false and leaves the state closed.
6. **`confirm_closes_and_returns_restore_permission_once`** — nonzero open, first confirm true/closed, stale second confirm false with no reopen.
7. **`dismiss_closes_without_restore_and_clears_focus`** — open, dismiss, assert closed and no pending focus; temp behavior is covered by the drain integration test above.
8. **`no_focus_is_requested_once_per_open`** — first take true, second false, repeated open while already open does not rearm, dismiss/reopen rearms once.

These are logic tests, not egui snapshots. Exact visual text/placement, actual backdrop behavior, and real keyboard interaction remain operator checks.

### R20 — Required debounce tests

Extend `debounce_tests.rs` using its existing fake `Instant` clock:

- `remove_history_gate_has_the_same_300ms_window`: false at 299 ms, true at 300 ms after `mark_used(id, RemoveHistoryTimer)`.
- `restore_prompt_and_confirm_gates_have_the_same_300ms_window`: independently exercise each global gate at 299/300 ms.
- `restore_prompt_confirm_creation_and_timer_keys_are_independent`: marking any one of prompt, confirm, creation, or Remove must leave every unrelated key open; specifically prompt-open never disables Yes and Yes never disables prompt-open.
- Existing transition/OpenInfo/SaveDetails/creation tests remain and pass.

### R21 — File/method limits and automated gate

- `app_state.rs` uses the R2 DTO extraction plus concise updated module docs and must remain at or below 200 lines after the field, initialization, reload partition, child-module declaration, and test declaration.
- `tempus_deck_app.rs` uses the R9 extraction before dialog additions and must remain at or below 200 lines.
- Every touched/new `src/` file is at most 200 lines; every function/test body at most 50 lines; nesting follows the max-depth rule; compound enable/render predicates use named helpers; parameter objects are used instead of positional argument growth.
- No commented-out code is introduced and unrelated code is preserved.
- After implementation, run the complete existing gate inside the Alpine VM, calling `vm_status` first:

```text
docker compose -f /multi-time-counter/docker-compose.yml run --rm rust sh scripts/dev-checks.sh
```

Required result: exit code 0 and `ALL CHECKS PASSED`, including formatting, locked check, all existing/new tests, and clippy. The host must not run Cargo. No gate is run during this 4.1a specification step.

### R22 — Documentation and scope boundaries

During the later documentation step, update only directly affected material:

- `docs/egui-ui-conventions.md`: fixed Restore row outside History scrolling; Stopped Info+Remove row; new debounce gates; new action/drain/modal order; in-memory reload partition/restore ordering; Remove-closes-info policy; test placements; `HISTORY_ACTION_SPACING`; real Modal dismissal semantics.
- `.agent/project-structure.md`: new child/flat modules, tests, AppStateSources extraction, and changed shell/History responsibilities.
- `.agent/project-info/architecture.md`: session-only temp state, no DB deletion/schema change, action order, info policy, and unchanged repaint/sizing invariants.

Do not modify `brief.md`/`product.md` in Task 4; their required History-policy wording belongs to the separate batch documentation task and must not be pulled into this implementation. Do not implement Pause all, History search/filter/permanent deletion, Settings, checkpoint/crash-restore dialogs, orientation switching, window resizing changes, version changes, new dependencies, or Q1 fixes.

## 5. Verification matrix

The 4.5a verifier must record PASS/FAIL with file/line or test-log evidence. GUI-only items remain operator evidence and must not be inferred from container success.

| ID | Requirement | Acceptance evidence |
|---|---|---|
| V1 | R1, R14 | Temp is an in-memory `Vec<StoredTimer>` constructed empty; no persistence/schema/shutdown addition exists; restart test proves all rows return with temp zero. |
| V2 | R2 | History is a private `app_state` child; AppState fields remain private; AppStateSources moved unchanged and public app re-exports still compile. |
| V3 | R3 | Remove moves rather than clones/deletes, is idempotent, preserves remaining order, and performs no reload/repository call. |
| V4 | R3, R13 | Non-empty reload partition keeps removed ids hidden and refreshes temp from SQL-ordered stopped rows; empty-temp reload has a direct fast path. |
| V5 | R4 | Non-empty Restore drains temp before one reconciliation reload; reload failure cannot repopulate temp or undo the in-memory restore; empty Restore performs no reload. |
| V6 | R4, R13 | Restore deduplicates ids and sorts by stop timestamp descending/id descending only at the action boundary; ordering test passes. |
| V7 | R5 | Exactly the three specified TabActions exist and exhaustive drain arms are wired in queue order through the existing parameter object. |
| V8 | R5, R17 | New drain arms read no clock; Remove has no reload; Open has no timer sync/reload; confirmed Restore has at most one reload and one info sync. |
| V9 | R6, R20 | Remove uses its own timer-keyed variant with 300 ms boundaries and independent keys; domain TimerAction is untouched. |
| V10 | R6, R20 | Prompt and confirmation use distinct global optional-instant gates, not sentinel ids; 299/300 ms and independence tests pass. |
| V11 | R7 | Only Stopped cards render Info then Remove in one wrapping tertiary row; Running/Paused remain Info-only; Remove follows allow/mark/queue. |
| V12 | R8 | Restore appears only for nonzero temp, outside the scroll region, with exact text and prompt gate; zero temp leaves no row/spacer. |
| V13 | R9 | Shell owns dialog state; the specified existing window helpers moved unchanged to the child module; parent/child visibility and update order match the spec. |
| V14 | R10 | Real `egui::Modal` with stable id/default area/frame/backdrop is used; exact prompt and Yes-then-No content are present; no Window/native viewport substitute exists. |
| V15 | R10–R11 | Yes marks/confirms/queues; No dismisses without queueing; `should_close()` handles Escape/outside with the specified precedence and temp preservation. |
| V16 | R11 | No receives focus once per opening only; ordinary buttons provide accessible names and keyboard activation; no per-frame focus request exists. |
| V17 | R12 | Remove closes only the removed timer's info session and discards drafts; stale OpenInfo cannot find temp rows; Restore does not reopen sessions. |
| V18 | R3–R4, R13, R18 | Reload/remove/restore ordering and idempotence tests pass; no renderer/per-frame sort was added. |
| V19 | R14, R18 | Same-connection restart reconstruction passes without a temp file; no boot/exit/checkpoint changes exist. |
| V20 | R15 | No Task 4 native resize/orientation/sizing/repaint changes; long list and wrapping remain handled by existing scroll/wrap layout. |
| V21 | R16 | Exactly `HISTORY_ACTION_SPACING = 8.0` is added; all other visual/sizing tokens and global style application are unchanged. |
| V22 | R17 | No dependencies/network/loading UI/frame-time DB reads or clones; empty reload and dialog/render performance constraints are met. |
| V23 | R18 | All four named AppState scenarios plus the named ordering scenario exist and pass using real in-memory SQLite; existing ordering tests remain. |
| V24 | R19 | All four drain integration and four dialog-state scenarios exist and pass without egui snapshots. |
| V25 | R20 | All new debounce tests and every pre-existing debounce test pass with the injected clock. |
| V26 | R21 | Container gate exits 0 with `ALL CHECKS PASSED`; no host Cargo command was used. |
| V27 | R21 | Every touched source file is ≤200 lines, methods/tests ≤50 lines, visibility/depth/argument rules hold, and no cap workaround widened private state. |
| V28 | R22 | Only directly affected docs/code changed; no brief/product edit or unrelated batch/future scope appears. |
| V29 | R7–R15 | OP-T4-1 through OP-T4-9 are carried into the verification report with honest PENDING/results; container success is not represented as Windows GUI evidence. |

## 6. Operator checklist additions

All items are **PENDING** by definition in this specification and require a real Windows GUI pass.

### OP-T4-1 — Remove placement and state validity

Open Running and History. Confirm Running/Paused cards have no Remove button. Confirm every Stopped History card has full-word `Info` then `Remove` in its bottom action row, with unchanged name/elapsed/date hierarchy and no lifecycle glyphs. Click Remove and confirm only that card disappears.

### OP-T4-2 — Multiple removals and persistent Restore access

Remove two or more History cards, then open a long History list if available. Confirm `Restore` appears above the scroll list and remains reachable while scrolling. Remove every visible History card and confirm Restore is still visible above exact `No stopped timers.` text. Confirm remaining cards do not change relative order.

### OP-T4-3 — Exact prompt, count, and modal blocking

With multiple removals, click Restore. Confirm a centered modal with backdrop shows exact `Restore <X> removed timers?` and the correct X, followed by `Yes` then `No`. Confirm the count updates on a later prompt after changing the number removed. While open, attempt to click cards, tabs, Restore, and an info window behind it; confirm background interaction is blocked.

### OP-T4-4 — No, Escape, and outside-click cancellation

For each of No, Escape, and clicking the backdrop: open the prompt, cancel, and confirm the dialog closes, the same cards stay hidden, and reopening Restore shows the same X. Confirm no history is restored and no duplicate dialog appears. Repeat with X = 1 and confirm exact text `Restore 1 removed timers?`.

### OP-T4-5 — Confirmed bulk restore and ordering

Stop timers at distinguishable times (including an earlier-created timer stopped later), Remove at least two in an order different from History order, then choose Yes. Confirm every removed card returns exactly once, newest stop first, temp is emptied, Restore disappears, and the dialog closes. Click where Restore was and confirm no empty restore/dialog action is possible.

### OP-T4-6 — Reload stability within the session

With one or more cards removed, pause/resume another active timer and save name/comment details for a visible stopped timer through Info. Confirm removed cards stay hidden, Restore remains with the correct count, and visible History order stays stable. Then choose Yes and confirm canonical persisted details and correct order.

### OP-T4-7 — Info-window removal policy and keyboard access

Edit a stopped timer's Info drafts without saving, then Remove that card. Confirm its info window closes without saving or another prompt while other info windows stay open. Restore it and confirm the info window does not reopen automatically; open Info and verify saved values replace the discarded drafts. On the next prompt confirm No receives initial focus once, Tab navigates Yes/No, Enter/Space activates the focused button, and Escape cancels.

### OP-T4-8 — Debounce and no duplicates

Rapidly double-click Remove, Restore, and Yes in separate trials. Confirm no duplicate temp entries, no duplicate restored cards, and no stacked duplicate dialogs. Confirm the clicked control is disabled for the established short gate and that opening Restore does not unnecessarily disable a separate Remove or Yes action beyond its own 300 ms gate.

### OP-T4-9 — Restart proves session scope and DB preservation

Remove one or more History cards, close the app without Restore, and reopen it. Confirm every previously removed persisted card is back in correct History order and Restore is absent. Repeat after an unclean process termination if practical; confirm the same result. No removed-id file/setting is created, and no clean-exit behavior changes.
