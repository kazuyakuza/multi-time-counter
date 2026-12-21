# Architecture

> **Status (Wave 4 complete — reopen recompute, crash checkpoint and the exit-behavior
> close flow; Wave 5 Task 1 complete — the Settings tab UI with dual portable-file +
> SQLite persistence implemented and tested; Wave 5 Task 2 complete — the stored layout
> orientation applies to the whole app: boot init from the cached settings, one window
> re-fit per accepted orientation switch, and per-orientation containers in all three
> tabs, implemented and tested; Wave 5 Task 3 complete — the per-timer hourly rate
> captured at creation: mode OFF or unchecked stores no rate, the rate is immutable
> after start, and rated timers carry a live rate/total row on the card, implemented
> and container-tested, Wave 5 Task 4 complete — the settings invariants audited and
> locked by existing tests (never-both-hidden, rate immutability, mode-toggle rate
> preservation), the portable-test fixture hygiene fixed, and the architecture/structure
> docs audited):** the timer
> domain model, time helpers, SQLite persistence
> core and the `app/` egui shell are implemented and unit-tested — shell, three tabs
> (Running / History / Settings — Settings is the real tab since Wave 5 Task 1), timer
> cards with state-valid debounced actions, live
> ticking via the running-only cadence plus the 20261214 Task 5 accepted-change
> immediate repaint, the initial-time (backdating) creation input, and the
> per-timer info window (name/comment editing in every state; all other data readonly,
> especially once stopped). The settings module (`settings/`) is implemented (Wave 5
> Task 1) and its per-timer hourly-rate behavior (Task 3) is implemented — creation-time
> rate capture with the live card rate/total row; Windows GUI operator evidence stays
> PENDING (OP-T3-1..5, Task 4). Windows packaging
> remains planned. Scope source of truth: `brief.md`.

