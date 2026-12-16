# Task 3 Front-end Technical Specification — Exit Behavior Setting and Close Logic

- **Workflow step:** 4.1a only
- **Date:** 2026-12-15
- **Authority:** `.agent/todos/20261209/20261209-todo-6-wave4-persistence-recovery.md`, Task 3 only
- **Related decision:** `.kilo/plans/20261215-wave4-persistence-recovery.md`, decision D3
- **Status:** normative implementation specification; no implementation, container gate, runtime verification, TODO edit, or commit is performed by this document

## 1. Scope and technical baseline

Task 3 adds a boot-cached, SQLite-persisted exit-behavior setting and native-window close handling for its four options. The default is **Notify before close**. Settings-tab controls are deliberately deferred to Wave 5; in this task every persisted option must work when loaded at boot, and the default must be functional and materialized in storage.

| Concern | Fixed baseline |
|---|---|
| Application | TempusDeck, native Windows desktop; no web frontend |
| Language | Rust 1.99.1, edition 2021 |
| GUI | `eframe`/`egui` 0.31.1, immediate mode; root native viewport close commands |
| Persistence | Existing SQLite `settings` table and `SettingsRepository`; key `exit.behavior`; no schema or SQL change |
| TypeScript/CSS/routing/network API | Not applicable |
| State/rendering | `AppState` owns an egui-free settings store; the shell owns close/dialog session state; thin egui modal renderer |
| Timer mutations | Existing per-id `TabAction::Apply` through the single `ActionDrain`; no bulk transition path |
| Styling | Existing egui Body/Button styles, default theme, and `src/app/style.rs` constants only |
| Validation | Egui-free tests and the container gate after implementation; Windows GUI/process behavior is operator-validated |

The following existing behavior remains binding:

- Timer state and events persist through `TimerRepository::apply_transition`; elapsed time is recomputed from persisted timestamps on reopen.
- The shell has one post-render `ActionDrain` and exactly two post-drain repaint sites: accepted-change immediate repaint, then RUNNING-only 250 ms cadence.
- `ActionDrain` gives every Apply its own drain-time `now_unix()`, persisted transition, canonical reload, info-window synchronization, and accepted-change classification.
- Task 2's actual clean exit remains `eframe::App::on_exit`: unconditionally clear the checkpoint first, then attempt the cached window-geometry write. There is no second checkpoint-clear site.
- Window geometry, launch sizing, stable card ordering, info-window sessions, History Remove/Restore, crash recovery, existing debounce windows, and the Settings placeholder remain unchanged except for the expressly added exit-dialog gates and shell wiring.

### Out of scope

- Settings-tab controls, a settings editor, a portable settings file, or precedence involving a portable file; all are Wave 5 work.
- New setting keys, an enable/disable boolean, schema migrations, `SCHEMA_VERSION` changes, SQL changes, new dependencies, or a `settings/` module.
- System-tray close, Windows shutdown/logoff interception, forced-process termination handling, multi-instance coordination, or a native OS confirmation dialog.
- Pausing/stopping timers at times other than an accepted native close request; ordinary Running Pause all, crash recovery, tab switching, and app boot do not apply this setting.
- Pausing or stopping already-Paused timers for either automatic option. Option 4 targets RUNNING timers only even though the domain also permits Stop from Paused.
- Tasks 1, 2, and 4 implementation planning or implementation.

## 2. Fixed design decisions

1. **Persistence ownership:** `AppState` privately owns a new egui-free `ExitBehaviorStore`, following the `WindowGeometryStore`/`CheckpointStore` adapter precedent. The shell never owns or calls `SettingsRepository` directly.
2. **Default materialization:** one boot `get` reads `exit.behavior`. A missing or noncanonical value selects `Notify` and is replaced with the canonical row value `notify` during store construction. A valid stored value wins and causes no write. This makes the default persisted without waiting for Wave 5 UI.
3. **Boot exposure:** preserve `TempusDeckApp::with_state(creation_context, app_state)` at two arguments. Read the cached behavior from `AppState` immediately before moving the state, exactly like crash-recovery staleness, and store the `Copy` enum in the shell. No constructor parameter or per-frame repository read is added.
4. **Request-time decision:** a pure egui-free directive maps `(ExitBehavior, has_running_timers)` to close directly, show confirmation, pause RUNNING timers and close, or stop RUNNING timers and close. Zero RUNNING timers always closes directly for every option.
5. **Native close protocol:** use the pinned egui 0.31.1 pattern: inspect `ctx.input(|input| input.viewport().close_requested())`, send `ViewportCommand::CancelClose` only for an intercepted request, and later send `ViewportCommand::Close` only after confirmation or after automatic actions have drained.
6. **Action-before-exit ordering:** options 3/4 capture RUNNING ids and append existing Apply actions before the single drain. The deferred Close command is sent only after that drain and the existing post-drain scheduling/repaint code. Actual shutdown subsequently runs the unchanged `on_exit` clear-then-geometry sequence.
7. **Automatic close:** options 3/4 require exactly one user close request. Their actions are attempted synchronously through the drain and close proceeds automatically; no dialog, second title-bar click, confirmation, or additional user action is required.
8. **Confirmation ownership:** the shell owns a reusable `ExitConfirmDialogState`. Open/focus/confirm grants are one-shot per closed-to-open transition; after cancellation a later native close request may open the dialog again.
9. **RUNNING-only batch reuse:** options 3/4 copy only `AppState::running_timers()` ids in ascending persisted-creation slice order and enqueue existing Apply(Pause) or Apply(Stop). No new TabAction, bulk repository method, bulk transaction, shared timestamp, or per-timer debounce marking is added.
10. **Best-effort existing drain semantics:** a stale/failed Apply keeps the existing per-action rollback, defensive reload, and continue behavior. The entire queue is processed and close still proceeds; Task 3 adds no all-or-nothing transaction or new error surface.
11. **Two dialog-button gates:** the exit modal's `Close` and `Cancel` buttons have independent global 300 ms gates. This is an intentional Task 3 requirement; Escape/backdrop dismissal remains un-debounced. Neither gate is shared with any existing gate.
12. **No UI scope expansion:** the only new visible UI is the native-close confirmation Modal. The Settings tab remains the existing placeholder.

## 3. Component and module contracts

### 3.1 New and changed production/test files

