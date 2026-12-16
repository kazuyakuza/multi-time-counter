# Architecture

> **Status (Wave 4 complete: reopen recompute, crash checkpoint and the exit-behavior
> close flow implemented and tested):** the timer
> domain model, time helpers, SQLite persistence
> core and the `app/` egui shell are implemented and unit-tested — shell, three tabs
> (Running / History / Settings), timer cards with state-valid debounced actions, live
> ticking via the running-only cadence plus the 20261214 Task 5 accepted-change
> immediate repaint, the initial-time (backdating) creation input, and the
> per-timer info window (name/comment editing in every state; all other data readonly,
> especially once stopped). The settings module (`settings/`) and Windows packaging
> remain planned. Scope source of truth: `brief.md`.

Contents: [Module Map](#module-map-src) · [Data Flow](#data-flow) · [Boundary Rules](#boundary-rules) · [Critical Paths](#critical-paths) · [Working Notes](#working-notes-for-ai-agents)

## Module Map (src/)

Crate `tempusdeck`. `src/lib.rs` exposes `app`, `domain`, `persistence` and `time`.
`src/main.rs` is the binary entry point: it boots the app state (data dir → database
path → timer connection/repository → settings connection/repository → window-geometry
store single boot read → second settings connection/repository → exit-behavior store
single boot read/default materialization → checkpoint connection/repository →
`CheckpointStore` single boot load → machine timezone) before `eframe::run_native`
(Wave 4 Tasks 2–3), then opens the
window at the restored persisted geometry when a valid record exists, otherwise at the
vertical content-fit fallback, via `TempusDeckApp::with_state`; boot failures propagate
to stderr with a non-zero exit and no window.

- `domain/` (implemented) — framework-free timer model; imports only `crate::time` and std.
  - `Timer` entity with private fields: name, comment, timezone captured at start,
    optional `HourlyRate`, created/started/stopped times (`UnixSeconds`), ordered
    `TimerEvent` list, `TimerState`.
  - State machine (`TimerState`, `TimerAction`): running → paused | stopped;
    paused → running | stopped; stopped is final. Invalid transitions return
    `DomainError::InvalidTransition`.
  - Creation: `Timer::start` creates the timer directly in `running`. Backdating via
    `InitialOffset` (HH/MM/SS) moves the started time back.
  - Elapsed time: `elapsed_seconds` computed from stored timestamps minus paused spans.
  - Rehydration: `TimerRecord` → `Timer::from_record` validates stored data.
  - Typed errors: `DomainError`.
- `time/` (implemented) — pure helpers, no timer state.
  - `format_hhmmss` renders seconds as HH:MM:SS. `SegmentVisibility` controls the
    optional HH and SS segments; "both hidden" is unrepresentable (`TimeError::BothSegmentsHidden`).
  - `format_iso_utc` / `parse_iso_utc` convert `UnixSeconds` to and from fixed-width ISO
    UTC text (the storage format; std only, no date library).
  - `format_human_utc` (`human_date_time.rs`) renders the card/info-window display text
    `YYYY-MM-DD HH:MM UTC` (seconds truncated, never rounded, UTC rendered explicitly);
    the Unix-seconds → UTC-fields decomposition is shared with the ISO formatter through
    the `pub(super)` helper `utc_fields_from_unix_seconds` in `iso_fields.rs` — no
    duplicate calendar math. Display is human-readable; storage stays ISO.
- `persistence/` (implemented) — SQLite via `rusqlite` (bundled).
  - `schema.rs`: versioned schema (`SCHEMA_VERSION` = 1) with tables `timers`,
    `timer_events`, `settings`, `checkpoint`; foreign keys enabled per connection.
  - `statements.rs` holds all DML/query SQL; `storage_codes.rs` encodes/decodes stored values.
  - Repositories: `TimerRepository` (save, load, list by state, timestamped transitions,
    and the transactional name/comment-only `update_details` — loads the existing timer,
    calls only `rename`/`set_comment` and writes only the name/comment columns, never an
    event row nor any state/rate/timezone/timestamp field),
    `SettingsRepository` (key/value), `CheckpointRepository` (single-row snapshot).
  - DTOs: `StoredTimer`, `TimerTransition`, `TimerDetailsUpdate`, `CheckpointSnapshot`.
  - Typed errors: `StorageError`, `TimerUpdateError`.
  - Tests: in-memory SQLite under `persistence/tests/`.
- `app/` (implemented; Wave 2 shell + Wave 3 Tasks 1–4) — egui shell: boot wiring in `main.rs` (before
  `run_native`),
  egui-free `AppState` over the repositories with `create_timer` (creation IS start;
  validates the initial-time `OffsetSegments` into an `InitialOffset` that backdates the
  start), `apply` (transition), `update_details` (name/comment-only edit; reloads once on
  success) and `stored_timer_by_id` (in-memory lookup across active ∪ VISIBLE stopped —
  never a DB read, and never a temp-table row) operations plus the in-memory
  `has_running_timers`
  predicate (Tasks 1, 3 and 4); since the 20261214 Task 4 batch the boot DTO
  `AppStateSources` lives in `app_state_sources.rs` (re-exported from `app/`, public path
  unchanged) and the History temp table is an egui-free private child module
  `app_state/history_removals.rs`; the state keeps a merged
  `active_timers_newest_first` view (running ∪ paused, creation id descending)
   rebuilt only in `reload_from_db`, so pause/resume never moves a card; `stopped_timers`
   is the VISIBLE History list and `reload_from_db` partitions freshly loaded stopped
   rows against the session temp vector so a reload never unhides a removal; tab
   dispatch in `tabs.rs`
    — selector row (sole tab title — the three inner tab headings were removed by the
    20261214 Task 3) plus Running (the initial-time HH/MM/SS input row → one wrapping
    action row with "New timer" then the 20261214 Task 5 "Pause all" button (thin
    `pause_all_button.rs` renderer, always present, disabled without RUNNING timers)
    → single merged active list rendered newest first), History
   (stopped cards ordered newest stop first — `stopped_at DESC, id DESC`, selected by a
   dedicated stopped-state SQL statement in `statements.rs`; reload-only ordering; per-card
   `Remove` hides a card into the session temp table and a conditional `Restore` row above
   the scroll area re-opens the confirm modal — rendering-level only, no DB rows are ever
   deleted; 20261214 Task 4) and
   Settings placeholder (Wave 5); `timer_card.rs` renders one
   card per stored timer with a visual hierarchy (restyled by the 20261214 Task 2
   batch) — primary live HH:MM:SS elapsed readout in the counter row (left) with the
   state-valid lifecycle glyph buttons ⏸/▶/⏹ right-aligned and vertically centered
   (28-point glyphs in 44-point min-size icon buttons, 8-point gap, tooltips and
   accessibility labels), secondary strong 20-point name + separator and 16-point
   human-UTC `From:`/`To:` timestamps (From always; To on stopped cards, `-`
   fallback), tertiary bottom action row in one `horizontal_wrapped` line — full-word
   `Info` first in every state (a details entry point, never a lifecycle action) plus
   `Remove` on Stopped cards only (20261214 Task 4) — sized from `style.rs`, the
  single source of text-size/spacing/window-sizing constants whose one-shot
  `apply` runs once in `TempusDeckApp::with_state` (boot, never per frame) and
  keeps default egui fonts, colors and theme; the initial-time creation input lives in
  `initial_time_draft.rs` (egui-free transient draft, never persisted, inline tests) and
  `initial_time_input.rs` (thin `DragValue` renderer), with the shell owning the draft
   across frames and resetting it only after a successful create/save/reload; `debounce.rs`
   gates clicks per `(timer id, DebounceAction)` — app-level `Transition(TimerAction)` /
   `OpenInfo` / `SaveDetails` / `RemoveHistoryTimer` (Task 4) keys leaving the domain
   `TimerAction` and its transition
    table untouched — plus independent global gates: creation (disables the
    three segment editors and "New timer" together, Task 1), the two Task 4
    Restore gates (prompt and confirmation, 300 ms each, never sharing a key) and the
    Task 5 Pause-all gate (`allow_pause_all`/`mark_pause_all_used`, same 300 ms window,
    never a sentinel timer id nor a `DebounceAction` key);
   user actions
   queue as `TabAction` (incl. `CreateTimer` carrying a copied `OffsetSegments`, `OpenInfo`
   and `SaveTimerDetails` carrying a click-time `TimerDetailsUpdate` copy, and the Task 4
   trio `RemoveHistoryTimer { timer_id }` / `OpenHistoryRestoreDialog` /
   `RestoreRemovedHistoryTimers`) and the
    shell drains them post-render through the extracted egui-free `action_drain` dispatcher
    (whose param object gained the dialog state; the History arms read no clock and
    reload at most once); Task 5 adds no `TabAction` variant — its `Pause all` button
    queues one existing `Apply(Pause)` per click-time `running_timers()` id in ascending
    persisted-creation (`ORDER BY id`) slice order — and the drain now returns the
    `repaint_required` accepted-change flag per the R18 matrix (accepted Create/Apply,
    row-moving Remove, nonempty Restore true; OpenInfo/SaveDetails/dialog-open and every
    rejected/stale/no-op/empty outcome false; OR-accumulated in queue order, never
    short-circuited);
   after the drain the shell has exactly TWO repaint call sites (Task 5 Q1 fix):
   one immediate `ctx.request_repaint()` iff the drain returned `repaint_required`, then
   the sole periodic `request_repaint_after(TICK_INTERVAL_MS)` (250ms) still guarded by
   `has_running_timers()` — so readouts tick and the debounce re-enable stays observable
   (Task 4), while a paused/stopped/empty frame without an accepted change requests
   nothing and an empty follow-up requests zero repaints (no busy-loop); sole Unix
   wall-clock call site
  (`clock.rs`; click gates use `debounce.rs`'s `Instant`, injectable in tests) and
  data-dir resolution (`data_dir.rs`); the per-timer info window (Wave 3 Task 2) lives in
  `info_window_state.rs` (egui-free `InfoWindows`/`InfoWindowSession`: at most one window
  per timer via the `BTreeMap` key, each holding a read-only `Timer` snapshot plus raw
  name/comment drafts and an inline save error, snapshots replaced only at action
  boundaries) and the thin renderers `info_window.rs` + `info_window_details.rs` (stable
   `("timer_info", id)` egui window identity, fixed R14 body order: Name/Comment editors →
   Save changes/Close row → inline error row → readonly From/To/Timezone/rate/cost (human
   UTC via `format_human_utc`; storage stays ISO) → complete pause/resume event list; in-app floating `egui::Window`, never a second native
  viewport); saving is the deferred explicit-Save flow: the renderer queues
  `SaveTimerDetails`, the drain calls `AppState::update_details` with no clock read, on
  success the session adopts the canonical reloaded drafts, on failure the window stays
  open, both raw drafts survive, the full `TimerUpdateError` text shows inline and one
  defensive reload runs; stop/pause/resume while open refresh the snapshot without closing
   or moving the window. Task 3 visibility is satisfied by the preserved Wave 2 rendering —
   running cards always show name + human-UTC start date (`From:`), stopped cards always
   show the end date (`To:`), and
   History rows stay fully readonly except name/comment, which are editable only through
   that row's info window (no inline card editors), and except the session-only
   Remove/Restore of the 20261214 Task 4 (temp-table visibility, never a DB edit);
   `style.rs` adds the four info-window
   metrics, the amended `CARD_HEIGHT_ESTIMATE` (208, spec R19), the four derived
   window-sizing aliases (R15 of the 20261214 Task 1 spec) and the single Task 4
   token `HISTORY_ACTION_SPACING` (8, R16 of the 20261214 Task 4 spec).
   Operator-feedback Task 1 (2026-12-14, branch `feat/operator-feedback-batch`) added
   `window_geometry.rs` (egui-free `WindowGeometry` value + versioned
   `v1,<w>,<h>,<x>,<y>` codec stored under settings key `window.geometry`, and
   `WindowGeometryStore` owning `SettingsRepository`: one boot `get` cached in memory,
   one `set` on clean exit only) and rewrote `window_sizing.rs` (egui-free
   `WindowOrientation`, fit DTOs, both orientation content formulas, the resize-guard
   base minima, the floor-then-monitor-cap-LAST pipeline and `launch_size` — restored
   size first, vertical content estimate as launch fallback). The shell's one-shot
   first frame restores the persisted geometry (never content-fitted) or fits content,
   sends `MinInnerSize` then `InnerSize`, caches every valid viewport snapshot in
   memory per frame (`capture_geometry_snapshot`, no repaint requests) and writes the
   last one once from `eframe::App::on_exit` (stderr on failure, crash = no write);
   `fit_window_to_content` plus the private `orientation` field is the reserved
   Wave 5 orientation-switch hook. Operator-feedback Task 4 (2026-12-14) added the
   session-scoped History Remove/Restore: the temp table is an in-memory
   `Vec<StoredTimer>` (`app_state/history_removals.rs` child module, fields private)
   constructed EMPTY at every app open before the boot reload, never persisted and
   NEVER a DB deletion or schema change; `reload_from_db` partitions loaded stopped
   rows so removals survive any reload; confirmed Restore drains temp (empty before
   the read), dedups, sorts stop-timestamp/id descending, then issues ONE
   reconciliation reload (its `StorageError` ignored — no new error surface);
   the shell owns the egui-free `HistoryRestoreDialogState`, renders the real
   `egui::Modal` confirm (`Restore <X> removed timers?`, Yes/No, backdrop/Escape
   cancel via `should_close()`, one-shot focus on No) between the info windows and
   the single drain, and its extracted `tempus_deck_app/window.rs` child holds the
    unchanged sizing/geometry helpers; Remove closes only that timer's info session
    (drafts discarded, no implicit save) and Restore never reopens it. Resize behavior
    and geometry persistence invariants were unchanged; the repaint arrangement was
    amended later by Task 5 (next paragraph).
    Operator-feedback Task 5 (2026-12-14) added the Running-tab `Pause all` button:
    a thin private `pause_all_button.rs` renderer in one wrapping action row beside
    `New timer`, always present, disabled (default `add_enabled` visuals) without
    RUNNING timers or while its independent global 300 ms gate is closed, the compound
    enabled predicate behind the named `pause_all_enabled` helper; an accepted click
    marks the gate, then queues one existing `Apply(Pause)` per click-time
    `running_timers()` id in ascending persisted-creation slice order — stale/duplicate
    Pauses error, roll back only that timer's transaction and the drain continues (no
    bulk path, no new `TabAction`/`DebounceAction`/style token; `app_state.rs` and
    `style.rs` untouched). Task 5 also carries the approved FULL Q1 fix (spec R17–R24):
    `ActionDrain::drain` returns the `repaint_required` accepted-change classification
    and the shell requests one immediate follow-up frame iff true — the two-site
    repaint rule above — while OpenInfo/SaveDetails/dialog-open stay deliberately
    excluded from same-frame visibility (R20). Q1 status: full fix implemented
    2026-12-14; operator confirmation pending (OP-T5-9) — container tests prove
    classification/wiring, not frame delivery.
    Wave 4 Task 2 added `checkpoint_store.rs` (egui-free `CheckpointStore`, no clock
    call, 300 s interval constant), the private `app_state/checkpointing.rs` +
    `app_state/geometry.rs` children, the shell-owned one-shot
    `crash_recovery_dialog_state.rs` rendered by `crash_recovery_dialog.rs`
    (`egui::Modal`, two independent 300 ms crash gates in `debounce.rs`, style token
    `CRASH_RECOVERY_DIALOG_SPACING`) and the orchestration child
    `tempus_deck_app/recovery.rs` (post-drain scheduling skipped while the prompt is
    open; `on_exit` clears before the geometry save).
    Wave 4 Task 3 implemented the exit-behavior setting and native-close flow:
    `exit_behavior.rs` (egui-free `ExitBehavior`/`ExitDirective`/`ExitBehaviorStore`,
    strict canonical codec `close`/`notify`/`pause_all`/`stop_all`, default `Notify`,
    one boot `get`, missing/malformed → one canonical `notify` upsert, cached reads
    and a second independent settings connection in the boot chain), the private
    `app_state/exit_behavior.rs` cached accessor, `exit_confirm_dialog_state.rs` +
    `exit_confirm_dialog.rs` (real `egui::Modal` id `exit_confirm_close`, exact two
    Body labels `Timers are still running.` / `Close TempusDeck?`, Close→Cancel
    wrapping row, one-shot Cancel focus, style token `EXIT_CONFIRM_DIALOG_SPACING`),
    two independent 300 ms `allow_exit_close`/`allow_exit_cancel` gates in
    `debounce.rs`, and the private `tempus_deck_app/exit.rs` child (CancelClose only
    for an intercepted request, post-drain authorized `ViewportCommand::Close`,
    per-id existing `Apply(Pause)`/`Apply(Stop)` batches in ascending
    persisted-creation slice order). Settings-tab controls remain Wave 5 — no
    setting UI was added.
    Planned: layout switching (Wave 5).
- `settings/` (planned, Wave 5) — the user's settings choices (segment visibility, layout
  orientation, exit behavior, hourly-rate defaults). Segment-visibility validation already
  lives in `time/`.

