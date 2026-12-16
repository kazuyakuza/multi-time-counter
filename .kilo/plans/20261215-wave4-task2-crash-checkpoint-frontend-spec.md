# Task 2 Front-end Technical Specification — Crash Checkpoint and Startup Recovery

- **Workflow step:** 4.1a only
- **Date:** 2026-12-15
- **Authority:** `.agent/todos/20261209/20261209-todo-6-wave4-persistence-recovery.md`, Task 2 only
- **Related decision:** `.kilo/plans/20261215-wave4-persistence-recovery.md`, decision D2
- **Status:** normative implementation specification; no implementation, container gate, runtime verification, TODO edit, or commit is performed by this document

## 1. Scope and technical baseline

Task 2 adds the five-minute crash-checkpoint lifecycle and the one-shot startup crash-recovery modal. Persisted timer timestamps remain the source of elapsed time and timer state; the checkpoint is a crash marker, not a second timer-state store.

| Concern | Fixed baseline |
|---|---|
| Application | TempusDeck, native Windows desktop; no web frontend |
| Language | Rust 1.99.1, edition 2021 |
| GUI | `eframe`/`egui` 0.31.1, immediate mode |
| Persistence | Existing SQLite `CheckpointRepository` and single-row `checkpoint` table; no schema or SQL change |
| TypeScript/CSS/routing/network API | Not applicable |
| State/rendering | `AppState` owns an egui-free checkpoint store; the shell owns egui-free dialog state; thin egui renderers |
| Styling | Existing egui text styles/default theme plus `src/app/style.rs` constants only |
| Validation | Egui-free tests and the container gate after implementation; Windows GUI behavior is operator-validated |

Decision D2 resolves the brief's “exceeds 5 minutes” wording as **`now - saved_at >= 300` seconds**. Equality is stale. A missing row or a negative diff is not stale.

The following existing behavior remains binding:

- Boot loads persisted timers before the first frame; elapsed for RUNNING timers advances from timestamps while the app is closed. Paused and stopped timers remain frozen according to their persisted events.
- UI timer mutations use deferred `TabAction`s and the single post-render `ActionDrain`; renderers do not access repositories directly.
- The shell has exactly two post-drain repaint call sites: the accepted-change immediate request and the RUNNING-only 250 ms cadence. Task 2 adds neither another call site nor another timer/thread.
- Window geometry, launch sizing, tab structure, stable card ordering, info-window sessions, History Remove/Restore, and existing debounce windows remain unchanged except for the expressly added crash-dialog gates.

### Out of scope

- Task 3's `ExitBehavior` setting, close-request interception, exit-confirm dialog, and close-time pause/stop policy.
- Settings UI, layout switching, portable settings, new dependencies, schema migrations, or changes to `SCHEMA_VERSION`.
- Re-resuming paused timers, reconstructing timers from checkpoint fields, choosing an individual checkpoint timer, or adding resume actions on Restore.
- Multi-instance coordination, lock files, crash detection by process handles, native OS restart integration, or checkpoint data export.
- Tasks 1, 3, and 4 implementation planning or implementation.

## 2. Fixed design decisions

1. **Ownership:** `AppState` privately owns a new egui-free `CheckpointStore`, following the `WindowGeometryStore` persistence-adapter precedent. The shell never owns or calls `CheckpointRepository` directly. The alternative of a shell-owned repository is rejected because it would bypass the established `AppState` persistence boundary.
2. **Dialog ownership:** `TempusDeckApp` owns only `CrashRecoveryDialogState` as UI-session state. It is initialized once from the checkpoint store's cached boot decision and is not stored in `AppState` or egui memory.
3. **Timestamp-only mechanism:** only `CheckpointSnapshot.saved_at` participates in scheduling and stale detection. New rows always use `active_timer_id: None` and `snapshot_state: TimerState::Running` solely to satisfy the existing schema. Loaded legacy id/state values are ignored.
4. **Cadence:** the first supplied frame with RUNNING timers and no prior checkpoint saves immediately, establishing a crash marker without a five-minute blind spot. Later successful saves occur when the in-memory baseline is at least 300 seconds old. A loaded checkpoint seeds that baseline across restart.
5. **Startup prompt:** stale detection occurs once at boot. While the modal is unresolved, checkpoint writes are suspended so the stale evidence is not overwritten before the user chooses. The prompt cannot reopen later in the same process.
6. **Restore:** `Restore` means keep the already-reloaded timers exactly as persisted and dismiss. It performs no timer mutation and no checkpoint clear. Due checkpoint scheduling resumes after dismissal.
7. **Safe fallback:** `Pause all` dismisses and queues one existing `Apply(Pause)` per click-time RUNNING timer in ascending persisted-id order. Already-paused and stopped timers receive no action.
8. **Other dismissal:** Escape and backdrop dismissal close the notice without timer mutation, which has the same timer-state effect as Restore. Neither dismissal nor either button clears the checkpoint row; clean exit is the sole clear site.
9. **Displayed data:** the dialog uses fixed explanatory text only. It does not display checkpoint time, elapsed-since-checkpoint, timer count, or a timer list; those values are unnecessary because Restore does not replay or select checkpoint data.

## 3. Component and module contracts

### 3.1 New and changed production files