| File | Required responsibility |
|---|---|
| `src/app/exit_behavior.rs` **new** | Egui-free `ExitBehavior`, pure close directive, and `ExitBehaviorStore` owning `SettingsRepository`; canonical codec, default, one boot read, default repair/persistence, cached value. No eframe/egui import or clock access. |
| `src/app/exit_behavior_tests.rs` **new** | `#[path]` codec/default/directive/store tests using real in-memory SQLite. |
| `src/app/app_state/exit_behavior.rs` **new** | Private `impl AppState` child exposing only the crate-visible cached behavior accessor. No repository exposure. |
| `src/app/app_state.rs` | Add the private store field from `AppStateSources`, declare the private child, and preserve every existing timer/geometry/checkpoint behavior. Add no close logic or test declarations here. |
| `src/app/app_state_sources.rs` | Add `exit_behavior_store: ExitBehaviorStore` to the boot DTO. No logic. |
| `src/main.rs` | Open a second, independent settings SQLite connection/repository for the exit store, construct it once before `AppState::new`, and pass it through `AppStateSources`. Preserve two-argument shell construction and all geometry/checkpoint boot behavior. |
| `src/app/exit_confirm_dialog_state.rs` **new** | Egui-free shell-session open/closed state, one-shot Cancel focus per opening, one-shot Close confirmation grant, and dismissal. No timer, repository, egui, native-frame, or behavior-storage dependency. |
| `src/app/exit_confirm_dialog_state_tests.rs` **new** | `#[path]` open/focus/confirm/dismiss/reopen tests without an egui context. |
| `src/app/exit_confirm_dialog.rs` **new** | Thin real `egui::Modal` renderer with exact text/buttons, independent gates, focus, dismissal precedence, and a boolean Close-confirmed result. It sends no viewport command and mutates no timer/repository. |
| `src/app/tempus_deck_app/exit.rs` **new** | Private shell child for native close interception, RUNNING-id Apply queueing, exit-modal presentation, and post-drain authorized Close. Child access keeps shell fields private and the parent below the file cap. |
| `src/app/tempus_deck_app.rs` | Own the copied behavior, dialog state, and two close flags; initialize them in `with_state`; insert close interception, modal rendering, and final deferred-close calls at the R13 positions. Preserve existing drain, scheduler, repaint, and `on_exit` bodies. |
| `src/app/debounce.rs` | Add two independent global 300 ms exit-Close and exit-Cancel gates using the existing injected `Instant` clock. No new `DebounceAction` or sentinel timer id. |
| `src/app/debounce_exit_tests.rs` **new** | Separate `#[path]` boundary and full cross-independence tests; existing debounce test files stay unchanged. |
| `src/app/style.rs` | Add only `EXIT_CONFIRM_DIALOG_SPACING = 8.0`. Existing visual/sizing values stay frozen. |
| `src/app/mod.rs` | Privately declare the new modules; publicly re-export only boot-required `ExitBehaviorStore`. Do not expose the enum, directive, dialog, shell child, or debounce internals from `app/`. |
| `src/app/action_drain.rs` | No production dispatcher change. Declare only the new exit drain integration test module. |
| `src/app/action_drain_exit_tests.rs` **new** | Egui-free real-SQLite Stop-all and stale-continuation integration tests, reusing the existing Pause-all local fixtures. |
| `src/app/app_state_test_helpers.rs` | Build a default in-memory exit store on a settings connection separate from the geometry store; add the new DTO field. |
| `src/app/action_drain_history_tests.rs`, `action_drain_pause_all_test_helpers.rs`, `action_drain_repaint_test_helpers.rs` | Add equivalent separate in-memory exit-store fixture construction and the new DTO field only; preserve existing tests and fixture behavior. |
| `src/app/tabs.rs`, `pause_all_button.rs`, `crash_recovery_dialog*.rs`, `tempus_deck_app/recovery.rs`, domain and persistence production files | No production change. Reuse their existing behavior. |

### 3.2 `ExitBehavior` and pure directive contract

`ExitBehavior` is `Clone + Copy + Debug + PartialEq + Eq`, crate-visible inside the private module, and has exactly:

| Rust variant | Canonical persisted text | Brief meaning |
|---|---|---|
| `Close` | `close` | Do nothing; close directly |
| `Notify` | `notify` | Notify before close; default |
| `PauseAll` | `pause_all` | Pause all RUNNING timers, then close |
| `StopAll` | `stop_all` | Stop all RUNNING timers, then close |

`Default` returns `Notify`. Private or crate-visible codec helpers provide exact `parse(&str) -> Option<ExitBehavior>` and `as_str(self) -> &'static str`; parsing performs no trimming or case folding.

The egui-free `ExitDirective` has exactly `CloseDirectly`, `ShowConfirmation`, `PauseRunningAndClose`, and `StopRunningAndClose`. `ExitBehavior::close_directive(self, has_running_timers: bool)` returns `CloseDirectly` for every behavior when the bool is false; otherwise it returns the directive named by the behavior. This pure function is the only option/running decision table used by the shell.

### 3.3 `ExitBehaviorStore` contract

Private fields are exactly the owned `SettingsRepository` and cached `ExitBehavior`. The nonvisual key constant lives in this module:

```text
EXIT_BEHAVIOR_KEY = "exit.behavior"
```

| Operation | Visibility | Contract |
|---|---|---|
| `new(repository) -> Result<Self, StorageError>` | `pub` | Exactly one boot `get`. Parse a present canonical value; valid values are retained without a write. Missing/malformed selects `Notify` and performs one canonical `notify` upsert through `save`. Propagate get/write storage failures. |
| `behavior(&self) -> ExitBehavior` | `pub(crate)` | Return the cached `Copy` value; never query SQLite. |
| `save(&mut self, behavior) -> Result<(), StorageError>` | `pub(crate)` | One repository `set(EXIT_BEHAVIOR_KEY, behavior.as_str())`; update the cached value only after success. Used by boot default materialization and available as the single mutation primitive for later Wave 5 wiring. No Task 3 UI calls it. |

`AppState::exit_behavior(&self) -> ExitBehavior` in `app_state/exit_behavior.rs` is `pub(crate)` and delegates only to the cached store accessor. `with_state` copies that value before moving `AppState`. No AppState setter or repository accessor is added in this task.

### 3.4 Dialog state and renderer contracts

`ExitConfirmDialogState` derives/implements a closed `Default` with private open/focus fields only:

