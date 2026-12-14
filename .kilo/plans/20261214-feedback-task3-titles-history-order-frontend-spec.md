# Task 3 Front-end Technical Specification — Remove Double Titles + History Newest First

- **Workflow step:** 4.1a only
- **Date:** 2026-12-14
- **Authority:** `.agent/todos/20261214/20261214-todo-1.md`, Task 3
- **Related decision:** `.kilo/plans/20261214-operator-feedback-batch.md`, decisions 5 and 7
- **Status:** implementation specification; no implementation or runtime verification is performed by this document

## 1. Scope and technical baseline

Task 3 has exactly two user-visible outcomes:

1. Remove the duplicated inner `Running`, `History`, and `Settings` headings while retaining the tab selector as the sole tab title.
2. Render stopped timers by most recent stop first, with deterministic tie handling and automated ordering coverage equivalent to the existing active-list coverage.

Technical baseline read from the repository:

| Concern | Contract |
|---|---|
| Application | TempusDeck, native Windows desktop; no web frontend |
| Language | Rust 1.99.1, edition 2021 |
| GUI | `eframe`/`egui` 0.31.1, immediate mode |
| Persistence | SQLite through `rusqlite` 0.37.0 with bundled SQLite |
| TypeScript/CSS/routing | Not applicable; there is no TypeScript configuration, CSS pipeline, web router, or network API |
| Styling | Existing egui text styles and `src/app/style.rs` constants |
| State/rendering | egui-free `AppState`; thin egui renderers; in-memory lists read each frame |
| Validation | Container-only formatter/compiler/tests/clippy; Windows GUI checks are operator-run |

Current implementation facts that drive this specification:

- `src/app/tabs.rs` emits the three duplicate headings at lines 93, 145, and 156.
- `Tab::label()` already supplies the selector text and must remain the single source of those labels.
- `src/persistence/statements.rs` currently uses `SELECT id FROM timers WHERE state = ?1 ORDER BY id` for every state, so History is creation-id ascending.
- `timers.stopped_at` is populated transactionally with the stop transition. `TimerRecord` validation requires a stopped timer's `stopped_at` to equal its final event timestamp.
- `StoredTimer::timer().stopped_at()` exposes the rehydrated stop timestamp, but no per-frame sort is needed or permitted.
- Timestamps are stored as fixed-width UTC `YYYY-MM-DDTHH:MM:SSZ`; lexicographic SQL ordering therefore matches chronological ordering for valid persisted values.
- `src/app/app_state.rs` is currently 198 lines. The chosen design requires no production change to that file.

## 2. Component, state, and persistence contracts

### 2.1 UI boundaries

| Unit | Required responsibility | Unchanged contract |
|---|---|---|
| `Tab` / `Tab::label()` | Provide `Running`, `History`, and `Settings` selector labels | Private label helper and all label strings remain unchanged |
| `TabView` | Render selector, separator, and selected tab content | Existing fields, inputs, and `show` dispatch remain unchanged |
| Running renderer | Creation controls followed by the active-card scroll region | `InitialTimeInput`, creation debounce, `New timer`, active ordering, and empty text remain unchanged |
| History renderer | Stopped-card scroll region | `stopped_timers()` is consumed directly; no renderer-side sorting |
| Settings renderer | Existing Wave 5 placeholder | Exact text `Settings (implemented in Wave 5).` remains |
| `TimerCard` | Render each supplied stored timer | Card content, hierarchy, state-valid buttons, debounce, Info flow, and accessibility labels remain unchanged |
| `TabAction` | Carry existing deferred user actions | No variant, payload, output/event, or drain change |

The selector row and the separator immediately following it remain outside every scroll region. Creation controls remain outside the Running card scroll region. Only dynamic cards remain inside the list scroll regions.

### 2.2 State and repository boundaries