Contents: [Module Map](#module-map-src) · [Data Flow](#data-flow) · [Boundary Rules](#boundary-rules) · [Critical Paths](#critical-paths) · [Working Notes](#working-notes-for-ai-agents)

## Module Map (src/)

Crate `tempusdeck`. `src/lib.rs` exposes `app`, `domain`, `persistence`, `settings` and `time`.
`src/main.rs` is the binary entry point: it boots the app state (data dir → database
path → timer connection/repository → settings connection/repository → window-geometry
store single boot read → app-settings connection/repository (independent second settings
connection) → portable settings path resolution (exe directory first, `%APPDATA%\TempusDeck`
fallback) → `AppSettingsStore::boot` (one portable read + six SQLite `get`s, per-field
file > DB > default, zero boot writes — the Wave 4 Task 3 `ExitBehaviorStore` boot site
was REPLACED by this, not duplicated; Wave 5 Task 1) → checkpoint connection/repository →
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
- `app/` (implemented; Wave 2 shell + Wave 3 Tasks 1–4 + 20261214 feedback batch + Wave 4 Tasks 1–4 + Wave 5 Tasks 1–3) — egui shell: boot wiring in `main.rs` (before
  `run_native`),
  egui-free `AppState` over the repositories with `create_timer` (creation IS start;
  validates the initial-time `OffsetSegments` into an `InitialOffset` that backdates the
  start) and the Wave 5 Task 3 rated path `create_rated_timer` (private child
  `app_state/creation.rs` — `create_timer` keeps its signature by delegating with
  `TimerCreation::without_rate`; the rated path passes the caller's click-time
  `hourly_rate: Option<f64>` decision to `Timer::start`, which validates it at the domain
  boundary; nothing auto-fills from settings), `apply` (transition), `update_details` (name/comment-only edit; reloads once on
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
   Settings tab IMPLEMENTED in Wave 5 Task 1 (`tabs.rs` selector row stays the sole tab
   title; `render_settings_tab` delegates to `settings_tab.rs` — the vertical arrangement renders one vertical
   `egui::ScrollArea` with the fixed section order Time display → Layout → Exit behavior
   → Hourly rate → inline save-error row (when present) → About always last, the single
   read-only line `TempusDeck v<CARGO_PKG_VERSION>` via `env!("CARGO_PKG_VERSION")`;
   rows rendered by `settings_choice_controls.rs` (HH/SS toggles with the never-both-hidden
   invariant enforced BOTH in the UI enabled matrix and through `SegmentVisibility`) and
   `settings_hourly_rate.rs` (mode checkbox + conditional symbol/rate drafts + explicit
   Save; editing never persists, only Save queues); shell-owned egui-free
   `settings_session.rs` holds the drafts and the one inline error; every accepted change
   queues the new `TabAction::UpdateSettings { update }` — the `TabAction` enum itself was
   extracted to `tab_action.rs` (re-exported through `tabs.rs`) with `tabs.rs` staying the
   dispatch point; Wave 5 Task 2 APPLIED the orientation whole-app: `with_state` seeds the
    shell's private `orientation` from the cached `AppSettings` and `TabView` carries a
    read-only copy — the card containers moved to the private child `tabs/card_lists.rs` and
    dispatch per orientation (Vertical = the unchanged stacked `ScrollArea::vertical`;
    Horizontal = the SAME cards in ONE non-wrapped row inside `ScrollArea::both`, matching the
    frozen `row_width` basis, empty-state labels kept inside the scroll area and the
    creation/action/Restore rows outside every container), and Settings dispatches too: the
    Task 1 vertical form byte-identical, the Horizontal form one `horizontal_wrapped` row of
    self-contained vertical section columns inside `ScrollArea::both`, each at least
    `CARD_WIDTH_TARGET` wide, About right-most/last, the error column only while an error is
    present (DT2-1) — identical content, order, labels and gates in both arrangements, zero
    new `style.rs` tokens, no per-orientation fork); `timer_card.rs` renders one
   card per stored timer with a visual hierarchy (restyled by the 20261214 Task 2
    batch) — primary live HH:MM:SS elapsed readout in the counter row (left; since Wave 5
     Task 1 formatted through the cached `SegmentVisibility` passed by `tabs/card_lists.rs::render_cards`
    into every Running AND History card — hidden segments omitted, the `--:--:--` error
    placeholder unchanged) with the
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
    never a sentinel timer id nor a `DebounceAction` key), the two Wave 4 Task 2 crash
    gates, the two Wave 4 Task 3 exit-modal gates and — Wave 5 Task 1, declared in the
    private child `debounce/settings.rs` — FIVE independent settings gates
    (`allow_segment_visibility`, `allow_layout_orientation`, `allow_exit_behavior_setting`
    — distinct from the exit-modal Close/Cancel gates — `allow_hourly_rate_mode` and
    `allow_hourly_rate_defaults`, all on the same 300 ms window, mutually independent and
    independent of every pre-existing gate; the symbol/rate editors are never gated, only
    accepted clicks and the explicit Save mark their gate);
   user actions
   queue as `TabAction` (incl. `CreateTimer` carrying a copied `OffsetSegments`, `OpenInfo`
   and `SaveTimerDetails` carrying a click-time `TimerDetailsUpdate` copy, the Task 4
   trio `RemoveHistoryTimer { timer_id }` / `OpenHistoryRestoreDialog` /
   `RestoreRemovedHistoryTimers`, and the Wave 5 Task 1 `UpdateSettings { update }` carrying
   a click-time `SettingsUpdate` copy) and the
    shell drains them post-render through the extracted egui-free `action_drain` dispatcher
    (whose param object gained the dialog state and — Wave 5 Task 1 — the `settings_session`
    borrow plus the shell's cached `ExitBehavior` copy; the History arms read no clock and
    reload at most once; the settings child arm `action_drain/settings.rs` persists the
    granular update through `AppState` — success refreshes the cached exit copy and clears
    the inline error, failure records the full `SettingsError` text inline; BOTH outcomes
    request the §6 follow-up repaint and neither reads a clock, reloads timers nor retries;
     Wave 5 Task 2 gave the param object the `orientation_switch: Option<WindowOrientation>`
     report field — set ONLY on a successful `LayoutOrientation` save, behind the
     single-section guard `if orientation_update.is_some()` so a later successful
     non-orientation update in the same drain never overwrites the report (caller-approved
     success-arm amendment), and `reload_on_error`/`synchronize_info_windows` moved VERBATIM
     to the new private `action_drain/info_sync.rs` child for the file cap); the shell
     consumes the report immediately after the drain via
     `tempus_deck_app/window.rs::apply_orientation_switch` — the ONLY runtime mutation of
     `self.orientation` and the single non-boot `fit_window_to_content` site (assign + one
     fit on `Some(new)`, nothing on `None`), and the drain's already-classified follow-up
     frame re-renders all three tabs in the new arrangement; Task 5 adds no `TabAction` variant — its `Pause all` button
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
    `fit_window_to_content` plus the private `orientation` field was the reserved
    Wave 5 orientation-switch hook — IMPLEMENTED in Wave 5 Task 2: the shell's
    `apply_orientation_switch` consumes the drain's accepted switch report once per change
    (the single non-boot fit site; Data Flow item 10 and the Window sizing rule below).
    Operator-feedback Task 4 (2026-12-14) added the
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
    sizing/geometry helpers (`apply_orientation_switch` added there by Wave 5 Task 2); Remove closes only that timer's info session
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
    persisted-creation slice order). (The Task 3 store description above is historical:
    Wave 5 Task 1 moved `ExitBehavior` + codec into `settings/` — re-exported through
    `app/exit_behavior.rs`, which keeps only the close-directive matrix — and REPLACED
    `ExitBehaviorStore` with the unified `AppSettingsStore`, deliberately removing the
    boot `notify` materialization: boot now performs ZERO settings writes; the close
    matrix, interception and modal flow are unchanged.)
    Wave 5 Task 1 implemented the Settings tab UI and its dual file+SQLite persistence;
    Wave 5 Task 2 applied the stored layout orientation to the whole app (boot init from the
    cached settings, one re-fit per accepted switch, per-orientation containers in all three
    tabs, zero new style tokens); Wave 5 Task 3 implemented the per-timer hourly-rate
    behavior at creation: while the hourly-rate MODE is enabled the Running tab renders a
    conditional creation rate row (checkbox `Hourly rate` + read-only cached default symbol
    + `DragValue` pre-filled from the default and checked at boot — `creation_rate_input.rs`;
    the row's controls reuse the SINGLE creation gate, no new gates, and the row is entirely
    absent while the mode is off), the shell-owned egui-free `CreationRateDraft`
    (`creation_rate_draft.rs`, seeded at boot, amount-only reconcile on a successful
    defaults save, both creation drafts reset ONLY after a full create/save/reload success)
    is copied at click time into `TabAction::CreateTimer { initial_segments, hourly_rate }`
    and drained through the `TimerCreation` DTO into `create_rated_timer`. Mode OFF (the
    default) or an unchecked box stores NO rate — an unrated timer shows no rate/cost
    content anywhere even while the mode stays enabled — and the stored rate is IMMUTABLE
    after start (the domain exposes no rate mutator; enabling/disabling the mode never
    removes rates from running or historical timers). Rated cards show one read-only live
    `Rate: ¤ 25.00/h — Total: ¤ 12.50` row immediately after the `From:` timestamp
    (`card_rate_row.rs`: total = rate × counted time through the REUSED `counted_cost` —
    running recomputes per frame, paused/stopped stay frozen on the counted total;
    `Total: unavailable` on cost absence/error), the display symbol is the CACHED default
    money symbol (D1: no per-timer symbol is stored, `currency_symbol` stays NULL, symbol
    changes never alter stored amounts), and the info-window rate/cost rows are unchanged
    (D2). Zero new style tokens and zero domain/persistence/settings-schema changes; the
    two shell view helpers moved VERBATIM to the new private `tempus_deck_app/views.rs`
    child for the 200-line cap (§6.1 contingency).
- `settings/` (implemented; Wave 5 Task 1) — egui-free, UI-independent unified settings
  module (never imports `app/`, owns no timer repository, reads no clock): the resolved
  `AppSettings` snapshot (segment visibility, layout orientation, exit behavior, hourly-rate
  mode + validated `HourlyRateDefaults` `¤`/0.0 defaults), the five-variant granular
  `SettingsUpdate`, strict scalar codecs + six logical key constants shared by BOTH
  persistence backends (`time.segment_visibility`, `layout.orientation`, `exit.behavior`,
  `hourly_rate.mode`, `hourly_rate.default_symbol`, `hourly_rate.default_rate`), the
  portable-file backend (D1/D2: `tempusdeck-settings.txt` beside the executable —
  `current_exe` directory first, `%APPDATA%\TempusDeck` fallback, `./` last; versioned
  `key=value` text whose FIRST line must be exactly `version=1` or the whole file is
  rejected; first-`=` split keeps values verbatim, unknown/malformed lines ignored,
  duplicate keys last-wins, LF/CRLF read with LF canonical write; writes are complete
  snapshots via temp-file + rename), and the single cached `AppSettingsStore`: `boot`
  resolves per field portable-file > SQLite > default with ZERO boot writes (D3 — the old
  eager `notify` upsert is gone; a portable read failure is non-fatal stderr, a DB read
  failure is boot-fatal `BootError::Settings`), and the single `update` save writes the
  FILE first, then the six DB rows, committing the in-memory cache only after BOTH
  succeed (D4 — no transaction/retry/rollback claimed; recovery is the next successful
  save or a restart, where the higher-precedence file converges the system; typed
  `SettingsError` texts `portable settings write failure: …` /
  `database settings write failure: …` / `database settings read failure: …` reach the
  Settings tab as one inline error row). Segment-visibility validation stays in `time/`;
  `LayoutOrientation` is the shared orientation (`window_sizing` re-exports it as
  `WindowOrientation`). Egui-free tests live under `src/settings/*_tests.rs` over real
  in-memory SQLite and real files in unique `target/settings-tests/` directories (each
  directory is cleared best-effort at creation — stale-fixture self-healing against PID
  reuse across container runs, Wave 5 Task 4).

## Data Flow

1. User action (button) → domain method (`pause`, `resume`, `stop`) → state transition
   and new event in memory → `TimerRepository::apply_transition` writes the change and
   its event row in one step. Task 5's `Pause all` reuses this exact path: N queued
   `Apply(Pause)` actions (one per click-time RUNNING id), each with its own drain
   timestamp, persistence and reload. Creation carries the per-timer rate decision (Wave 5
   Task 3): `New timer` queues `TabAction::CreateTimer { initial_segments, hourly_rate }`
   with the click-time copy of the shell `CreationRateDraft` — the payload is `None`
   whenever the hourly-rate mode is off or the checkbox is unchecked
   (`resolved_rate_for_mode`) — the drain wraps it in the egui-free `TimerCreation` DTO
   and calls `AppState::create_rated_timer`, which builds the `TimerStartRequest` with
   that rate, lets `Timer::start` validate it at the domain boundary, saves once and
   reloads; the rate is immutable afterwards (no domain or persistence rate mutator
   exists; `currency_symbol` stays NULL — D1).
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
4. Exit behavior (Wave 4 Task 3; store unified in Wave 5 Task 1): at boot the SECOND
   independent settings connection feeds the unified `AppSettingsStore` together with the
   portable file (per-field file > DB > default resolution of `exit.behavior` — a valid
   row or file value wins with NO write; a missing/malformed value simply resolves to
   `Notify`, the old canonical-`notify` upsert was removed — zero boot writes; see item 9)
   before the checkpoint connection; `with_state` copies the cached `ExitBehavior`
   before moving `AppState`, and the settings drain arm refreshes that copy after every
   successful exit-behavior save (still no close-time DB read). Each native close request evaluates the pure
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
   returning the R18 `repaint_required` classification (Task 5; since Wave 5 Task 2 the same
    `drain_actions` step then consumes an accepted `orientation_switch` — item 10). The shell then makes
   exactly two post-drain repaint requests: one immediate `ctx.request_repaint()` iff
   an accepted Create/Apply, row-moving History Remove, nonempty History Restore or a
   drained settings `UpdateSettings` (success OR failure — success changes resolved
   state, failure changes the inline error) occurred (never for
   OpenInfo/SaveDetails/dialog-open, rejected/stale/no-op or empty drains), then the
   sole periodic 250 ms request while a timer runs; a frame without an accepted change
   and without RUNNING timers requests nothing, so no busy-loop.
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
      (stale iff `now - saved_at >= 300` — item 3) and the single zero-write
      settings resolution (item 9).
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
9. Settings dual persistence (Wave 5 Task 1, decisions D1–D4): a Settings-tab control
   click passes its gate, re-validates (segment invariant via `SegmentVisibility`), marks
   the gate, clears the inline error and queues one copied `TabAction::UpdateSettings`;
   the renderer NEVER touches a store, file or DB. At boot `AppSettingsStore::boot` reads
   the portable `tempusdeck-settings.txt` beside the exe (missing → contributes nothing;
   I/O error → non-fatal stderr, contributes nothing) plus the six `settings` rows (a DB
   read error is boot-fatal), resolving every field file > DB > `AppSettings::default()`
   with ZERO writes, then caches the snapshot — frames and the close flow only ever read
   that cache (no per-frame DB/file IO anywhere). The single save path runs in the drain:
   clone the cache, apply the one granular update, write the COMPLETE file snapshot
   (temp + rename, LF, `version=1` header), then write the six DB rows, and commit the
   cache ONLY after both backends succeed. A failure returns the typed `SettingsError`
   text to the inline session error row, leaves cache/drafts/exit copy untouched, and
   still requests the follow-up frame; there is no transaction, retry or rollback — the
   file-then-DB order makes the next boot converge (the higher-precedence file wins over
   a possibly-stale DB) and the next successful save rewrites both. Only a successful
   hourly-defaults save reconciles the shell-owned drafts to the canonical saved values —
   since Wave 5 Task 3 that success additionally follows the creation-rate draft with the
   new default AMOUNT (`reconcile_rate`; the checked flag untouched) via the shared
   `cached_default_rate_amount` read, and a successful create resets BOTH creation drafts
   (initial time to 00:00:00, rate decision to checked + the current default) while a
   failed create preserves both; mode/segment/orientation/exit saves never touch the
   creation draft, and enabling/disabling the mode never adds or removes stored per-timer
   rate data.
   `window.geometry` stays solely owned by `WindowGeometryStore` — not part of
   `AppSettings`.
10. Layout orientation application (Wave 5 Task 2): `with_state` initializes the shell's
    private `orientation` from the cached resolved `AppSettings` (boot-only read; `Vertical`
    is only the no-source default) and `TabView`/`SettingsTabView` render from a read-only
    copy of the shell field, never from the settings cache, so shell and arrangement cannot
    disagree mid-frame. A layout radio click passes the existing 300 ms orientation gate and
    queues `TabAction::UpdateSettings { LayoutOrientation }` (an already-selected radio queues
    nothing); the drain persists it through the item-9 dual save and ONLY after the complete
    save succeeds reports the value through `ActionDrain.orientation_switch`. Immediately
    after the drain, `tempus_deck_app/window.rs::apply_orientation_switch` consumes the report
    once: assign `self.orientation`, then call `fit_window_to_content` through the frozen hook
    — `content_size(self.orientation, timer_counts())` → floor at the orientation base minimum
    → monitor cap LAST (`None` sends the uncapped value once, never polled/retried) →
    `MinInnerSize` then `InnerSize`. The drain's follow-up frame re-renders Running, History
    AND Settings in the new arrangement (same cards, sections, order and empty labels; only
    containers change). A failed save or no-op click reports `None`: no shell mutation, no
    viewport command, the existing inline error row appears instead. This re-fit is the ONLY
    non-boot/launch resize: later frames, tab switches and timer actions never auto-resize;
    geometry capture and the clean-exit `window.geometry` write operate on whichever
    orientation is active, and a user resize after the fit survives to the next run; launch
    precedence stays restored-geometry-first with the unchanged vertical fallback formula.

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
  implemented in Wave 1 and enforced a second time through the Wave 5 Task 1 Settings tab
  (UI enabled matrix + `SegmentVisibility` re-validation + strict codecs rejecting
  both-hidden storage text); the Settings tab UI (visibility, orientation value, exit
  behavior, hourly defaults, About) is implemented in Wave 5 Task 1; per-timer rate
  immutability was IMPLEMENTED in Wave 5 Task 3: the rate decision is captured once at
  creation and `Timer::start` is its only writer (no rate mutator exists in domain or
  persistence — statically proven in review), the mode toggle never removes stored rate
  data, and an unrated timer carries no rate content anywhere (container evidence:
  `app_state_creation_tests`, `creation_rate_draft_tests`, `action_drain_creation_tests`,
  `card_rate_row_tests`, `action_drain/settings_rate_tests` + the untouched
  domain/persistence round-trip suites). Wave 5 Task 4 audit cites the exact invariant
  tests — never-both-hidden: the `segment_visibility.rs` inline tests,
  `settings_codec_tests.rs::segment_codec_round_trips_every_valid_state_and_rejects_both_hidden`
  and `settings_choice_controls_tests.rs::segment_toggle_enabled_matrix_never_allows_both_hidden`;
  rate immutability: `timer_editability_tests.rs::rename_and_comment_leave_rate_timezone_and_events_untouched_while_running`
  plus the `timer_transitions.rs` full-lifecycle rate assertion,
  `persistence/tests/timer_details_update_tests.rs` (name/comment-only writes) and
  `app_state_creation_tests.rs`; mode-toggle preservation:
  `action_drain/settings_rate_tests.rs::hourly_mode_toggle_preserves_existing_timer_rates`
  and `::mode_toggle_never_touches_the_creation_draft`; operator GUI confirmation stays PENDING
  (OP-T3-1..5).

## Working Notes for AI Agents

- Tests live beside the code: inline `#[cfg(test)] mod tests` at the bottom of most files, the
  `#[path]` files `src/domain/timer_*_tests.rs` and `src/app/*_tests.rs` — including
  `src/app/debounce_tests.rs` (the generalized debounce-key gate tests split out of
  `debounce.rs`) and `src/app/info_window_lifecycle_tests.rs` (a nested `#[path]` child
  declared from `info_window_state_tests.rs`) — in-memory SQLite tests under
  `src/persistence/tests/` (`timer_round_trip_tests.rs` is the end-to-end usage example),
  and the Wave 5 Task 1 settings tests declared `#[path]` from their production owners:
  `src/settings/*_tests.rs` (eight files over real in-memory SQLite + real portable files
  in unique gitignored `target/settings-tests/` dirs via the test-only `test_helpers`
  module; the store scenarios split `app_settings_store_tests.rs` +
  `app_settings_store_failure_tests.rs` for the 200-line cap) and the egui-free app-side
  `src/app/settings_session_tests.rs`, `src/app/settings_choice_controls_tests.rs`,
  `src/app/debounce/settings_tests.rs`, `src/app/action_drain/settings_tests.rs` +
  `settings_rate_tests.rs` + Wave 5 Task 2's cap-forced `orientation_switch_tests.rs` (4 switch-report scenarios) and the shared-fixture extraction `settings_test_helpers.rs` (all `#[path]` children of `action_drain/settings.rs`; the `action_drain_repaint_extra_tests.rs` nested child is the
  file-cap split of relocated repaint tests; `tabs/card_lists.rs` carries exactly one egui-free inline test pinning the two empty-state label texts; `settings_tab.rs` and `settings_hourly_rate.rs`
  are untested renderers by design).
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
  gates, the Task 5 Pause-all gate, the two Wave 4 Task 2 crash-modal gates, the two
  Wave 4 Task 3 exit-modal gates and the five Wave 5 Task 1 settings gates — segment
  visibility, layout orientation, exit-behavior SETTING (never sharing a key with the
  exit-modal gates), hourly-rate mode and hourly-rate defaults, all declared in the
  private `debounce/settings.rs` child and never sharing a key with each other or any
  pre-existing gate; full list:
  `docs/egui-ui-conventions.md` §5), 300 ms window; pattern:
   check `allow` → render enabled/disabled → on click `mark_used` then queue the action.