- `open(&mut self) -> bool`: if already open, return false without rearming focus; otherwise open, arm one Cancel-focus request, and return true.
- `is_open(&self) -> bool`.
- `take_cancel_focus_request(&mut self) -> bool`: true once per closed-to-open transition, then false until a dismiss followed by a new open.
- `confirm_close(&mut self) -> bool`: if open, close, clear pending focus, and return true once; if closed, return false.
- `dismiss(&mut self)`: close and clear pending focus without granting Close.

This is not a once-per-process state: only its focus and confirmation grants are one-shot per opening. A later user close request after cancellation may reopen it.

`ExitConfirmDialogView<'a>` contains exactly `state: &'a mut ExitConfirmDialogState` and `debounce: &'a mut DebounceClock`. Its `show(&mut self, ctx) -> bool` returns true only when an enabled Close click produces a true `confirm_close()` grant. It receives no `AppState`, RUNNING slice, action queue, repository, native frame, wall clock, or close flags. The shell translates a true result into `close_after_drain = true`; the renderer never sends `ViewportCommand::Close` itself.

### 3.5 Shell close fields and invariant

`TempusDeckApp` privately adds:

- `exit_behavior: ExitBehavior`, copied once in `with_state`;
- `exit_confirm_dialog: ExitConfirmDialogState`, initially closed;
- `allowed_to_close: bool`, initially false;
- `close_after_drain: bool`, initially false.

`allowed_to_close` is the official egui confirm-exit guard: when true, a resulting native close request is not cancelled. `close_after_drain` means an intercepted/confirmed close must send one programmatic Close only at R13 step 10. It is set for an automatic pause/stop request or a granted dialog Close, never for direct native close or cancellation. The final deferred-close method sets `allowed_to_close = true`, resets `close_after_drain = false`, then sends `ViewportCommand::Close`.

## 4. Normative requirements

### R1 — Exact enum, codec, and default

- Implement exactly the four variants and persisted strings in §3.2. `Notify`/`notify` is the sole default; there is no separate enabled flag.
- `as_str` is canonical and stable: `close`, `notify`, `pause_all`, `stop_all`.
- `parse` accepts exactly those four lowercase strings. Empty text, unknown text, uppercase/mixed-case variants, surrounding whitespace, and other noncanonical values return `None`.
- Keep the enum, directive, key, codec, and store egui-free in `src/app/exit_behavior.rs`. Do not place them in domain, persistence SQL, the Settings tab, or the future `settings/` module.

### R2 — Boot storage precedence, persistence, and cache

- Store construction performs exactly one `SettingsRepository::get("exit.behavior")`.
- A valid row takes precedence over the default and is not rewritten at boot.
- A missing row selects `Notify` and inserts `exit.behavior = notify` before the window opens.
- A malformed/noncanonical row is not a boot decode failure: it selects `Notify` and its value is replaced by canonical `notify` before the window opens.
- A SQLite get failure or a failure while materializing/repairing the default propagates through existing `BootError::Storage`; boot fails to stderr/non-zero without a window. Malformed text itself is not treated as a SQLite failure.
- Every later behavior read is from memory. Mutating the repository after construction cannot change the cached value until a successful `save` or a new process/store construction. Frames and close requests perform zero setting reads/writes.
- Reuse the existing settings table/repository upsert unchanged. No schema, SQL statement, settings-file, or migration work is permitted.

### R3 — Boot chain and AppState-to-shell handoff

Amend the boot chain to:

```text
data dir → database path → timer connection/repository
→ settings connection/repository → WindowGeometryStore boot read
→ second settings connection/repository → ExitBehaviorStore boot get/default materialization
→ checkpoint connection/repository → CheckpointStore boot load
→ machine timezone → AppStateSources → AppState::new
→ viewport/run_native
```

- Use an independent second `SettingsRepository` connection because the first is consumed by `WindowGeometryStore`. Do not refactor either store to share a connection.
- Add `ExitBehaviorStore` to `AppStateSources` and the private `AppState` field; `AppState::new` performs no additional setting read.
- Re-export only `ExitBehaviorStore` for `main.rs`. Keep `ExitBehavior`, the directive, dialog modules, and shell child private to `app/`.
- `TempusDeckApp::with_state` remains `(creation_context, app_state)`. Read `app_state.exit_behavior()` before the move, alongside the existing cached crash-staleness read, and copy it into `exit_behavior`.
- No per-frame DB access and no third constructor argument are permitted.

### R4 — Exact close decision matrix

At each native close request, evaluate the pure directive using the request-time in-memory RUNNING slice:

| Stored behavior | At least one RUNNING timer | Zero RUNNING timers |
|---|---|---|
| `Close` | Native close proceeds directly; no interception/dialog/actions | Same direct close |
| `Notify` | Cancel this native close and open the confirmation Modal | Native close proceeds directly; no Modal |
| `PauseAll` | Cancel, queue Apply(Pause) for request-time RUNNING ids, then close after drain | Native close proceeds directly; empty batch is not queued |
| `StopAll` | Cancel, queue Apply(Stop) for request-time RUNNING ids, then close after drain | Native close proceeds directly; empty batch is not queued |

- Paused-only, stopped-only, and empty sessions all count as zero RUNNING and close directly for every option.
- The decision uses `running_timers()`/`has_running_timers()` in memory, never the merged active list and never a database query.
- The setting applies only to the native close path. Boot, crash recovery, ordinary tab actions, and Running Pause all never invoke this directive.

### R5 — Native close interception and authorization

- Read close requests with exactly `ctx.input(|input| input.viewport().close_requested())` in the shell's close child.
- If `allowed_to_close` is true, do nothing and allow native close. Otherwise apply R4.
- For `ShowConfirmation`, `PauseRunningAndClose`, and `StopRunningAndClose`, send `egui::ViewportCommand::CancelClose` exactly once for that intercepted request.
- For `CloseDirectly`, send neither CancelClose nor a programmatic Close; the original native request proceeds.
- A repeated native close while the Notify dialog is already open is cancelled again but `open()` is idempotent: no stacked Modal, reset focus, duplicate state, or queued action results.
- Automatic options set `close_after_drain` when their ids are queued. Dialog confirmation sets it only on the one-shot grant. Cancellation never sets it.
- The final deferred-close method first sets `allowed_to_close = true`, clears `close_after_drain`, and sends one `egui::ViewportCommand::Close`. This prevents the programmatic close from being cancelled by the same interception logic.

### R6 — Real confirmation Modal, exact content, and style token

Use exactly:

```text
egui::Modal::new(egui::Id::new("exit_confirm_close")).show(ctx, ...)
```

Use its default centered foreground area, popup frame, and input-blocking backdrop. Do not substitute `egui::Window`, `.open(...)`, a titlebar/close icon, custom `Area`, custom backdrop color, native viewport/`ViewportBuilder`, or fixed modal width/height.

Content order is fixed:

1. Body label: `Timers are still running.`
2. Body label: `Close TempusDeck?`
3. `ui.add_space(style::EXIT_CONFIRM_DIALOG_SPACING)`.
4. One `horizontal_wrapped` row: full-word `Close` first, then full-word `Cancel`.

Add exactly one visual constant:

```text
EXIT_CONFIRM_DIALOG_SPACING: f32 = 8.0
```

Use existing Body/Button styles and default fonts/colors/theme. Add no title, timer count/list/names, timestamp, icon, checkbox, close icon, error row, loading state, extra button, fixed button width, or additional style token. Main-window sizing and geometry constants do not change.

### R7 — Close confirmation is deferred and does not mutate timers

- Render Close through `allow_exit_close()` → `ui.add_enabled(...)`; on an accepted click call `mark_exit_close_used()` before `confirm_close()`.
- Only a true one-shot `confirm_close()` makes `ExitConfirmDialogView::show` return true. The shell then sets `close_after_drain = true`.
- Confirmation queues no Apply/Create/History action, invokes no domain mutation or repository operation, and does not call `on_exit` or send Close inside the renderer.
- R13's final step sends Close after the ordinary drain. RUNNING timers remain RUNNING with no new lifecycle event; Paused/Stopped timers are likewise unchanged.
- Reopening continues from persisted timestamps after this clean close. No crash-recovery prompt is caused by an accepted clean close because R14's existing clear still runs.

### R8 — Cancel, dismissal precedence, focus, and accessibility

- Resolve intent in this precedence: Close first; otherwise Cancel; otherwise `ModalResponse::should_close()` dismissal.
- Cancel follows its independent gate, calls `dismiss()`, returns no Close confirmation, queues no action, and leaves `allowed_to_close`/`close_after_drain` false. The app and all timers remain open/unchanged.
- `should_close()` owns Escape while topmost and backdrop click. Do not separately consume Escape or implement outside-hit testing. Escape/backdrop dismiss without a debounce mark, Close grant, timer mutation, or native close.
- On every closed-to-open transition, request focus exactly once on **Cancel** through `take_cancel_focus_request()`; never request focus every frame or rearm it on a repeated close request while open.
- Both choices remain standard keyboard-focusable egui buttons with Tab navigation and Enter/Space activation. Their full-word visible labels are their accessible names; no icon-only or tooltip-only naming is added.
- The backdrop blocks background tabs/cards/buttons/info windows. Cancellation preserves existing info-window sessions, selected tab, drafts, and timer state.

### R9 — Independent exit-dialog debounce gates

Add two optional-`Instant` global gates beside all existing gates:

- `exit_close_last_used`, with `allow_exit_close` / `mark_exit_close_used`;
- `exit_cancel_last_used`, with `allow_exit_cancel` / `mark_exit_cancel_used`.

- Initialize both to `None` in production and test constructors; reuse private `BUTTON_DEBOUNCE_MS = 300`, `DEBOUNCE_WINDOW`, and the injected `Instant` function.
- Close and Cancel each follow allow → `ui.add_enabled` → mark matching gate → confirm/dismiss. The explicit debouncing of Cancel is intentional for Task 3; only Escape/backdrop bypass button gates.
- Neither gate uses a timer-keyed `DebounceAction`, a sentinel timer id, Running Pause-all, crash-dialog, or History-dialog gate.
- Marking either new gate must leave the other and every pre-existing global/timer-keyed gate independent in both directions. Closed dialog state is the second line of defense against duplicate confirmation/cancellation.
- Automatic pause/stop-on-close has no dialog click and therefore marks neither these gates nor Running Pause-all/per-timer Transition gates.

### R10 — Pause-all-on-close reuses per-id Apply(Pause)

On a `PauseRunningAndClose` request:

1. Cancel the native close and set `close_after_drain = true`.
2. Copy ids from the request-time `running_timers()` slice in slice order, which is ascending persisted creation id, not visual newest-first order.
3. Append exactly one existing `TabAction::Apply { timer_id, action: TimerAction::Pause }` per copied id.
4. Continue to R13's single drain and send Close automatically afterward.

- Only RUNNING timers are targeted. Already-Paused and Stopped timers receive no action/event; no Resume is introduced.
- Use no new TabAction, bulk AppState/repository method, bulk transaction, shared timestamp, or per-timer debounce marking.
- Existing drain behavior supplies one drain-time clock read, persisted Pause event, canonical reload, info-window synchronization, and accepted-change classification per accepted Apply.
- No confirmation appears and no second user close is required, including when all pauses succeed and no RUNNING timers remain.

### R11 — Stop-all-on-close reuses per-id Apply(Stop)

On a `StopRunningAndClose` request, follow the same capture/order/drain/deferred-close sequence as R10 but enqueue `TimerAction::Stop` for each request-time RUNNING id.

- Only RUNNING timers are targeted. Already-Paused timers deliberately remain Paused and receive no Stopped event; existing Stopped History rows remain unchanged.
- Each accepted Stop uses its own existing drain timestamp, persisted Stopped event, reload, and info-window synchronization. Active/History ordering remains the existing reload-derived ordering.
- Use no new TabAction, bulk path, all-or-nothing transaction, shared timestamp, dialog, or additional close request. Close proceeds automatically after the complete batch drains.

### R12 — Stale/failure behavior is rollback-and-continue, then close

- If an id becomes Paused/Stopped/unknown before its Apply turn, retain the existing domain/repository rejection, rollback of only that timer's transaction, one defensive reload, info-window synchronization, false classification for that rejected action, and continuation with later actions.
- A storage/domain failure does not cancel the native close a second time, reopen confirmation, add a retry loop, or keep the app open waiting for input. After the queue is exhausted, R13 sends Close as authorized.
- Successful actions before/after a failure remain committed; there is no batch rollback. Accepted actions still OR into the existing `repaint_required` result without short-circuiting.
- Task 3 adds no inline/modal error, toast, logger, or new timer error surface for this best-effort close batch. Existing `on_exit` checkpoint/geometry stderr behavior remains unchanged.