| File | Required responsibility |
|---|---|
| `src/app/checkpoint_store.rs` **new** | Egui-free `CheckpointStore`: owns `CheckpointRepository`, performs the sole boot `load`, caches the stale startup snapshot, tracks in-memory cadence/retry baselines, saves due timestamp-only snapshots, and clears on clean exit. No eframe/egui import and no wall-clock call. |
| `src/app/checkpoint_store_tests.rs` **new** | `#[path]` tests for boot detection, cadence, restart continuity, cache isolation, failure throttling, legacy-field independence, and clear behavior using real in-memory SQLite. |
| `src/app/app_state.rs` | Add the private `CheckpointStore` field from `AppStateSources`, declare private `checkpointing` and `geometry` children, and preserve all timer behavior. Move only the existing geometry accessors to the child specified below to make line-cap room. |
| `src/app/app_state/checkpointing.rs` **new** | Private child `impl AppState`: expose crate-visible cached-staleness, due-save, and clean-exit clear operations. Due-save reads `has_running_timers()` in memory and delegates persistence to the store. |
| `src/app/app_state/geometry.rs` **new** | Receive `restored_window_geometry` and `save_window_geometry` unchanged as a private child `impl AppState`; this is a line-cap extraction, not a geometry behavior change. |
| `src/app/app_state_sources.rs` | Add the `CheckpointStore` source field to the existing boot DTO. No logic. |
| `src/app/app_state_test_helpers.rs` | Build an empty in-memory `CheckpointStore` with a fixed injected `UnixSeconds` for existing AppState fixtures. Preserve the existing timer and geometry fixture connections. |
| `src/main.rs` | Open a third SQLite connection for `CheckpointRepository`; construct `CheckpointStore` with `now_unix()` before `AppState::new`; pass it through `AppStateSources`. Keep `TempusDeckApp::with_state` at two arguments. |
| `src/app/crash_recovery_dialog_state.rs` **new** | Egui-free one-shot startup dialog state: boot-open/closed, one-shot Pause-all focus, Restore confirmation, Pause-all confirmation, and dismissal. No repository, timer, egui, clock, or reopen operation. |
| `src/app/crash_recovery_dialog_state_tests.rs` **new** | `#[path]` state/focus/idempotence tests without an egui context. |
| `src/app/crash_recovery_dialog.rs` **new** | Thin real `egui::Modal` renderer with exact text/buttons, deferred per-id Pause actions, dismissal, focus, and independent debounce gates. No repository or domain mutation. |
| `src/app/tempus_deck_app.rs` | Own the dialog state; initialize it from cached boot staleness; insert the modal and post-drain scheduler calls; clear the checkpoint from `on_exit` before the existing geometry save. Preserve two-argument construction and the two repaint sites. |
| `src/app/tempus_deck_app/recovery.rs` **new** | Private shell child `impl TempusDeckApp` for crash-modal construction, post-drain due-save/error reporting, and clean-exit checkpoint clearing. Child access keeps shell fields private and the parent below the file cap. |
| `src/app/debounce.rs` | Add independent global 300 ms crash-Restore and crash-Pause-all gates using the existing injected `Instant` clock. No new `DebounceAction` variant or sentinel timer id. |
| `src/app/debounce_crash_recovery_tests.rs` **new** | Separate `#[path]` gate-boundary/independence tests so the existing 185-line `debounce_tests.rs` remains unchanged and below cap. |
| `src/app/style.rs` | Add only the crash-dialog spacing token in R9. Existing visual and sizing values remain frozen. |
| `src/app/mod.rs` | Privately declare the new modules; publicly re-export only `CheckpointStore` needed by boot. Do not expose dialog, scheduler-child, or debounce internals. |
| `src/app/action_drain.rs`, `src/app/tabs.rs` | No production change. Crash Pause all reuses existing `TabAction::Apply` and the existing drain/repaint classification. |
| `src/persistence/*` | No production change. Existing `CheckpointRepository`, DTO, SQL, and schema are reused as-is. |

### 3.2 `CheckpointStore` contract

`CheckpointStore` has private fields for:

- `repository: CheckpointRepository`;
- `last_saved_at: Option<UnixSeconds>`;
- `last_save_attempt_at: Option<UnixSeconds>`;
- `startup_crash_checkpoint: Option<CheckpointSnapshot>`.

Expose exactly these behavioral operations; local private helper names may be idiomatic only where behavior is unchanged:

| Operation | Visibility | Contract |
|---|---|---|
| `new(repository, now) -> Result<Self, StorageError>` | `pub` | Exactly one repository `load`. Seed both cadence values from the loaded `saved_at`; cache the loaded snapshot only when the R3 stale predicate is true. Propagate connection/schema/decode errors. |
| `startup_crash_checkpoint(&self) -> Option<CheckpointSnapshot>` | `pub(crate)` | Return the cached `Copy` boot decision; never query SQLite or recompute against a later clock. |
| `save_if_due(&mut self, has_running_timers, now) -> Result<bool, StorageError>` | `pub(crate)` | R4–R6 scheduling. Return `Ok(true)` only for a successful actual save, `Ok(false)` when no attempt is due, and `Err` after a throttled failed attempt. Never load to make the decision. |
| `clear(&mut self) -> Result<(), StorageError>` | `pub(crate)` | One repository `clear`, even when no row exists. On success clear all cached cadence/startup values; propagate failure without claiming the row was removed. |

The interval constant is nonvisual and lives in `checkpoint_store.rs`:

```text
CHECKPOINT_INTERVAL_SECONDS: i64 = 300
```

It must not be added to `style.rs`, duplicated in the dialog, or replaced with a duration literal at call sites.

### 3.3 `AppState` checkpoint contract

Implement these in `app_state/checkpointing.rs`:

- `pub(crate) fn stale_crash_checkpoint_exists(&self) -> bool`: cached boot decision only.
- `pub(crate) fn save_checkpoint_if_due(&mut self, now: UnixSeconds) -> Result<bool, StorageError>`: capture `has_running_timers()` from the in-memory RUNNING slice, then call the store. No timer-list reload or repository read.
- `pub(crate) fn clear_checkpoint(&mut self) -> Result<(), StorageError>`: delegate the sole clean-exit clear.

No public accessor exposes the repository, checkpoint-store fields, or a mutable checkpoint slice/value. `TempusDeckApp::with_state` reads staleness before moving `AppState` into the shell and constructs `CrashRecoveryDialogState::new(that_bool)`; its existing `(creation_context, app_state)` signature remains unchanged.

### 3.4 Dialog state and renderer contracts

`CrashRecoveryDialogState` derives/implements a closed `Default` and has private open/focus state only. Its contract is:

- `new(stale_checkpoint_exists: bool) -> Self`: open and arm Pause-all focus only when true; otherwise closed with no focus request.
- `is_open(&self) -> bool`.
- `take_pause_all_focus_request(&mut self) -> bool`: true once for the boot opening, then false.
- `confirm_restore(&mut self) -> bool`: if open, close, clear focus, and return true once; if closed, false.
- `confirm_pause_all(&mut self) -> bool`: same close/permission semantics for the Pause-all choice.
- `dismiss(&mut self)`: close and clear focus without granting either confirmation.

There is deliberately **no** `open`, `reopen`, or later `evaluate` method.

`CrashRecoveryDialogView<'a>` contains exactly:

- `state: &'a mut CrashRecoveryDialogState`;
- `running_timers: &'a [StoredTimer]` from the existing RUNNING-only `AppState::running_timers()` slice;
- `debounce: &'a mut DebounceClock`;
- `actions: &'a mut Vec<TabAction>`.

It receives no `AppState`, repository, checkpoint snapshot, timestamp, clock, or native frame. It allocates no id vector on ordinary frames or on Restore; id capture occurs only for an accepted Pause-all click.

### 3.5 Shell order

The parent update order becomes:

1. Existing one-shot sizing and geometry capture.
2. Existing one display `now_unix()`.
3. Central tabs/cards, then open info windows, then the existing History restore modal when open.
4. Crash recovery modal, only while its boot-created state is open.
5. The single existing `ActionDrain`, returning `repaint_required`.
6. Post-drain checkpoint scheduling through `tempus_deck_app/recovery.rs`, using the same frame `now`, but only when the crash dialog is no longer open.
7. Existing guarded immediate repaint, then existing RUNNING-only 250 ms repaint.

The crash dialog therefore appears on the first frame when boot found a stale row, without a dialog-opening drain action or new repaint request.

## 4. Normative requirements

### R1 — Reuse the single-row checkpoint as a timestamp-only crash marker

- Every scheduled save calls the existing `CheckpointRepository::save` once with:
  - `active_timer_id: None`;
  - `snapshot_state: TimerState::Running`;
  - `saved_at: now` supplied by the shell/test.
- The id/state values are schema placeholders only. Do not select a RUNNING timer id, encode multiple timers, pause/resume a timer through the checkpoint, or interpret loaded id/state as recovery instructions.
- Startup evaluates every loadable row by `saved_at`, including rows whose legacy `snapshot_state` is Paused or Stopped.
- Keep the single-row upsert, table, DTO, repository signatures, SQL, foreign keys, and `SCHEMA_VERSION` unchanged. Do not add a checkpoint settings key or file.

### R2 — Boot wiring performs exactly one checkpoint read before the window

Amend the boot chain to:

```text
data dir → database path → timer connection/repository
→ settings connection/repository → WindowGeometryStore boot read
→ checkpoint connection/repository → CheckpointStore::new(repository, now_unix())
→ machine timezone → AppStateSources → AppState::new
→ viewport/run_native
```

- `CheckpointStore::new` performs the only production `CheckpointRepository::load` in the entire checkpoint lifecycle.
- The added `now_unix()` is one boot wall-clock read through the existing `clock.rs` sole `SystemTime::now()` call site. Do not call `SystemTime` in the store or dialog.
- Repository construction/load/decode failures propagate through existing `BootError::Storage`; boot fails to stderr/non-zero without a window, matching the existing repository boot policy.
- Viewport construction and every frame use only cached/in-memory checkpoint data. No lazy reload is permitted after a boot failure.

### R3 — Startup staleness is cached and exact

At store construction, for `Some(snapshot)`:

```text
stale = now.seconds_since(snapshot.saved_at) >= 300
```

- Cache `Some(snapshot)` only when stale; otherwise cache `None`. No row is also `None`.
- Diff `299` is not stale; diff `300` is stale. A future timestamp yields a negative diff and is not stale.
- Only `saved_at` is compared. No active-timer existence check, current RUNNING-count guard, snapshot-state guard, or timer-list query is added.
- The cached decision is immutable for the process even if a later scheduled save overwrites the row. Conversely, a row that becomes five minutes old during the current process does not create a prompt; only the next process boot evaluates startup staleness.

### R4 — Immediate initial marker and exact five-minute cadence

`save_if_due` implements this contract:

- With `has_running_timers == false`, return `Ok(false)` without a write and without changing either baseline.
- With no prior checkpoint/attempt and RUNNING timers present, attempt the first save immediately.
- Otherwise attempt only when `now.seconds_since(last_save_attempt_at) >= 300`. In normal operation `last_save_attempt_at == last_saved_at`; both are seeded from the boot row and advanced together on every success. Thus normal cadence is explicitly checked against the last saved value in memory.
- On success, set both baselines to the supplied `now` and return `Ok(true)`.
- On failure, set only `last_save_attempt_at = Some(now)` and return the storage error. This separate retry baseline suppresses retries for 300 seconds instead of attempting a DB write every frame; `last_saved_at` still describes the last success.
- At diff `299`, do not write; at diff `300`, write. After a successful write at `T`, the next is not due before `T + 300`.
- A fresh boot with a recent row resumes the original row's cadence rather than restarting a full five-minute delay at process launch.

The separate failed-attempt baseline is mandatory failure throttling, not permission for extra writes or a second checkpoint schedule.

### R5 — Shell scheduling uses post-drain state and is suspended by the prompt

- Call `save_checkpoint_if_due(now)` once per supplied update after the action drain, not during card/dialog rendering.
- Skip the call entirely while `CrashRecoveryDialogState::is_open()` is true. The stale row must remain untouched while the user decides, even across many RUNNING repaint frames.
- Once Restore/Escape/backdrop closes the dialog, scheduling resumes in that same post-drain position. If RUNNING timers remain and the stale baseline is due, one fresh row is saved then.
- After crash-dialog Pause all drains, post-drain `has_running_timers()` is false, so no checkpoint save occurs in that frame.
- Reuse the one display-frame `now`; do not add a scheduler clock read. Existing Create/Apply drain reads remain unchanged.
- The existing RUNNING 250 ms repaint supplies periodic scheduling opportunities. Add no independent scheduler repaint, thread, sleep, callback, or OS timer.