## Data Flow

1. User action (button) → domain method (`pause`, `resume`, `stop`) → state transition
   and new event in memory → `TimerRepository::apply_transition` writes the change and
   its event row in one step. Task 5's `Pause all` reuses this exact path: N queued
   `Apply(Pause)` actions (one per click-time RUNNING id), each with its own drain
   timestamp, persistence and reload.
2. Timestamps are written to SQLite at every state change; elapsed time is always
   recomputed from stored timestamps (app close/crash safe).
3. Crash checkpoint (Wave 4 Task 2 — final mechanism, decision D2): the egui-free
   `CheckpointStore` (owned privately by `AppState`, child `app_state/checkpointing.rs`)
   owns `CheckpointRepository` and performs the ONLY production checkpoint `load` at boot,
   before the window opens; it caches the startup decision — a row is stale iff
   `now - saved_at >= 300` seconds (equality is stale; a missing row or a negative diff is
   not) — and that cache is immutable for the process: it is the sole trigger for the
   one-shot crash-recovery modal. While RUNNING timers exist the shell calls one
   post-drain `save_checkpoint_if_due(display now)` per frame: the first RUNNING frame
   saves immediately (no five-minute blind spot) and later saves fire only when the
   in-memory attempt/retry baseline is at least 300 seconds old. The boot row seeds
   both baselines: `last_saved_at` (the last success) and `last_save_attempt_at`; a
   successful save advances both, while a failure advances only the attempt/retry
   baseline, so failed saves are throttled (at most one failed DB write per 300
   seconds; `Failed to save checkpoint: {error}` on stderr). Every saved row is a timestamp-only
   marker (`active_timer_id = None`, `snapshot_state = Running`, `saved_at = now`) — the
   persisted timer timestamps remain the sole source of elapsed time and timer state; the
   id/state columns are schema placeholders. Scheduling is suspended while the crash
   prompt is open. Clean exit (`eframe::App::on_exit`) unconditionally clears the row
   first (`Failed to clear checkpoint: {error}` on failure), then writes the window
   geometry — the sole clear site; a crash leaves the row, so a later boot whose row diff
   is at least 300 seconds shows the real `egui::Modal` (`crash_recovery_restore`) once:
   `Restore` keeps the already-reloaded timers exactly as persisted (no mutation, no
   clear) or `Pause all` queues one existing `Apply(Pause)` per click-time RUNNING id;
   Escape/backdrop keep timers running. Task 3's exit-behavior options must preserve this
   same `on_exit` clear for every accepted clean close.