### R13 — Exact shell order and post-drain Close

The parent update order becomes:

1. Existing one-shot sizing and in-memory geometry capture.
2. Create the frame action vector and handle native close interception. Automatic options append their Apply batch here; Notify may open its dialog here.
3. Existing one display `now_unix()`.
4. Central tabs/cards, open info windows, existing History restore modal when open, then existing crash-recovery modal when open.
5. Exit confirmation Modal, only while its state is open; it is the last Modal and therefore topmost for this close decision.
6. The single existing `ActionDrain`, returning `repaint_required`. Every R10/R11 action is fully processed here before any programmatic Close is sent.
7. Existing post-drain checkpoint scheduling with the same frame `now`, still skipped only while the crash prompt is open.
8. Existing guarded immediate `ctx.request_repaint()` iff the drain returned true.
9. Existing RUNNING-only 250 ms repaint request.
10. If `close_after_drain` is true, authorize and send one `ViewportCommand::Close` as specified in R5.
11. On resulting actual clean shutdown, existing `on_exit` clears the checkpoint first and then attempts the geometry write. Never call `on_exit` manually.

The close Modal appears in the close-request frame without an opening drain action or new repaint request. Options 3/4 apply and close in the same update/drain cycle; they do not wait for a repaint or another user action.

### R14 — Crash-checkpoint and geometry preservation boundary

- The sole production checkpoint clear remains `tempus_deck_app/recovery.rs::clear_checkpoint_on_exit`, called by `on_exit` before the existing geometry save. Add no clear/save in the close interceptor, dialog renderer, dialog state, `ExitBehaviorStore`, or `Drop`.
- Every accepted clean close—direct, no-RUNNING, Notify-confirmed, Pause-all, or Stop-all—must reach that same `on_exit` sequence. A cancelled Notify request does not reach it and therefore clears/writes nothing.
- R10/R11 transition commits and reloads happen before the deferred Close command, hence before checkpoint clear and geometry persistence. Successful Pause-all/Stop-all leaves no RUNNING timers, so ordinary post-drain checkpoint scheduling writes no new marker; `on_exit` still clears unconditionally.
- If rejected/failed close actions leave RUNNING timers, the accepted clean close still reaches `on_exit` and clears the checkpoint. Those timers reopen from their persisted state without a crash prompt; no all-or-nothing claim is made.
- While only the exit confirmation is open, normal checkpoint scheduling continues after each drain. While the crash prompt is also open, its existing skip rule still wins. Escape/Cancel/backdrop do not synthesize a crash or a clean-exit clear.
- Geometry capture remains at the start of the close frame and the one existing cached-geometry write remains after checkpoint clear. No auto-resize or extra geometry write is introduced.

### R15 — Repaint, DB-access, clock, and performance budget

- Preserve exactly the two existing post-drain repaint call sites and their order. Close interception, dialog state/renderer, the store, and deferred-close logic add no repaint call site, timer, thread, sleep, or unconditional cadence.
- Accepted close-time Applies retain the existing immediate-repaint classification even though Close is queued afterward. Notify/Cancel/Escape/backdrop add no accepted-change classification. No special close-only repaint predicate is allowed.
- Production setting DB access is limited to one boot `get` plus at most one boot default/repair `set`; a later explicit `save` is a setting-change boundary, never a frame/close read. Timer DB access remains the existing per-Apply transition/reload path and existing `on_exit` writes.
- Clock discipline remains one display `now_unix()` per frame plus one per drained Create/Apply. Close detection, id capture, dialog actions, and store operations add no wall-clock read; debounce retains its sanctioned injected `Instant` exception.
- Ordinary frames add only O(1) close-flag/input checks and no id allocation. Id capture is O(R) only for an intercepted Pause-all/Stop-all request with RUNNING timers. The Modal renders fixed O(1) content.
- No busy-loop is introduced: an empty follow-up frame with no RUNNING timers and no close request queues no action and requests no repaint.

### R16 — Navigation, Modal stacking, responsive layout, and native behavior

- Initial tab and selected tab remain unchanged; the exit dialog neither changes nor persists navigation. No tab/route API changes are introduced.
- Render the exit Modal after the crash Modal and before the drain. If History Restore or crash recovery is already open, exit confirmation is topmost; cancelling it returns to the still-open existing Modal. Options 3/4 close without requiring those unrelated modals to be resolved.
- Default Modal sizing centers the short content; Body text and the wrapping button row handle constrained width. Add no web breakpoints, CSS, fixed button widths, or native auto-resize.
- Opening/cancelling/confirming the dialog does not call `fit_window_to_content`, send size commands, alter minima, select a tab, or close/mutate info windows. Accepted close-time Apply actions retain only their ordinary info-snapshot synchronization.
- Forced task termination is not an intercepted clean close and receives no Task 3 action or checkpoint clear. Windows logoff/system-shutdown hooks remain out of scope.

### R17 — Errors, loading, data presentation, and API boundaries

- Boot connection/schema/get/default-materialization failures remain fatal through `BootError::Storage`; valid noncanonical text alone follows R2 repair rather than crashing.
- Close-time transition failures use only R12's existing drain behavior. Checkpoint clear and geometry save retain their exact existing stderr messages and shutdown-continuing behavior.
- There is no remote endpoint, async request, loading spinner, progress state, settings synchronization, or network integration.
- The dialog deliberately uses fixed text without a timer count/list or time formatting. Do not add pluralization, elapsed values, rate/cost data, local-time conversion, or error details to it.

### R18 — Privacy, file limits, and implementation boundaries

- Keep `ExitBehaviorStore` privately AppState-owned and egui-free; shell fields and store fields stay private. Only the boot-required store type is re-exported. No renderer accesses a repository or domain mutation directly.
- Put native-close orchestration in private `tempus_deck_app/exit.rs`; put the AppState accessor in private `app_state/exit_behavior.rs`. Keep `TempusDeckApp::with_state` at two arguments.
- Every touched/new `src/` file is at most 200 lines; every function/test body is at most 50 lines; nesting follows max-depth; single-section conditions and parameter objects are mandatory; members stay private by default.
- The current 193-line `app_state.rs` receives only the module/import/field/source-initialization additions and stays ≤200. The 185-line `action_drain.rs` receives only the test-module declaration and stays ≤200. `tempus_deck_app.rs` and `debounce.rs` stay ≤200 after wiring/gates/test declarations.
- Existing `debounce_tests.rs` and `debounce_crash_recovery_tests.rs` remain unchanged; new gate tests use `debounce_exit_tests.rs`. Existing Pause-all tests remain unchanged; new Stop-all drain coverage uses the separate exit test module and existing local helpers.
- Do not solve caps by compressing unrelated code, deleting tests/comments, widening visibility, or inventing another architecture. If the specified boundaries cannot fit, STOP and return to the planner.
- No commented-out code, dependency change, unrelated refactor, Settings UI, portable file, or Task 1/2/4 implementation is permitted.