- Exit behavior rule (Wave 4 Task 3; store unified in Wave 5 Task 1): close interception
  lives in the private `tempus_deck_app/exit.rs` child; `allowed_to_close` guards the
  programmatic Close; the setting is resolved ONCE at boot through `AppSettingsStore`
  (per-field portable file > DB > default) with NO boot write at all (the old default-`notify`
  materialization is deliberately gone — a valid portable exit value can never be
  overwritten by a default), is persisted only by a UI-initiated settings save (the single
  dual-write `update`, file then DB), and the shell's cached copy refreshes only after a
  successful drained save — never a close-time DB read; the sole checkpoint clear remains
  `on_exit` (every accepted clean close reaches it, a cancelled Notify request does not).
- History Remove/Restore rule (20261214 Task 4): the temp table is in-memory session
  state ONLY — DB rows are never deleted or updated by Remove/Restore, temp is empty at
  every app open by construction (cleanup-on-app-open policy: no persisted ids, no
  shutdown cleanup), reloads partition (never unhide), and Restore is drain → dedup →
  sort → one reconciliation reload. Remove closes only the hidden timer's info window;
  Restore never reopens one. Conventions detail: `docs/egui-ui-conventions.md` §13.
- Style rule: all text sizes, card spacing and window-sizing values are `app/style.rs`
  constants — no hard-coded
  sizes in rendering files; `style::apply` mutates only `text_styles` once per app lifetime;
  card hierarchy: primary elapsed readout, secondary name/dates, tertiary buttons. Wave 5
  Task 1 adds the single visual token `SETTINGS_SECTION_SPACING` 12 (Settings-tab fixed
  sections); the hourly-rate decimals/drag-speed constants are BEHAVIOR constants living
  in `settings_hourly_rate.rs`, not style tokens.