4. Exit behavior (Wave 4 Task 3): at boot a SECOND independent settings connection
   feeds `ExitBehaviorStore` (one `get` on `exit.behavior`; a valid row wins, a
   missing/malformed row selects `Notify` and writes one canonical `notify` row)
   before the checkpoint connection; `with_state` copies the cached `ExitBehavior`
   before moving `AppState`. Each native close request evaluates the pure
   `(behavior, has_running_timers)` matrix: zero RUNNING timers always closes
   directly; otherwise `close` closes directly, `notify` cancels that request and
   shows the confirmation modal (Close confirms, Cancel/Escape/backdrop dismiss
   without a timer change), and `pause_all`/`stop_all` cancel and queue one existing
   `Apply(Pause)`/`Apply(Stop)` per request-time RUNNING id before the single drain.
   The deferred `ViewportCommand::Close` is sent only after the drain and both
   repaint sites; every accepted clean close then reaches the unchanged `on_exit`
   (checkpoint clear first, then the geometry write), while a cancelled Notify
   request reaches neither write. Paused/Stopped timers receive no action from the
   automatic options; stale/failed close-time Applies roll back per timer and the
   batch continues; there is no runtime DB reread of the setting (the cache wins
   until a successful `save`/restart).
5. UI reads in-memory `AppState` lists every frame (immediate mode); button clicks
   queue `TabActions` that the shell drains after rendering (after the open info
   windows and, when open, the History restore modal — Task 4) in a single drain
   returning the R18 `repaint_required` classification (Task 5). The shell then makes
   exactly two post-drain repaint requests: one immediate `ctx.request_repaint()` iff
   an accepted Create/Apply, row-moving History Remove or nonempty History Restore
   drained (never for OpenInfo/SaveDetails/dialog-open, rejected/stale/no-op or empty
   drains), then the sole periodic 250 ms request while a timer runs; a frame without
   an accepted change and without RUNNING timers requests nothing, so no busy-loop.