### R19 — Required enum/directive/store tests

Add `exit_behavior_tests.rs` via `#[cfg(test)] #[path]` from `exit_behavior.rs`, using real in-memory `SettingsRepository`/SQLite and small shared fixtures. Cover at least:

1. **`default_and_codec_are_exact`** — default is Notify; every variant serializes to and parses from its exact canonical string.
2. **`parse_rejects_noncanonical_values`** — empty, unknown, mixed-case, and surrounding-whitespace values return None.
3. **`close_directive_covers_running_and_no_running_matrix`** — all four running outcomes and all four zero-RUNNING direct-close outcomes match R4 exactly.
4. **`missing_row_persists_notify_and_survives_reconstruction`** — construction returns Notify, writes one `exit.behavior = notify` row, and reconstruction restores Notify.
5. **`malformed_row_falls_back_and_rewrites_notify`** — seed a noncanonical value, construct, assert cached Notify and canonical persisted `notify` after reconstruction.
6. **`every_option_save_reconstruct_round_trip`** — for each variant, `save` persists the exact text and reconstruction returns the same variant; a later save replaces the single row/value.
7. **`behavior_is_cached_after_boot_read`** — after construction, mutate the repository directly and prove the existing cached behavior is unchanged while a reconstructed store observes the new persisted value.

Tests in the child module may access parent-private repository/key/codec details, following the WindowGeometryStore precedent. Keep every test/helper ≤50 lines and the file ≤200 lines. These tests prove logic/storage, not native close delivery.

### R20 — Required dialog, debounce, drain, and regression tests

Add `exit_confirm_dialog_state_tests.rs` through the state module's `#[path]` pattern:

1. Default starts closed, grants no Close, and requests no focus.
2. First open succeeds and arms exactly one Cancel focus; repeated open while open returns false and does not rearm.
3. Close confirmation closes, clears focus, and grants exactly once; later confirmation returns false.
4. Cancel/dismiss closes without a Close grant and clears pending focus.
5. After dismissal, a new open succeeds and produces exactly one new Cancel-focus request, proving reusable-per-open rather than once-per-process behavior.

Add `debounce_exit_tests.rs` as another `#[cfg(test)] #[path]` child of `debounce.rs`, reusing the local fake-`Instant` fixture pattern:

6. Exit-Close is closed at 299 ms and open at 300 ms.
7. Exit-Cancel has the same exact boundary independently.
8. Both new gates are independent of each other and every existing global/timer-keyed gate in both directions, including creation, History prompt/confirm, Running Pause-all, both crash gates, Transition, OpenInfo, SaveDetails, and RemoveHistoryTimer. Use marker arrays/helpers to respect line limits.

Add `action_drain_exit_tests.rs` via `#[path]` from `action_drain.rs`, reusing `pause_all_test_helpers`:

9. **`stop_all_batch_stops_only_running_and_persists_each_stop`** — mixed RUNNING/Paused/Stopped fixtures; queue Stop only for `running_ids`; every formerly RUNNING timer gains exactly one Stopped event, pre-Paused/pre-Stopped event lists remain unchanged, and accepted changes return true.
10. **`stale_stop_batch_rolls_back_and_continues`** — include a duplicate/stale Stop amid valid Stops; valid timers still stop exactly once, no duplicate event appears, the drain returns true for accepted work, and later actions execute.

Renderer files stay untested by design. Static verification and operator checks cover exact egui composition, native commands, focus delivery, and real keyboard/backdrop behavior.

Keep all existing tests passing, especially `action_drain_pause_all_tests.rs`, `action_drain_repaint_tests.rs`, checkpoint/recovery, reopen-recompute, History, info-window, geometry, ordering, ticking, domain, and persistence suites. Update only fixture construction required by `AppStateSources.exit_behavior_store`; fixtures create a default store and no test starts performing close behavior as an AppState constructor side effect.

### R21 — Required implementation gate

After later `src/` implementation, call `alpine-vm_vm_status`, then run exactly:

```text
docker compose -f /multi-time-counter/docker-compose.yml run --rm rust sh scripts/dev-checks.sh
```

Required result: exit code 0 and `ALL CHECKS PASSED` for fmt-check, locked check, all existing/new tests, and clippy. Host Cargo is prohibited. No gate is run during this 4.1a specification step, and container success is never Windows GUI/native-close/process evidence.

### R22 — Documentation and scope boundaries

During Task 3's later documentation step:

- `.agent/project-info/architecture.md`: document the boot-cached `exit.behavior` store and default repair, exact four-option matrix, RUNNING-only per-id batches, CancelClose/post-drain Close sequence, and the unchanged `on_exit` checkpoint-clear-then-geometry boundary in Module Map/Data Flow/Working Notes as appropriate.
- `docs/egui-ui-conventions.md`: add an exit-behavior section with the exact Modal id/text/buttons/focus/dismissal/two gates/style token and R13 shell order; update affected contents/debounce/test references without weakening §6's two-site repaint rule or §14 crash semantics.
- `.agent/project-structure.md`: list every new store/dialog/test/child module and changed boot/AppState/shell responsibilities accurately.

Do not add Settings-tab controls, portable settings, another checkpoint clear, a bulk timer transition, new dependencies, another TODO, TODO status edits, or Task 1/2/4 implementation work. Task 4 may consolidate later wave documentation/tests but does not replace Task 3's required exit-flow documentation.

## 5. Verification matrix

The 4.5a verifier must record PASS/FAIL with file/line or test-log evidence for every row. GUI/native-process-only claims remain operator evidence and must not be inferred from compilation or egui-free tests.