### R6 — No-running, backward-clock, and write-failure semantics

- Paused-only/stopped/empty states never create or refresh a checkpoint and never clear an existing one during ordinary frames.
- If RUNNING becomes Paused/Stopped, leave the last row unchanged until clean exit or a later RUNNING due save. Resuming after at least 300 seconds makes a save due on that post-drain frame.
- After crash-dialog Pause all, the old row remains until clean exit or a later RUNNING due save. A subsequent crash can therefore legitimately leave that row for the next boot; dialog choice is not a hidden third clear site.
- A backward wall-clock adjustment produces a negative cadence diff and no write until the supplied clock again reaches the baseline plus 300 seconds.
- The shell reports a failed due save as `eprintln!("Failed to save checkpoint: {error}")`. No modal/inline error is added. Because of R4 throttling, this message and failed DB attempt occur at most once per 300 seconds until success.

### R7 — Clean exit is the sole checkpoint-clear write site

- `eframe::App::on_exit` first calls `clear_checkpoint()` exactly once, then retains the existing cached-geometry save behavior. Clearing is unconditional: no RUNNING predicate, dialog-resolved predicate, valid-geometry predicate, or prior row read guards it.
- Repository `clear` is idempotent when no row exists. Do not add a pre-clear `load`.
- On clear failure, print `eprintln!("Failed to clear checkpoint: {error}")` and continue shutdown, including the geometry save attempt. Do not panic, retry in a loop, or block close.
- Forced process termination/system crash does not run `on_exit`, so the last committed row remains. Do not simulate clean-up from `Drop`, a renderer, boot, Restore, Pause all, Escape, or backdrop dismissal.
- **Task 3 interface boundary:** Task 2 implements no close interception or exit behavior. Task 3 must preserve actual clean shutdown through this same `on_exit` clear for every exit-behavior option. A cancelled close prompt must not clear; an accepted clean close must clear regardless of close/notify/pause-all/stop-all choice. Task 3 adds no second checkpoint clear site.

### R8 — Startup dialog appears at most once per process

- `with_state` constructs the dialog open only when the cached boot stale decision is true. No action drain opens it and no later frame reevaluates storage/time.
- Restore, Pause all, Escape, and backdrop all consume the one boot prompt. Creating/resuming timers, waiting more than five minutes, changing tabs, opening History Restore, or later checkpoint saves never reopen it in that process.
- Only a new process with a newly evaluated stale boot row can show it again.
- A fresh checkpoint at boot produces no dialog and provides no method for later mid-run opening.

### R9 — Real modal, exact content, and style token

Use exactly:

```text
egui::Modal::new(egui::Id::new("crash_recovery_restore")).show(ctx, ...)
```

Use its default centered foreground area, popup frame, and input-blocking backdrop. Do not substitute `egui::Window`, `.open(...)`, a titlebar/close icon, custom `Area`, custom backdrop color, native viewport, or `ViewportBuilder`.

Content order is fixed:

1. Body label: `TempusDeck did not close cleanly.`
2. Body label: `Restore running timers from their saved timestamps?`
3. `ui.add_space(style::CRASH_RECOVERY_DIALOG_SPACING)`.
4. One `horizontal_wrapped` row: full-word `Restore` first, then full-word `Pause all`.

Add exactly one visual constant:

```text
CRASH_RECOVERY_DIALOG_SPACING: f32 = 8.0
```

Use existing Body/Button styles and default fonts/colors/theme. Add no title, timestamp, elapsed-since-checkpoint, count, timer names/list, checkbox, icon, close button, error row, loading state, fixed modal width/height, or additional style token. Main-window sizing constants and geometry behavior do not change.

### R10 — Restore means keep persisted state; it is not a lifecycle action

On an accepted Restore click:

1. Mark the crash-Restore gate.
2. Call `confirm_restore`; only a true result consumes the choice.
3. Queue no `TabAction`, call no `AppState` timer method, and perform no DB read/write in the renderer.

The already-booted timer state remains canonical:

- Persisted RUNNING timers remain RUNNING and continue from elapsed recomputed from their original timestamps, including the closed/crashed gap.
- Paused timers remain Paused; stopped timers remain stopped in History.
- No timer is created, resumed, paused, stopped, reordered, or duplicated. In particular, Restore adds no Resumed event and no new transition timestamp.
- Restore does not clear the old row. R5's post-drain scheduler may replace it with a fresh due timestamp when RUNNING timers remain.
- Restore is an acknowledgement/dismissal, so it contributes no new accepted-change repaint classification and no immediate repaint call.

### R11 — Pause all is the sole state-changing fallback

On an accepted crash-modal Pause-all click:

1. Mark the independent crash-Pause-all gate.
2. Call `confirm_pause_all`; continue only when it returns true.
3. Copy ids from the click-time `running_timers()` slice in slice order, which is ascending persisted creation id (`ORDER BY id`), not visual newest-first order.
4. Append exactly one existing `TabAction::Apply { timer_id, action: TimerAction::Pause }` per copied id in that order.

- Use no new `TabAction`, bulk repository method, bulk transaction, shared transition timestamp, or per-timer debounce marking.
- Existing `ActionDrain` behavior supplies one drain-time clock read, persisted Pause event, canonical reload, and info-window synchronization per accepted Apply. Accepted Applies set the existing immediate-repaint flag.
- Already-paused and stopped timers receive no action/event. Active cards keep their existing newest-first positions.
- If boot found a stale row but there are currently zero RUNNING timers, Pause all remains enabled subject only to its gate, consumes the dialog, and queues an empty batch. This gives both choices well-defined behavior without adding a current-count startup guard.
- Stale/duplicate Apply behavior remains the existing per-action rollback-and-continue policy; do not add all-or-nothing semantics.

### R12 — Dismissal precedence, focus, and accessibility