6. Window geometry: one `settings` `get` at boot (`window.geometry` row through
   `WindowGeometryStore`, construction is the sole read) drives restore-first launch
   sizing in `main.rs`/the shell; every frame caches the constrained viewport snapshot
   in memory; `on_exit` performs the single `set` write on clean shutdown only — a
   crash never writes, so the last clean-exit record stays the restore source.
7. History Remove/Restore (20261214 Task 4, IN-MEMORY ONLY): card `Remove` queues
   `RemoveHistoryTimer`, whose drain moves the visible stopped row into the
   `AppState` session temp vector — zero repository calls, DB rows stay untouched;
   every `reload_from_db()` partitions freshly loaded stopped rows against temp, so a
   hidden card cannot reappear and temp snapshots refresh from the DB. While temp is
   non-empty a `Restore` row renders above the History scroll; its click opens the
   shell's `egui::Modal` confirm (`Restore <X> removed timers?`) with live count, and
   Yes queues `RestoreRemovedHistoryTimers`: drain temp into the visible list (dedup,
   stop-timestamp/id-descending sort, temp emptied BEFORE the read) then ONE
   reconciliation reload; No/Escape/backdrop cancel and keep temp. The temp vector is
   empty at every app open BY CONSTRUCTION — no persisted removed ids, no shutdown
   cleanup, no schema/SQL change — so a restart re-shows every persisted stopped row.
