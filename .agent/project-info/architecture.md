# Architecture

> **Status (Wave 3 complete):** the timer domain model, time helpers, SQLite persistence
> core and the `app/` egui shell are implemented and unit-tested — shell, three tabs
> (Running / History / Settings), timer cards with state-valid debounced actions, live
> ticking via running-only repaint, the initial-time (backdating) creation input, and the
> per-timer info window (name/comment editing in every state; all other data readonly,
> especially once stopped). The settings module (`settings/`), the crash-checkpoint
> scheduler and Windows packaging remain planned. Scope source of truth: `brief.md`.

Contents: [Module Map](#module-map-src) · [Data Flow](#data-flow) · [Boundary Rules](#boundary-rules) · [Critical Paths](#critical-paths) · [Working Notes](#working-notes-for-ai-agents)

## Module Map (src/)

Crate `tempusdeck`. `src/lib.rs` exposes `app`, `domain`, `persistence` and `time`.
`src/main.rs` is the binary entry point: it boots the app state (data dir → database
path → timer connection/repository → settings connection/repository → window-geometry
store single boot read → machine timezone) before `eframe::run_native`, then opens the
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
  success) and `stored_timer_by_id` (in-memory lookup across active ∪ stopped, never a DB
  read) operations plus the in-memory `has_running_timers`
  predicate (Tasks 1, 3 and 4); the state keeps a merged
  `active_timers_newest_first` view (running ∪ paused, creation id descending)
   rebuilt only in `reload_from_db`, so pause/resume never moves a card; tab
  dispatch in `tabs.rs`
  — selector row (sole tab title — the three inner tab headings were removed by the
  20261214 Task 3) plus Running (the initial-time HH/MM/SS input row → "New timer"
  → single merged active list rendered newest first), History
  (stopped cards ordered newest stop first — `stopped_at DESC, id DESC`, selected by a
  dedicated stopped-state SQL statement in `statements.rs`; reload-only ordering) and
  Settings placeholder (Wave 5); `timer_card.rs` renders one
  card per stored timer with a visual hierarchy (restyled by the 20261214 Task 2
  batch) — primary live HH:MM:SS elapsed readout in the counter row (left) with the
  state-valid lifecycle glyph buttons ⏸/▶/⏹ right-aligned and vertically centered
  (28-point glyphs in 44-point min-size icon buttons, 8-point gap, tooltips and
  accessibility labels), secondary strong 20-point name + separator and 16-point
  human-UTC `From:`/`To:` timestamps (From always; To on stopped cards, `-`
  fallback), tertiary full-word `Info` button alone in a bottom row in every state (a
  details entry point, never a lifecycle action) — sized from `style.rs`, the
  single source of text-size/spacing/window-sizing constants whose one-shot
  `apply` runs once in `TempusDeckApp::with_state` (boot, never per frame) and
  keeps default egui fonts, colors and theme; the initial-time creation input lives in
  `initial_time_draft.rs` (egui-free transient draft, never persisted, inline tests) and
  `initial_time_input.rs` (thin `DragValue` renderer), with the shell owning the draft
  across frames and resetting it only after a successful create/save/reload; `debounce.rs`
  gates clicks per `(timer id, DebounceAction)` — app-level `Transition(TimerAction)` /
  `OpenInfo` / `SaveDetails` keys leaving the domain `TimerAction` and its transition
  table untouched — plus an independent creation gate that disables the
  three segment editors and "New timer" together (Task 1); user actions
  queue as `TabAction` (incl. `CreateTimer` carrying a copied `OffsetSegments`, `OpenInfo`
  and `SaveTimerDetails` carrying a click-time `TimerDetailsUpdate` copy) and the
  shell drains them post-render through the extracted egui-free `action_drain` dispatcher;
  while any timer runs the shell schedules its own repaint every
  `TICK_INTERVAL_MS` (250ms) and stays idle otherwise, so readouts tick and the
  debounce re-enable becomes observable (Task 4); sole Unix wall-clock call site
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
   that row's info window (no inline card editors); `style.rs` adds the four info-window
   metrics, the amended `CARD_HEIGHT_ESTIMATE` (208, spec R19) and the four derived
   window-sizing aliases (R15 of the 20261214 Task 1 spec).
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
   Wave 5 orientation-switch hook. Planned: dialogs —
   exit confirm and crash restore prompt (Wave 4), layout switching (Wave 5).
- `settings/` (planned, Wave 5) — the user's settings choices (segment visibility, layout
  orientation, exit behavior, hourly-rate defaults). Segment-visibility validation already
  lives in `time/`.

## Data Flow

1. User action (button) → domain method (`pause`, `resume`, `stop`) → state transition
   and new event in memory → `TimerRepository::apply_transition` writes the change and
   its event row in one step.
2. Timestamps are written to SQLite at every state change; elapsed time is always
   recomputed from stored timestamps (app close/crash safe).
3. Crash checkpoint: storage exists (`CheckpointRepository`). The 5-minute save schedule,
   the clean-exit removal and the startup restore prompt are planned (Wave 4).
4. UI reads in-memory `AppState` lists every frame (immediate mode); button clicks
   queue `TabActions` that the shell drains after rendering; frames self-schedule a
   250 ms repaint only while a timer runs and stay input-driven otherwise.
5. Window geometry: one `settings` `get` at boot (`window.geometry` row through
   `WindowGeometryStore`, construction is the sole read) drives restore-first launch
   sizing in `main.rs`/the shell; every frame caches the constrained viewport snapshot
   in memory; `on_exit` performs the single `set` write on clean shutdown only — a
   crash never writes, so the last clean-exit record stays the restore source.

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
- Crash/close recovery (checkpoint + recompute) — storage in Wave 1; scheduling in Wave 4.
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
- Repaint cadence rule: one `request_repaint_after(TICK_INTERVAL_MS)` call site, positioned
  after the action drain, requested only while `AppState::has_running_timers()`;
  paused/stopped/empty frames request no repaint.
- Debounce rule: `DebounceClock` gates every click — keyed per (timer id, action) plus an
  independent creation gate, 300 ms window; pattern: check `allow` → render enabled/disabled
  → on click `mark_used` then queue the action.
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
  OpenInfo/Save read no clock; `clock.rs` remains the sole `SystemTime::now()` call site.