- Resolve intent in this precedence: Restore first; otherwise Pause all; otherwise `ModalResponse::should_close()` dismissal.
- `should_close()` owns Escape while topmost and backdrop click. Do not separately consume Escape or implement outside-hit testing.
- Escape/backdrop calls `dismiss`, queues no action, mutates no timer, and leaves RUNNING timers running. Its timer-state effect is therefore Restore-keep, not Pause all.
- On the single boot opening, call `request_focus()` once on **Pause all** through `take_pause_all_focus_request`. Pause all is the safe fallback initial action; never request focus every frame.
- Both choices remain standard keyboard-focusable egui buttons with Tab navigation and Enter/Space activation. Their full-word visible labels are their accessible names; no tooltip-only label is required.
- The modal backdrop blocks background tabs/cards/buttons/info windows. Existing info windows are not closed or mutated merely because the crash notice is open.

### R13 — Independent crash-dialog debounce gates

Add two optional-`Instant` global gates beside all existing gates:

- `crash_restore_last_used`, with `allow_crash_restore` / `mark_crash_restore_used`;
- `crash_pause_all_last_used`, with `allow_crash_pause_all` / `mark_crash_pause_all_used`.

- Initialize both to `None` in production and test constructors; reuse private `BUTTON_DEBOUNCE_MS = 300`, `DEBOUNCE_WINDOW`, and the injected `Instant` function.
- Restore and Pause all follow allow → `ui.add_enabled` → mark matching gate → confirm/queue. Escape/backdrop are dismissal and are not debounced.
- The crash-Pause-all gate is independent of the Running tab's existing `allow_pause_all` gate. Do not reuse that gate, a History Restore gate, a timer-keyed `DebounceAction`, or a sentinel id.
- Marking either new gate must leave the other new gate and every pre-existing global/timer-keyed gate independent. Closed dialog state remains the second line of defense against duplicate confirmation.

### R14 — Navigation, responsive layout, and native-window behavior

- Initial tab remains Running; the modal neither changes nor persists tab selection. No tab/route API changes are introduced.
- Default Modal sizing centers the short content; Body text and the wrapping button row handle constrained width. Do not add web breakpoints, CSS, fixed button widths, or native auto-resize.
- Opening/closing the modal does not call `fit_window_to_content`, send viewport size commands, alter window minima, or change persisted geometry.
- Existing card/list scrolling and stable ordering remain unchanged. Restore/Pause-all do not open or close unrelated info windows; ordinary per-Apply snapshot synchronization still applies to Pause all.

### R15 — Repaint, DB-access, clock, and performance budget

- Preserve exactly the two existing post-drain repaint call sites and their order. No renderer/store/dialog state requests repaint.
- Crash Pause-all visibility comes from existing accepted Apply classification. Restore/Escape/backdrop add no immediate request; normal egui input/frame behavior presents their closed state.
- Production DB access is limited to: one boot `load`; due `save` attempts under R4; one `clear` on actual clean exit. There are zero per-frame reads and zero writes merely because a frame rendered.
- Clock discipline becomes one boot `now_unix()`, the existing one display `now_unix()` per frame, and existing one per drained Create/Apply. The scheduler and both dialog choices add no wall-clock read; debounce retains its sanctioned injected `Instant` exception.
- Ordinary checkpoint checks are O(1) in-memory comparisons. Dialog rendering is O(1) fixed content; no per-frame id vector, timer clone, list filter/sort, timestamp formatter, or DB query is added. Accepted crash Pause-all capture is O(R), matching the existing Running Pause-all budget.
- No busy-loop is introduced: an empty follow-up frame with no RUNNING timers performs no due write and requests no repaint.

### R16 — Errors, loading, and data presentation

- Boot connection/schema/checkpoint decode failures remain fatal through `BootError::Storage`; there is no silent malformed-checkpoint fallback.
- Due-save and clean-exit-clear failures use only the specified stderr messages and throttled/shutdown-continuing behavior. Do not add a new error label, toast, modal, retry button, or defensive timer reload for checkpoint failures.
- There is no remote endpoint, async request, loading spinner, progress state, or network integration.
- The dialog deliberately does not format or display `saved_at` or its diff. Do not add local-time conversion, `format_human_utc`, pluralization, or a stale-time formatter to this task.

### R17 — Privacy, file limits, and implementation boundaries

- Move only `restored_window_geometry` and `save_window_geometry`, unchanged, into private `app_state/geometry.rs`; use the private `app_state/checkpointing.rs` child for new AppState operations. Do not widen AppState fields or place repository calls in the shell.
- Put shell recovery orchestration in private `tempus_deck_app/recovery.rs`; it may access ancestor-private shell fields. Public app re-exports expose only the boot-required `CheckpointStore` in addition to existing exports.
- Every touched/new `src/` file is at most 200 lines; every function/test body is at most 50 lines; nesting follows max-depth; single-section conditions and parameter objects are mandatory; members stay private by default.
- `app_state.rs` must be ≤200 lines after its field/module/test declarations. `tempus_deck_app.rs` must remain ≤200 lines after wiring. `debounce_tests.rs` remains unchanged; new gate tests use the separate specified module.
- Do not solve caps by compressing unrelated code, deleting tests/comments wholesale, widening visibility, or inventing another architecture. If the exact specified boundaries cannot fit, STOP and return to the planner.
- No commented-out code, dependency change, unrelated refactor, or Task 3 close-behavior implementation is permitted.

### R18 — Required egui-free checkpoint-store tests

Add `checkpoint_store_tests.rs` via `#[cfg(test)] #[path]` from `checkpoint_store.rs`. Use real in-memory `CheckpointRepository`/SQLite and supplied `UnixSeconds` values; the production store must contain no clock function. Small local helpers may construct snapshots, reopen a store from its parent-private repository, and read the parent-private repository in tests. Cover:

1. **`first_running_checkpoint_saves_immediately`** — empty store at `T`; first `save_if_due(true, T)` returns true and persists exactly one row with `saved_at = T`, `active_timer_id = None`, and `snapshot_state = Running`.
2. **`checkpoint_cadence_has_exact_299_300_boundaries`** — after save at `T`, `T+299` returns false and leaves the row unchanged; `T+300` returns true and updates it; the next `299/300` pair repeats the rule.
3. **`loaded_checkpoint_seeds_cadence_across_restart`** — save at `T`, reconstruct at `T+100`, assert not stale; no write at `T+299`, one write at `T+300`, proving restart does not restart the interval.
4. **`startup_staleness_has_exact_299_300_boundaries`** — no row is not stale; diffs 299 and a negative/future diff are not stale; diff 300 is stale and caches the original snapshot.
5. **`no_running_or_backward_clock_does_not_save`** — false at/after a due time leaves row and baselines unchanged; a backward supplied clock does not write or become stale.
6. **`legacy_snapshot_fields_do_not_drive_recovery`** — seed a loadable Paused legacy snapshot and prove stale detection still uses only its timestamp; the next scheduled save replaces it with the fixed None/Running timestamp-only marker.
7. **`clear_removes_checkpoint_and_restarts_schedule`** — save then clear; load is None, cached startup/cadence state is reset, and a later RUNNING call saves immediately as a new marker.
8. **`failed_save_is_throttled_for_300_seconds`** — use an in-memory connection with the schema applied before enabling SQLite `PRAGMA query_only = ON`, then construct the repository without further schema writes. First due save returns Err; a call at +299 returns `Ok(false)` without another attempt; +300 retries and returns Err. No row appears.
9. **`startup_decision_is_cached_from_single_boot_load`** — construct with a stale row, overwrite the repository row directly inside the test, and assert the cached startup snapshot and cadence baseline still reflect the boot value rather than another load.

Keep every test/helper ≤50 lines and the file ≤200 lines by using compact shared fixtures. These tests verify logic/storage only, not modal pixels or real process crashes.

### R19 — Required dialog-state and debounce tests

Add `crash_recovery_dialog_state_tests.rs` through the state module's `#[path]` pattern:

1. **`no_stale_checkpoint_starts_closed`** — false constructor/default starts closed, grants no confirmation, and requests no focus.
2. **`stale_checkpoint_opens_with_one_pause_focus`** — true constructor starts open; first focus take is true, second false, with no rearm while open.
3. **`restore_confirmation_closes_exactly_once`** — first confirm true/closed; second false; no Pause-all permission or pending focus remains.
4. **`pause_confirmation_closes_exactly_once`** — equivalent Pause-all permission/idempotence assertions.
5. **`dismiss_grants_neither_choice_and_clears_focus`** — dismiss closes without either confirmation; later confirmation calls remain false and focus cannot be rearmed because no reopen API exists.

Add `debounce_crash_recovery_tests.rs` as a second `#[cfg(test)] #[path]` child of `debounce.rs`, reusing a local copy of the established fake-`Instant` fixture pattern:

6. **`crash_restore_gate_has_the_same_300ms_window`** — closed at 299 ms, open at 300 ms.
7. **`crash_pause_all_gate_has_the_same_300ms_window`** — same exact boundary independently.
8. **`crash_gates_are_independent_of_each_other_and_existing_gates`** — exercise both directions and assert independence from creation, History prompt/confirm, Running Pause-all, Transition, OpenInfo, SaveDetails, and RemoveHistoryTimer. Use small marker-closure arrays/helpers to respect line limits.

Renderer files stay untested by design. Static verification and operator checks cover exact egui composition, focus delivery, and real keyboard/backdrop behavior.

### R20 — Existing integration/regression coverage remains authoritative

- Keep all existing tests in `src/persistence/tests/checkpoint_repository_tests.rs` unchanged and passing: empty load, save/load round trip, single-row replacement, clear/idempotent clear, and foreign-key rejection. Do not duplicate or weaken that repository coverage.
- Keep Task 1 `app_state_reopen_recompute_tests.rs` unchanged in behavior and passing. It is the persisted-timestamp/elapsed evidence behind Restore; Task 2 adds no alternate recompute implementation.
- Keep `action_drain_pause_all_tests.rs` and `action_drain_repaint_tests.rs` passing. They provide existing per-id Pause persistence, stale continuation, stable ordering, and accepted-Apply repaint evidence reused by crash Pause all.
- Update only fixture construction needed for the new `AppStateSources.checkpoint_store` field. Existing AppState tests must not silently start writing checkpoints: fixture boot creates an empty store, and production scheduling remains shell-invoked rather than an `AppState::new`/reload side effect.
- Existing History, info-window, sizing, geometry, ordering, debounce, ticking, domain, and persistence suites remain regression gates.

### R21 — Required implementation gate

After later `src/` implementation, call `alpine-vm_vm_status`, then run exactly:

```text
docker compose -f /multi-time-counter/docker-compose.yml run --rm rust sh scripts/dev-checks.sh
```

Required result: exit code 0 and `ALL CHECKS PASSED` for fmt-check, locked check, all existing/new tests, and clippy. Host Cargo is prohibited. No gate is run during this 4.1a specification step, and container success is never Windows GUI/crash-process evidence.

### R22 — Documentation and scope boundaries

During Task 2's later documentation step:

- `.agent/project-info/architecture.md`: document D2 as the final mechanism—AppState-owned timestamp-only single-row store, immediate initial marker then 300-second in-memory cadence, boot `>=300` stale rule, write suspension while the prompt is open, one-shot modal, Restore-keep versus per-id Pause-all fallback, sole `on_exit` clear, failure throttling, no per-frame reads, unchanged two-site repaint, and the Task 3 clean-exit interface boundary.
- `docs/egui-ui-conventions.md`: add the crash Modal's exact text/id/content/focus/dismissal/gates, shell order, one-shot boot state, scheduler placement, style token, and test placements without weakening §6 repaint rules.
- `.agent/project-structure.md`: list every new store/dialog/test/child module and changed boot/AppState/shell responsibilities accurately.