- `AppState` keeps the existing `stopped_timers: Vec<StoredTimer>` as the canonical in-memory History list.
- `AppState::stopped_timers(&self) -> &[StoredTimer]` keeps its signature. After every successful reload, its returned slice is in the History order defined below.
- `AppState::reload_from_db()` remains the sole list-rebuild boundary. No additional History cache, ordering accessor, repository injection, action, or mutable UI ordering state is introduced.
- `TimerRepository::list_by_state(&self, TimerState)` keeps its signature and row-rehydration behavior. Only the stopped-state ID query receives the new ordering.
- `timer_reader::load_timer_ids_by_state` remains the private query execution path. It selects the stopped query only for `TimerState::Stopped`; Running and Paused retain the existing ascending-id ID query.
- No `AppState`, `tabs.rs`, `TimerCard`, action-drain, shell, domain, schema, or window-sizing sorting logic is added.

### 2.3 Local API, errors, and loading

There is no remote endpoint or asynchronous loading state. The local persistence contract changes only in row order:

- Query parameter remains the encoded timer state in `?1`.
- Selected column remains only `id`; subsequent `StoredTimer` loading is unchanged.
- `StorageError`, `TimerUpdateError`, and existing defensive reload behavior remain unchanged.
- No new error label, toast, dialog, retry, loading indicator, or repaint is introduced.

## 3. Normative requirements

### R1 — Remove only the three duplicate inner headings

Delete these three rendering calls and no surrounding behavior:

- `ui.heading(Tab::Running.label());` from `render_running_tab`.
- `ui.heading(Tab::History.label());` from `render_history_tab`.
- `ui.heading(Tab::Settings.label());` from `render_settings_tab`.

Do not remove or inline `Tab::label()` itself: the selector continues to use it. Do not remove timer names, card titles, Info-window titles, or any other heading outside these three calls.

### R2 — Fixed post-change tab content and spacing

After the selector separator, each tab must have exactly this leading content:

| Tab | First content after selector separator | Required remainder |
|---|---|---|
| Running | `show_creation_controls(ui)` | Existing initial-time input, existing action spacing, `New timer`, then vertical active-card `ScrollArea` |
| History | Vertical stopped-card `ScrollArea` | Exact `No stopped timers.` empty text or stopped cards in the specified order |
| Settings | Existing placeholder label | Exact `Settings (implemented in Wave 5).` text |

Do not add a replacement label, spacer, margin, separator, or style constant. Removing each heading also removes its occupied height and associated layout spacing; the following existing content moves upward naturally. The existing selector separator and `INITIAL_TIME_ACTION_SPACING` remain unchanged.

### R3 — Preserve behavior and visual hierarchy outside the removed headings

- Selector labels remain exactly `Running`, `History`, and `Settings`.
- Selector navigation, keyboard/focus behavior, creation gating, lifecycle actions, Info windows, empty states, and scrolling remain unchanged.
- The Task 2 card hierarchy remains unchanged: timer name, counter/actions, human-readable `From:`/`To:` rows, and Info row are not restyled.
- `src/app/style.rs` keeps all existing text sizes and spacing tokens. In particular, removing tab headings is not permission to remove the global Heading style or retune card constants.
- No new interactive element is introduced; no accessibility label, tooltip, or contrast behavior changes.

### R4 — History primary sort key is the actual stop timestamp

History is ordered by `timers.stopped_at DESC`, meaning the timer with the most recent stop event appears first.

This is deliberately **not** creation-id descending. Creation id records creation order, while the requirement is stop recency; an earlier-created timer can be stopped later and must then appear above a later-created timer stopped earlier.

This is also not stop-event-row-id ordering. Event row id represents insertion order, not the event's `occurred_at` value. The canonical `timers.stopped_at` column is written in the same transaction as the stop event and is validated against the final stop event during rehydration, so it directly supplies the required history semantic without a join.

### R5 — Equal stop timestamps use creation id descending as a deterministic tie-breaker

The complete SQL ordering is:

```sql
ORDER BY stopped_at DESC, id DESC
```

For two or more stopped timers with equal stop timestamps, the larger timer id appears first. This tie-breaker is deterministic and mirrors the active list's newest-creation-first convention without overriding the primary stop-time semantic.