| ID | Requirement | Acceptance evidence |
|---|---|---|
| V1 | R1 | Exact four enum variants/strings/default and strict parser exist in an egui-free private app module; no enabled flag or extra option exists. |
| V2 | R2 | One boot get implements valid-row precedence; missing/malformed rows become canonical persisted `notify`; valid rows are not rewritten; storage failures remain fatal. |
| V3 | R2, R19 | Save/reconstruction round trips cover all four values; cached-read isolation and missing/malformed tests pass; no frame/close setting DB access exists. |
| V4 | R3 | Boot uses a second settings connection/store in the pinned order; AppState owns it privately; `with_state` copies the cached value and remains two-argument. |
| V5 | R4, R19 | Pure decision tests prove the complete four-by-two matrix, including direct close for paused-only/zero RUNNING under every option. |
| V6 | R5 | CloseRequested/CancelClose/authorized programmatic Close are wired exactly; direct paths send neither command; repeated prompts cannot stack or duplicate batches. |
| V7 | R6 | Real default Modal uses id `exit_confirm_close`, exact two labels and Close-then-Cancel row, and no forbidden substitute/extra content. |
| V8 | R6, R16 | Exactly `EXIT_CONFIRM_DIALOG_SPACING = 8.0` is added; existing style/sizing/theme/navigation behavior remains unchanged. |
| V9 | R7 | Close button mark/one-shot grant/deferred flag path queues no timer action and sends no renderer-native command; timers remain unchanged. |
| V10 | R8, R20 | Close > Cancel > `should_close()` precedence, safe Cancel focus, reopen semantics, keyboard names, and no-mutation dismissal are present; state tests pass. |
| V11 | R9, R20 | Both new independent global gates use 300 ms with no sentinel/new DebounceAction; boundary and full cross-independence tests pass; automatic batches mark no gate. |
| V12 | R10 | Pause-all close captures request-time RUNNING ids in ascending slice order and queues only existing Apply(Pause), then auto-closes without a second request. |
| V13 | R11, R20 | Stop-all close queues only existing Apply(Stop) for RUNNING ids; paused/stopped timers are untouched; new drain integration tests pass. |
| V14 | R12, R20 | Stale/failed actions roll back individually, defensively reload, continue, OR accepted repaint flags, and still proceed to close; no batch rollback/error UI exists. |
| V15 | R13 | The exact update order places Apply drain before the sole deferred Close; automatic close waits for no repaint/user action; no manual `on_exit` call exists. |
| V16 | R14 | Every accepted clean close reaches unchanged `on_exit` clear-before-geometry; cancellation reaches neither write; no second production checkpoint clear exists. |
| V17 | R14–R16 | Successful automatic actions commit before clean-exit writes; no-running scheduling and crash-prompt skip behavior remain correct; forced termination receives no clean-exit behavior. |
| V18 | R15 | Exactly two existing repaint sites remain; no close/dialog/store repaint, extra clock, timer/thread, busy-loop, or ordinary-frame id allocation was introduced. |
| V19 | R15, R17 | DB access is boot-setting plus existing timer/exit paths only; error policy is exact; no network/loading/new data formatter or UI error path exists. |
| V20 | R16 | Exit Modal is last/topmost, cancellation preserves existing modals/info sessions/tab, constrained layout wraps, and no native resize/forced-kill hook is added. |
| V21 | R18 | Store/dialog/close ownership and privacy match the contracts; no renderer accesses repositories/domain mutation; only `ExitBehaviorStore` is newly re-exported. |
| V22 | R18 | Every touched source/test file meets 200/50-line, depth/argument/privacy rules; no cap workaround, fixture behavior change, or unrelated refactor appears. |
| V23 | R19 | All seven named enum/directive/store scenarios exist and pass with real in-memory SQLite; strict codec and full decision matrix are covered. |
| V24 | R20 | All five dialog-state, three debounce, and two exit-drain scenarios exist and pass; renderer files remain thin/untested by design. |
| V25 | R20 | Existing Pause-all/repaint/checkpoint/recompute/History/info/geometry/ordering/ticking/domain/persistence suites remain and pass; only required fixtures changed. |
| V26 | R21 | Container gate exits 0 with `ALL CHECKS PASSED`; no host Cargo command was used. |
| V27 | R22 | Architecture/conventions/structure carry the exact final close mechanism and module map; no Settings UI or out-of-scope task work appears. |
| V28 | R6–R16 | OP-T3-1 through OP-T3-10 are carried into the verification report with honest PENDING/results; container output is not represented as Windows GUI/process evidence. |

## 6. Operator checklist additions

All items are **PENDING** by definition in this specification and require a real Windows operator pass with the Task 3 executable. Container success cannot mark any item passed.

### Operator setup and evidence rules

- Back up the operator database before close/stop/crash trials. Use the normal Windows `%APPDATA%\TempusDeck\tempusdeck.sqlite3` location unless deliberately isolated. Perform external setting edits with a Windows SQLite tool; except for the explicit cache test, edit only while TempusDeck is closed so the next process reads the requested value.
- First launch once with zero timers to materialize the default row. Confirm storage with:

```text
SELECT key, value FROM settings WHERE key = 'exit.behavior';
```

- Select a nondefault behavior for later trials with one of these statements, then relaunch:

```text
UPDATE settings SET value = 'close' WHERE key = 'exit.behavior';
UPDATE settings SET value = 'pause_all' WHERE key = 'exit.behavior';
UPDATE settings SET value = 'stop_all' WHERE key = 'exit.behavior';
```

Restore the default with the equivalent update to `notify`. If the row is absent after a deliberate missing-row trial, relaunch once to recreate it before using UPDATE.

- Inspect timer states/events through the app and, where useful, external read-only SQL after process exit. For checkpoint evidence use `SELECT COUNT(*) FROM checkpoint WHERE id = 1;`; a clean close must return 0. Do not force-end a process when testing clean-close behavior.
- Record actual dialog visibility, button/focus behavior, whether one or two close requests were needed, process shutdown, timer state/events after reopen, setting row, checkpoint count, and geometry restore. Do not infer native close success from test logs or patch behavior during validation.

### OP-T3-1 — Missing-row default persistence and default Modal content

Start with no `exit.behavior` row and zero timers. Launch and confirm the row is created as exactly `notify`. Create one RUNNING timer and press the title-bar Close once. Confirm the process stays open and one centered input-blocking Modal appears with exact lines `Timers are still running.` and `Close TempusDeck?`, followed by `Close` then `Cancel`. Confirm no timer count/list, titlebar, close icon, error/loading UI, extra button, or auto-resize appears and background controls are blocked. Choose `Close`: the app exits without another close request and without adding a lifecycle event; reopen and confirm the timer is RUNNING with elapsed advanced from persisted timestamps and no crash prompt.