Do not implement Task 3 exit behavior or Settings, alter the brief/product scope, add permanent checkpoint-based timer restoration, create another TODO, modify the TODO file, or include Tasks 1/3/4 implementation work. Task 4 may consolidate later wave documentation/tests but does not replace Task 2's required architecture-mechanism documentation.

## 5. Verification matrix

The 4.5a verifier must record PASS/FAIL with file/line or test-log evidence for every row. GUI/process-only claims remain operator evidence and must not be inferred from compilation or egui-free tests.

| ID | Requirement | Acceptance evidence |
|---|---|---|
| V1 | R1 | Scheduled rows use only None/Running/`saved_at`; loaded id/state never drive recovery; schema/SQL/DTO/repository and schema version are unchanged. |
| V2 | R2 | Boot opens the checkpoint connection/store in the pinned order, performs one pre-window load, propagates storage errors, and preserves two-argument shell construction. |
| V3 | R3 | Cached stale predicate uses `seconds_since >= 300`; 299/300/future/missing cases pass; no current-timer or legacy-state guard exists. |
| V4 | R4 | Empty-store RUNNING save is immediate; exact 299/300 cadence and single-row replacement tests pass with injected times. |
| V5 | R4 | Boot row seeds last-saved/attempt baselines; restart continuity test proves no reset of the five-minute interval. |
| V6 | R5 | Post-drain scheduler uses frame `now`, is skipped while dialog open, resumes after dismissal, and adds no independent repaint/clock/timer/thread. |
| V7 | R4–R6 | No-running and backward-clock cases do not write; failed attempts update only retry baseline and are throttled for 300 seconds; success updates both baselines. |
| V8 | R7 | `on_exit` clears exactly once before geometry save, with no predicate/pre-read; clear failure logs and shutdown continues; no other production clear call exists. |
| V9 | R7 | No Task 3 exit behavior/close interception was added; no clear occurs on cancelled close/dialog choice/boot/Drop. |
| V10 | R8 | Dialog state is created once from cached boot staleness, has no reopen/evaluate path, and cannot reappear on later state/time changes in one process. |
| V11 | R9 | Real default `egui::Modal` uses stable id, exact two labels and Restore-then-Pause-all row, with no forbidden substitute/extra content. |
| V12 | R9, R14 | Exactly `CRASH_RECOVERY_DIALOG_SPACING = 8.0` is added; all other visual/sizing/theme/navigation behavior is unchanged. |
| V13 | R10 | Restore only marks/confirms dismissal: no TabAction, timer mutation, event, reload, DB operation, checkpoint clear, or repaint classification is added. |
| V14 | R11 | Pause all captures click-time RUNNING ids in ascending slice order and queues only existing Apply(Pause); zero-running behavior and existing drain semantics are preserved. |
| V15 | R12 | Restore > Pause all > `should_close()` precedence is wired; Escape/backdrop keep timers unchanged; Pause-all focus is one-shot and buttons retain accessible names/keyboard behavior. |
| V16 | R13, R19 | Both new independent global gates use 300 ms and no sentinel/new DebounceAction; boundary and full cross-independence tests pass. |
| V17 | R14 | Modal causes no native resize/tab switch/info-session closure; constrained layout uses default modal content and wrapping row only. |
| V18 | R15 | Exactly two existing repaint sites remain; DB access is boot-load/due-save/exit-clear only; no frame reads, extra clock reads, allocations, or busy-loop were introduced. |
| V19 | R16 | Boot errors remain fatal; save/clear errors match exact stderr policy; no new UI error/loading/network/time-formatting path exists. |
| V20 | R17 | Store is AppState-owned and egui-free; shell owns only dialog state; specified child extractions preserve privacy and no renderer accesses repositories. |
| V21 | R17 | Every touched source/test file meets 200/50-line and depth/argument/privacy rules; no cap workaround or unrelated refactor appears. |
| V22 | R18 | All nine named store scenarios exist and pass using real in-memory SQLite/injected timestamps, including failure throttling and cached-read isolation. |
| V23 | R19 | All five dialog-state scenarios exist and pass without egui; no reopen API weakens one-shot semantics. |
| V24 | R20 | Existing checkpoint repository, reopen-recompute, Pause-all drain/repaint, and all other pre-existing suites remain and pass. |
| V25 | R21 | Container gate exits 0 with `ALL CHECKS PASSED`; no host Cargo command was used. |
| V26 | R22 | Architecture/conventions/structure carry the exact final mechanism and module map; no out-of-scope Task 1/3/4 or Settings work appears. |
| V27 | R9–R15 | OP-T2-1 through OP-T2-9 are carried into the verification report with honest PENDING/results; container output is not represented as Windows GUI/process evidence. |

## 6. Operator checklist additions

All items are **PENDING** by definition in this specification and require a real Windows operator pass with the Task 2 executable. Container success cannot mark any item passed.

### Operator setup and evidence rules

- Back up the operator database before destructive/crash trials. Use the normal Windows `%APPDATA%\TempusDeck\tempusdeck.sqlite3` location unless the operator deliberately isolates it.
- Where checkpoint contents are inspected, use a Windows SQLite inspection tool outside the running app and this read-only query:

```text
SELECT active_timer_id, snapshot_state, saved_at FROM checkpoint WHERE id = 1;
```

`saved_at` is stored in the existing ISO UTC format. A missing result means no row. For clean-exit evidence, the equivalent `SELECT COUNT(*) FROM checkpoint WHERE id = 1;` must return 0.

- “Force-end” means Windows Task Manager/Details → End task or an equivalent forced process kill, never the title-bar Close button. Allow SQLite's prior statement to finish before killing; do not kill during an external DB write.
- Measure recent/stale trials from the observed checkpoint `saved_at`, not merely from process launch. Wait at least 300 seconds plus normal clock/inspection tolerance for stale cases.
- Record actual dialog/timer/event/database behavior. Do not patch timing, retry failed validation, or infer GUI success from test logs.