8. Recovery data flow end to end (Wave 4 Tasks 1–4). The three mechanisms above
   compose into one recovery timeline; the persisted timer timestamps are always
   the sole source of elapsed time and timer state (items 2–4 carry the details):
   - **Boot (clean or after a crash):** `main.rs::boot_app_state` loads every
     timer from SQLite, so every non-stopped timer recomputes its elapsed from
     the persisted timestamps before the window opens (item 2 — close/reopen
     loses nothing); the same boot chain performs the single checkpoint load
     (stale iff `now - saved_at >= 300` — item 3) and the single `exit.behavior`
     read/default write (item 4).
   - **Previous session crashed:** the stale row arms the one-shot crash modal
     before the window opens — Restore keeps the reloaded timers exactly as
     persisted or Pause all queues the existing per-id `Apply(Pause)` (item 3);
     the elapsed readouts are already correct from timestamps with no restore
     action needed.
   - **Clean close:** a close request evaluates the exit matrix (item 4);
     `pause_all`/`stop_all` reuse the per-id `Apply` drain path (item 1); the
     deferred `ViewportCommand::Close` is sent after the drain, and every
     accepted clean close reaches `on_exit`, which clears the checkpoint BEFORE
     the geometry write (item 3) — no stale row survives a clean exit.
   - **Kill/crash mid-session:** `on_exit` never runs, the last checkpoint row
     stays, and the next boot re-enters this flow at the stale-row modal above.