### R6 — Implement ordering in a dedicated stopped-state SQL query

In `src/persistence/statements.rs`, retain the existing `SELECT_TIMER_IDS_BY_STATE_SQL` unchanged and add one private constant with this contract:

```rust
pub(super) const SELECT_STOPPED_TIMER_IDS_BY_STATE_SQL: &str =
    "SELECT id FROM timers WHERE state = ?1 ORDER BY stopped_at DESC, id DESC";
```

In `src/persistence/timer_reader.rs`:

- Import the new constant.
- Select the query with an exhaustive `match` on `TimerState`: `Stopped` uses the new constant; `Running | Paused` uses the existing constant.
- Keep one existing parameter-binding and row-collection path after query selection.
- Do not add a join, event-table ordering, schema migration, index, new repository method, or a second stopped-list query.

`TimerRepository::list_by_state(TimerState::Stopped)` thereby returns stop-time newest-first directly from the existing reload path. Running and Paused query order remains ascending id.

### R7 — Reload-only rebuild; never sort during rendering

- `stopped_timers` is assigned only by the existing `reload_from_db()` path at boot and after the already-existing create/apply/details/defensive reloads.
- A stop action persists first and reloads once; the newly stopped timer is then positioned by stop timestamp and id, not appended blindly.
- Pause/resume of another active timer, creation, details edits, and defensive reloads may invoke the existing reload, but the deterministic keys leave existing History relative order unchanged.
- `AppState::stopped_timers()` only returns the cached slice. It performs no DB read, clone, or sort.
- `tabs.rs` renders that slice directly. It performs no sort and issues no repository call.
- No periodic repaint, frame-time DB read, frame-time sort, or additional cached `stopped_timers_newest_first` vector is introduced.

### R8 — Responsive behavior and window sizing remain unchanged

- Existing native resize behavior, scroll behavior, orientation code, monitor constraints, geometry restore, and minimum sizes are untouched.
- `src/app/window_sizing.rs`, `src/main.rs`, `src/app/tempus_deck_app.rs`, and all sizing constants remain unchanged for Task 3.
- The removed heading space is not compensated by resizing or retuning `WINDOW_VERTICAL_CHROME`, card estimates, or any other frozen sizing value.
- There are no web breakpoints. Existing vertical scrolling must continue to handle lists exceeding the available window height.

### R9 — Performance and dependency budget

- Add no dependency and make no `Cargo.toml`/`Cargo.lock` change.
- Preserve the existing number of repository reads per reload: one ID query per state followed by the existing per-id loads. The stopped query adds ordering but no join or extra query.
- Perform History ordering only at reload, never per frame.
- Add no clone of the stopped vector and no new long-lived allocation beyond the SQL constant and query-selection match.
- Preserve running-only repaint cadence and idle paused/stopped/empty frames.

### R10 — Extend the existing app-state ordering test module

Add History coverage to `src/app/app_state_ordering_tests.rs`, beside the active-list tests. Reuse `three_timer_state`, `pause`, `resume`, `stop`, and the shared in-memory SQLite fixtures. Add one small `stopped_ids(&AppState) -> Vec<i64>` helper analogous to `active_ids`.

Add exactly these three named test scenarios; local implementation details may be idiomatic, but the actions and expected IDs are fixed:

1. **`history_list_sorts_out_of_order_stops_by_stop_timestamp`**
   - Start with `(a_id, b_id, c_id)` from `three_timer_state()`; creation ids are `a < b < c`.
   - Stop B at `1_700_000_200`; assert History is `[b_id]`.
   - Stop A at `1_700_000_300`; assert History is `[a_id, b_id]`. The earlier-created timer stopped later is first.
   - Stop C at `1_700_000_100`; assert History is `[a_id, b_id, c_id]`.
   - This single test proves primary stop-time ordering, out-of-order stop insertion, and distinction from creation-id descending, which would incorrectly produce `[c_id, b_id, a_id]` for the final timestamps.
   - All timestamps are valid for each timer's own event chronology; no domain or persistence constraint is bypassed.