### OP-T2-1 — Initial marker and exact periodic cadence

Start from no checkpoint row. Create one RUNNING timer and inspect the row: it appears on the first supplied running frame with `active_timer_id` NULL, `snapshot_state` `running`, and a current `saved_at`. Record that timestamp. Interact normally and wait less than five minutes: repeated inspections show no earlier rewrite. After the 300-second boundary while the timer remains RUNNING, inspect again and confirm one refreshed timestamp, then confirm it remains stable for another sub-five-minute interval. The timer's visible elapsed readout continues normally throughout.

### OP-T2-2 — No-running suspension and unconditional clean-exit clear

With a checkpoint present, pause every RUNNING timer and note `saved_at`. Wait beyond 300 seconds with only Paused/Stopped timers and confirm the row is not refreshed. Separately start from an empty checkpoint with only Paused/Stopped timers and confirm no row is created. Close the app cleanly in both a running and a no-running trial; after each close, checkpoint count is zero even when a row had existed. Reopen and confirm no crash dialog appears after either clean exit.

### OP-T2-3 — Recent crash leaves a row but shows no startup dialog

Create a RUNNING timer and confirm its initial checkpoint. Force-end the process, confirm the same row remains, and relaunch while `now - saved_at < 300` seconds. Confirm no crash modal appears and persisted RUNNING elapsed has advanced from timestamps. Leave the app running past the original checkpoint's 300-second boundary: normal cadence refreshes the row, but no dialog appears mid-run or later in that process.

### OP-T2-4 — Stale startup modal content and input blocking

Force-end with a checkpoint and relaunch only after its diff is at least 300 seconds. Confirm one centered real modal with backdrop appears on startup, with exact lines `TempusDeck did not close cleanly.` and `Restore running timers from their saved timestamps?`, followed by `Restore` then `Pause all`. Confirm there is no timestamp, elapsed diff, timer count/list, close icon, error/loading UI, or extra title. Attempt to interact with tabs, cards, Pause all, History Restore, and an info window behind it; all background interaction is blocked until dismissal.

### OP-T2-5 — Restore keeps recovered timers without new transitions

Prepare at least two RUNNING timers, one Paused timer with known event history, and one stopped History timer. Force-end with a checkpoint, wait until stale, and relaunch. Choose `Restore`. Confirm the dialog closes; every previously RUNNING timer is still RUNNING with elapsed including the closed gap; the Paused timer remains Paused; the stopped timer remains in History; no timer/card is duplicated or reordered. Inspect Info event lists and confirm Restore added no Resumed/Paused/other event. Confirm a fresh due checkpoint is written after Restore and that the dialog never reopens during that process, including after waiting, changing tabs, and creating/resuming another timer.

### OP-T2-6 — Pause-all fallback pauses only RUNNING timers

Repeat the mixed-state stale-start setup. Choose `Pause all`. Confirm the dialog closes and every click-time RUNNING card renders Paused on the follow-up frame without another interaction. Each formerly RUNNING timer has exactly one new Paused event with a valid drain timestamp; the pre-paused timer gains no event; stopped History is unchanged; active order is stable. Confirm no due checkpoint refresh occurs after the batch leaves zero RUNNING timers, and no second dialog appears. Cleanly close afterward and verify the remaining old row is cleared.

### OP-T2-7 — Escape, backdrop, focus, and keyboard behavior

On separate stale-start trials, dismiss once with Escape and once by clicking the backdrop. In both cases confirm the notice closes, queues no Pause batch, leaves RUNNING timers running, adds no lifecycle events, and cannot be reopened in that process. On another opening, confirm `Pause all` receives initial focus once, Tab navigates the two standard buttons, and Enter/Space activates the focused choice. Verify Restore by keyboard retains timers exactly as OP-T2-5 and Pause all by keyboard matches OP-T2-6.

### OP-T2-8 — Rapid input, constrained layout, and gate independence

Use narrow native window widths and confirm the fixed modal text remains readable and the `Restore`/`Pause all` row wraps without native auto-resize or horizontal clipping. Rapidly double-click each choice in separate stale-start trials; only one choice is consumed, no stacked dialog appears, and Pause all creates no duplicate events. After dismissing, verify Running Pause all, New timer, per-timer actions, Info, and History Restore remain governed only by their own established gates rather than inheriting a crash-dialog block.

### OP-T2-9 — Regression and crash-versus-clean distinction

Recheck ordinary create/pause/resume/stop, Running Pause all, elapsed ticking, History Remove/Restore, info editing, stable ordering, and geometry restore for regressions. Confirm Restore does not reopen or close unrelated info windows and Pause-all only performs their normal snapshot synchronization. Finally contrast one forced termination with one clean close using the same running setup: forced termination leaves the last checkpoint and can produce the stale prompt on a later boot; clean close always removes it and never produces that prompt on reopen.

## 7. 4.5a traceability and completion criteria

Task 2 front-end verification must report R1–R22 and V1–V27 individually, cite source/test evidence, and carry OP-T2-1..9 as PENDING until real Windows evidence exists. Any implementer change to ownership, boot/read/write cadence, stale threshold, dialog text/choices, one-shot behavior, debounce independence, style token, module extraction, or Task 3 boundary is a specification deviation, not a local implementation detail.

Implementation is specification-complete only when:

1. The existing single-row checkpoint is written immediately for a marker-less RUNNING session and thereafter at the exact in-memory 300-second cadence, including restart continuity and throttled failures.
2. One boot load caches the `>=300` stale decision; no per-frame DB read or mid-run prompt exists.
3. The first-frame real Modal offers exactly Restore-keep and per-id Pause-all, with specified dismissal/focus/debounce/once-per-process semantics.
4. Restore creates no lifecycle mutation; Pause all reuses existing Apply/drain behavior; neither clears the checkpoint.
5. Actual clean exit is the sole clear site and remains independent of Task 3's future exit-behavior option.
6. Required automated/static checks and the container gate pass, while every operator item remains honestly PENDING until executed on Windows.