## Boundary Rules

- The domain layer must not depend on egui or rusqlite types (testable in isolation).
- Domain `Timer` fields stay private; state changes only through its transition methods.
- Persistence writes a domain `Timer` (`TimerRepository::save`, `apply_transition`) and reads
  timers back by rehydrating a `TimerRecord` (`timer_reader.rs` → `Timer::from_record`), returning
  `StoredTimer`; SQL text encoding lives only in `persistence/`.
- UI never mutates the database directly — always through the persistence interface.
- Timezone: captured per timer at start; running timers keep their initial timezone
  even if the machine's timezone changes.

## Critical Paths

- Timer lifecycle correctness (state machine + event recording) — implemented in Wave 1;
  exercised by Wave 3 UI.
- Crash/close recovery (checkpoint + recompute) — storage in Wave 1; checkpoint
  scheduling and the one-shot recovery modal implemented in Wave 4 Task 2; Task 3
  close behavior (exit-behavior matrix, CancelClose interception and post-drain
  authorized close) implemented in Wave 4 Task 3, preserving the same `on_exit`
  clear for every accepted clean close. Wave 4 Task 4 locked the flow with
  reopen-recompute, injected-time checkpoint-lifecycle and AppState boot-decision
  tests.
- Settings invariants (segments never both hidden; rate immutability) — segment rule
  implemented in Wave 1; settings UI in Wave 5.