- Window sizing rule (rewritten by the 20261214 Task 1 batch): user geometry persists —
  the `window.geometry` settings record (`v1,<w>,<h>,<x>,<y>`, logical points) is read
  ONCE at boot and written ONCE on clean exit (`on_exit`, stderr on failure); launch
  restores the persisted inner size + outer position through `window_sizing::launch_size`
  and falls back to the vertical content estimate only when no valid record exists
  (constants in `style.rs`, incl. the four R15 aliases); the shell's one-shot first
  frame constrains the target (orientation floor first, monitor cap LAST — cap wins,
  read `input.viewport().monitor_size`, no retry on `None`) and sends
  `ViewportCommand::MinInnerSize` then `InnerSize`; later frames, tab switches and
  timer actions never auto-resize, so user resizes survive to the next run; the sole non-boot/launch resize is the implemented Wave 5 Task 2 orientation re-fit. The
   reusable `fit_window_to_content` + `orientation` field is now the APPLIED Wave 5
   orientation switch — implemented (both mode formulas and guards are frozen and tested; both
   `LayoutOrientation` values are selectable/persisted since Wave 5 Task 1; the
   shell `orientation` boots from the cached `AppSettings` and one accepted drained
   `LayoutOrientation` save assigns it and calls `fit_window_to_content` EXACTLY ONCE via
   `tempus_deck_app/window.rs::apply_orientation_switch` (monitor cap-last, `None` uncapped,
   never retried — reused frozen); failed saves and no-op radio clicks fit nothing; geometry
   persistence and the restore-first launch precedence are unchanged).
- No per-frame DB reads: repositories are queried only at boot and on `reload_from_db()`
  after state changes or error recovery; frames read in-memory lists only. Settings follow
  the same rule through `AppSettingsStore`: reads are boot-only (the cached snapshot serves
  every frame incl. the Settings tab and the close flow) and writes happen ONLY on a
  drain-handled accepted change (save-on-change, dual file + DB) — never per frame and
  never on an editor keystroke/drag.
- Clock discipline: one display `now_unix()` per frame, plus one per drained Create/Apply;
  OpenInfo/Save and the three History Remove/Restore actions read no clock; `clock.rs`
  remains the sole `SystemTime::now()` call site.