2. **`history_list_breaks_equal_stop_timestamps_by_id_descending`**
   - Start with A/B/C from `three_timer_state()`.
   - Stop A, then B, then C, all at `1_700_000_100`.
   - Assert `stopped_ids(&state) == [c_id, b_id, a_id]`.
   - This proves the id-descending tie-breaker independently of insertion order.

3. **`history_list_order_survives_pause_resume_and_details_reloads`**
   - Start with A/B/C from `three_timer_state()`.
   - Stop B at `1_700_000_100`, then A at `1_700_000_200`; assert `[a_id, b_id]` while C remains active.
   - Pause C at `1_700_000_300` and resume C at `1_700_000_400`; assert History remains `[a_id, b_id]`.
   - Call `update_details` for stopped A with a nonblank replacement name and comment; assert the update succeeds and History remains `[a_id, b_id]`.
   - This proves that existing reload-triggering edits do not visibly reorder History.

All pre-existing active-list tests remain unchanged and must continue to pass. Empty/single-item History behavior remains covered by the existing app-state tests; no redundant new empty-list test or UI snapshot harness is added.

### R11 — File and method size limits are architectural constraints

- `src/app/app_state.rs` requires **no production edit** under the selected SQL design and must remain at its current 198 lines or fewer. Do not add a sort, helper, field, accessor, or test-module declaration there.
- History tests use the already-declared `app_state_ordering_tests.rs` module. Keep that file below the 200-line source-file cap by using the existing fixtures plus the single `stopped_ids` helper and the three tests above.
- `src/persistence/timer_reader.rs` must remain below 200 lines after adding query selection.
- Every new test body remains below the 50-line method cap and avoids nesting beyond the established test style.
- If an implementation appears to require new `app_state.rs` ordering code or a new test-module declaration, it is noncompliant with this specification. Return to the dedicated-SQL design; do not create an extraction module as a workaround.

### R12 — Automated verification gate

After implementation, run the complete existing gate inside the Alpine VM, calling `vm_status` first:

```text
docker compose -f /multi-time-counter/docker-compose.yml run --rm rust sh scripts/dev-checks.sh
```

Required result: exit code 0 and `ALL CHECKS PASSED`, including formatting, locked check, all existing tests plus the three new History tests, and clippy. The host must not run Cargo. No gate is run during this 4.1a specification step.

### R13 — Documentation and scope boundaries

During the later documentation step, update only directly affected descriptions:

- `docs/egui-ui-conventions.md` §3: tab content no longer has inner headings; History is stop-timestamp descending with id-descending ties and reload-only ordering.
- `.agent/project-structure.md`: update the `tabs.rs`, ordering-test, and persistence-query descriptions that currently describe headings or ascending History.
- `.agent/project-info/architecture.md`: update the same tab/order invariants without changing unrelated architecture.

Do not implement or design Task 4 Remove/Restore, Task 5 Pause all, Settings functionality, History search/filter/deletion, orientation switching, window resizing changes, card restyling, version changes, README/changelog changes, or new dependencies.

## 4. Verification matrix

The implementation verifier must record each item as PASS/FAIL with file/line or test-log evidence. GUI-only items remain operator evidence rather than claims from container tests.