## Working Notes for AI Agents

- Tests live beside the code: inline `#[cfg(test)] mod tests` at the bottom of most files, the
  `#[path]` files `src/domain/timer_*_tests.rs` and `src/app/*_tests.rs` — including
  `src/app/debounce_tests.rs` (the generalized debounce-key gate tests split out of
  `debounce.rs`) and `src/app/info_window_lifecycle_tests.rs` (a nested `#[path]` child
  declared from `info_window_state_tests.rs`) — and in-memory SQLite tests under
  `src/persistence/tests/` (`timer_round_trip_tests.rs` is the end-to-end usage example).
- New items keep the Boundary Rules above: declare `mod` + `pub use` in the owning `mod.rs`,
  put validation in `domain/`/`time/` and SQL text only in `persistence/`.
- Gate: any `src/` change must pass the container harness `scripts/dev-checks.sh` (fmt-check,
  check, test, clippy). The host has no Cargo — see `docs/build.md`.
- Repaint cadence rule (replaced by the 20261214 Task 5 full Q1 fix): the single
  post-render drain returns `repaint_required` (R18 matrix) and the shell has exactly
  TWO post-drain repaint call sites, in order: one `ctx.request_repaint()` iff
  `repaint_required` is true, then the sole `request_repaint_after(TICK_INTERVAL_MS)`
  still guarded by `AppState::has_running_timers()`. Never request an immediate repaint
  for OpenInfo/SaveTimerDetails/OpenHistoryRestoreDialog, rejected/stale/no-op actions
  or an empty drain; apart from that accepted-change immediate request,
  paused/stopped/empty frames stay input-driven, and an empty follow-up frame requests
  zero repaints (cannot busy-loop). Conventions detail:
  `docs/egui-ui-conventions.md` §6.