### OP-T3-2 — Cancel, Escape, backdrop, focus, and keyboard behavior

On separate default-notify RUNNING trials, dismiss with `Cancel`, Escape, and backdrop click. Each must leave the app open, close only the Modal, add no event, preserve the selected tab/info drafts/timer states, and permit a later close request to show a fresh Modal. On initial opening confirm `Cancel` has focus once; Tab navigates both standard buttons and Enter/Space activates the focused choice. Confirm keyboard `Close` performs OP-T3-1's clean close. While a cancelled app remains open, confirm its checkpoint was not clean-exit cleared; geometry is written only on a later accepted close.

### OP-T3-3 — Do-nothing option closes directly with RUNNING timers

Persist `close`, relaunch with at least one RUNNING and one Paused timer, and press native Close once. Confirm no Modal appears, no second request is needed, no timer action/event is added, and the process exits directly. Reopen and confirm former RUNNING timers remain RUNNING with closed-gap elapsed included, Paused timers remain Paused, and no crash prompt appears after the clean close.

### OP-T3-4 — Pause-all option acts automatically and only on RUNNING timers

Persist `pause_all`, relaunch with two RUNNING timers, one already-Paused timer with known events, and one stopped History timer. Press native Close once. Confirm no Modal appears, no second close request is required, and the app exits automatically after the batch. Reopen and verify both formerly RUNNING timers are Paused with exactly one new Paused event each; the pre-Paused timer gained no event and stopped History is unchanged. Confirm stable persisted ordering, no crash prompt, and checkpoint count zero after the clean close.

### OP-T3-5 — Stop-all option acts automatically and leaves Paused timers untouched

Persist `stop_all` and repeat the mixed-state trial. One native close must produce no Modal and automatic shutdown after the batch. Reopen and verify every formerly RUNNING timer is Stopped in History with exactly one new Stopped event; the already-Paused timer remains Paused with no Stopped event; the pre-existing stopped row/events are unchanged. Confirm History uses existing stop-time/id ordering, no crash prompt appears, and the checkpoint is clear.

### OP-T3-6 — Zero RUNNING timers closes directly for every option

For each of `close`, `notify`, `pause_all`, and `stop_all`, exercise empty, Paused-only, and stopped-only sessions (or a documented representative matrix covering every option and all three no-RUNNING compositions). One native Close must exit directly with no Modal and no lifecycle event. In particular, `notify` must not prompt and `stop_all` must not stop Paused timers. Reopen after each trial and verify all persisted states/events are unchanged.

### OP-T3-7 — Malformed repair and boot-cached precedence

With the app closed, replace the setting value with noncanonical `Notify` and relaunch. Confirm behavior is Notify-before-close and the row is repaired to exact `notify`. Separately launch with `notify`, then externally change the row to `close` while that process remains open. A close request must still show the Notify Modal, proving no runtime DB reread; cancel it. Relaunch and confirm the persisted `close` value now takes effect and native close proceeds directly. Restore `notify` afterward.

### OP-T3-8 — Rapid input, gate independence, and constrained layout

Rapidly double-click `Close` and `Cancel` in separate default-notify trials. Only one choice is consumed per opening, no stacked Modal appears, no duplicate timer events occur, and Close exits once. Reopen promptly after Cancel and confirm Close and Cancel retain independent 300 ms gates. After dismissal, verify Running Pause all, New timer, per-timer actions, Info, History Restore, and crash-dialog choices are governed only by their own established gates. Use narrow native widths and confirm both labels remain readable, the Close/Cancel row wraps without clipping or native auto-resize, and background input remains blocked.

### OP-T3-9 — Transition-before-clean-exit writes and checkpoint/geometry preservation

For each accepted close family—direct `close`, confirmed `notify`, automatic `pause_all`, and automatic `stop_all`—start with a checkpoint present and a deliberately resized/moved window. Close through the specified path, then confirm checkpoint count is zero and the latest geometry is restored on reopen. For automatic options, the reopened timer states/events from OP-T3-4/5 are the evidence that transitions committed before shutdown. Confirm no accepted clean close produces the crash dialog on next boot. Contrast a cancelled Notify request: the process remains open and no clean-exit clear/write is claimed.

### OP-T3-10 — Existing dialog/workflow regressions and no Wave 5 UI

Recheck ordinary create/pause/resume/stop, Running Pause all, elapsed ticking, History Remove/Restore, crash recovery, info editing, stable ordering, and geometry restore. With History Restore open, trigger Notify close and confirm exit confirmation is topmost; Cancel returns to the still-open History dialog without losing temp/session state. Repeat with a stale crash-recovery prompt and confirm the same stacking/cancel behavior. Verify the Settings tab remains the existing placeholder with no exit-behavior controls and no portable settings file is introduced by this task.

## 7. 4.5a traceability and completion criteria

Task 3 front-end verification must report R1–R22 and V1–V28 individually, cite source/test evidence, and carry OP-T3-1..10 as PENDING until real Windows evidence exists. Any implementer change to ownership, storage precedence/default materialization, codec strings, decision matrix, native commands, post-drain close timing, timer targets, dialog text/choices/focus/gates, style token, module extraction, or Task 2 clean-exit boundary is a specification deviation, not a local implementation detail.

Implementation is specification-complete only when:

1. `exit.behavior` loads once at boot through an AppState-owned store; all four canonical values round-trip, and missing/malformed rows select and persist `notify` with no per-frame setting DB access.
2. The pure four-by-two decision matrix is exact, including direct close for every zero-RUNNING case.
3. Native interception uses CancelClose only when needed, and an authorized programmatic Close is sent only after confirmation or the complete automatic Apply drain.
4. Pause-all/Stop-all target only request-time RUNNING ids through existing per-id Apply actions, retain rollback-and-continue behavior, and close automatically without another user action.
5. Default Notify shows the exact real Modal only with RUNNING timers; Close, Cancel, Escape/backdrop, one-shot Cancel focus, keyboard accessibility, and independent 300 ms Close/Cancel gates follow the contracts.
6. Every accepted clean close reaches the existing `on_exit` checkpoint-clear-before-geometry sequence; cancellation does not, and no second checkpoint-clear site exists.
7. Existing two-site repaint, clock, persistence, navigation, info-window, History, crash-recovery, sizing, and ordering behavior remains intact.
8. Required automated/static checks and the container gate pass, while every operator item remains honestly PENDING until executed on Windows.