| ID | Requirement | Acceptance evidence |
|---|---|---|
| V1 | R1–R2 | Running contains no inner `ui.heading`; after the selector separator, creation controls are the first content; initial-time input and `New timer` remain outside the card scroll region. |
| V2 | R1–R2 | History contains no inner `ui.heading`; its scroll region immediately follows the selector separator; exact `No stopped timers.` remains. |
| V3 | R1–R2 | Settings contains no inner `ui.heading`; exact Wave 5 placeholder remains immediately after the selector separator. |
| V4 | R2–R3 | No replacement spacer/label/style token was added; selector separator and existing creation spacing remain; no timer/card/Info heading was removed. |
| V5 | R3 | Selector labels, tab dispatch, controls, actions, debounce, Info windows, card hierarchy, and accessibility labels are unchanged. |
| V6 | R4 | Out-of-order stop test passes with final `[a_id, b_id, c_id]`, proving stop timestamp rather than creation id or insertion row id is primary. |
| V7 | R5 | Equal-timestamp test passes with `[c_id, b_id, a_id]`, proving deterministic id-descending ties. |
| V8 | R6 | A dedicated stopped-state statement contains `ORDER BY stopped_at DESC, id DESC`; only Stopped selects it; Running/Paused retain the original ascending-id statement. |
| V9 | R6 | Query parameter/result shape and rehydration remain unchanged; there is no join, migration, index, extra repository method, or extra reload query. |
| V10 | R7 | Pause/resume/details test passes with `[a_id, b_id]` after every reload-triggering operation. |
| V11 | R7, R9 | `stopped_timers()` and `tabs.rs` contain no sorting or DB access; no per-frame sort/read, extra stopped cache/clone, or repaint change exists. |
| V12 | R8 | `window_sizing.rs`, shell sizing/geometry files, sizing constants, orientation code, and repaint cadence are unchanged; long History still scrolls. |
| V13 | R9 | No dependency/lockfile change and no additional per-reload query was introduced. |
| V14 | R10 | All five pre-existing active-ordering tests remain and pass; all three new named History tests exist and pass through real in-memory SQLite. |
| V15 | R11 | `app_state.rs` has no production ordering addition and is at most 198 lines; every touched source file is below 200 lines and every new test body below 50 lines. |
| V16 | R12 | Container gate exits 0 with `ALL CHECKS PASSED`; no host Cargo command was used. |
| V17 | R13 | Only Task 3 code/tests and directly affected documentation changed; no Task 4/5 or other deferred scope appears. |
| V18 | R1–R9 | Operator checklist OP-T3-1 through OP-T3-5 is present in the verification report with honest PENDING/results; container success is not represented as Windows GUI validation. |

## 5. Operator checklist additions

These checks are for the later Windows GUI verification. They are **PENDING** by definition in this specification and must not be marked complete by implementation or container tests.

### OP-T3-1 — Running title and leading controls

Open Running. Confirm `Running` appears once as the selected tab label, with no repeated large heading below it. Confirm the initial-time controls and `New timer` are the first content below the selector separator, remain usable, and are not inside the card scroll list.

### OP-T3-2 — History and Settings title removal

Open History and confirm there is no repeated `History` heading; the first stopped card or exact `No stopped timers.` message follows the selector separator. Open Settings and confirm there is no repeated `Settings` heading; only the existing Wave 5 placeholder remains.

### OP-T3-3 — History follows stop recency, not creation order

Create three timers in order and give them identifiable names A, B, and C through their Info windows. Stop B first, A second, and C third, allowing distinct stop times. Open History and confirm the order is **C, A, B**: C has the newest stop, A the next, and B the oldest. This distinguishes stop recency from creation-id order.

### OP-T3-4 — Order survives restart

With the OP-T3-3 records present, close and reopen the application. Confirm History remains **C, A, B**, all cards retain their data, and no duplicate History heading appears.

### OP-T3-5 — Existing edits do not move History cards

Keep at least one additional active timer. Pause and resume it, then edit and save a stopped timer's name/comment through its Info window. Confirm the stopped timer's new details appear but the History relative order remains unchanged. Confirm long lists still scroll and no window auto-resize or spacing compensation was introduced.

## 6. Implementation file allowance for the junior implementer

Production/test changes are limited to:

- `src/app/tabs.rs` — three heading-call deletions only.
- `src/persistence/statements.rs` — one stopped-ID query constant.
- `src/persistence/timer_reader.rs` — import and exhaustive state-based query selection.
- `src/app/app_state_ordering_tests.rs` — one ID helper, three specified tests, and the required `TimerDetailsUpdate` import.

No other application source file is authorized for Task 3 under this specification. Documentation edits are deferred to step 4.4 and limited by R13. The implementer handles minor local formatting and variable details only; sort keys, query selection, test scenarios, component boundaries, spacing behavior, and file boundaries are fixed above.