- Debounce rule: `DebounceClock` gates every click — keyed per (timer id, action) plus
  independent global gates (creation, the two Task 4 History Restore prompt/confirm
  gates, the Task 5 Pause-all gate, the two Wave 4 Task 2 crash-modal gates and the two
  Wave 4 Task 3 exit-modal gates, never sharing a key; full list:
  `docs/egui-ui-conventions.md` §5), 300 ms window; pattern:
   check `allow` → render enabled/disabled → on click `mark_used` then queue the action.
- Exit behavior rule (Wave 4 Task 3): close interception lives in the private
  `tempus_deck_app/exit.rs` child; `allowed_to_close` guards the programmatic Close;
  the setting is read once at boot and persisted only at boot default materialization
  or an explicit `save` (Wave 5 UI); the sole checkpoint clear remains `on_exit`
  (every accepted clean close reaches it, a cancelled Notify request does not).
- History Remove/Restore rule (20261214 Task 4): the temp table is in-memory session
  state ONLY — DB rows are never deleted or updated by Remove/Restore, temp is empty at
  every app open by construction (cleanup-on-app-open policy: no persisted ids, no
  shutdown cleanup), reloads partition (never unhide), and Restore is drain → dedup →
  sort → one reconciliation reload. Remove closes only the hidden timer's info window;
  Restore never reopens one. Conventions detail: `docs/egui-ui-conventions.md` §13.
- Style rule: all text sizes, card spacing and window-sizing values are `app/style.rs`
  constants — no hard-coded
  sizes in rendering files; `style::apply` mutates only `text_styles` once per app lifetime;
  card hierarchy: primary elapsed readout, secondary name/dates, tertiary buttons.
- Window sizing rule (rewritten by the 20261214 Task 1 batch): user geometry persists —
  the `window.geometry` settings record (`v1,<w>,<h>,<x>,<y>`, logical points) is read
  ONCE at boot and written ONCE on clean exit (`on_exit`, stderr on failure); launch
  restores the persisted inner size + outer position through `window_sizing::launch_size`
  and falls back to the vertical content estimate only when no valid record exists
  (constants in `style.rs`, incl. the four R15 aliases); the shell's one-shot first
  frame constrains the target (orientation floor first, monitor cap LAST — cap wins,
  read `input.viewport().monitor_size`, no retry on `None`) and sends
  `ViewportCommand::MinInnerSize` then `InnerSize`; later frames, tab switches and
  timer actions never auto-resize, so user resizes survive to the next run. The
  reusable `fit_window_to_content` + `orientation` field is the Wave 5
  orientation-switch hook (both mode formulas and guards exist and are tested; no
  switch/UI in Task 1).
- No per-frame DB reads: repositories are queried only at boot and on `reload_from_db()`
  after state changes or error recovery; frames read in-memory lists only.
- Clock discipline: one display `now_unix()` per frame, plus one per drained Create/Apply;
  OpenInfo/Save and the three History Remove/Restore actions read no clock; `clock.rs`
  remains the sole `SystemTime::now()` call site.
