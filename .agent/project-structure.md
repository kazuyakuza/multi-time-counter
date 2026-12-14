# Project Structure

# Folders in src/

- src/ - application source code (crate `tempusdeck`)
  - lib.rs - library root; declares `pub mod app`, `pub mod domain`, `pub mod persistence`, `pub mod time` (the binary boots from `tempusdeck::app`)
  - main.rs - binary entry point; boots the app state (data dir → database path → timer connection/repository → settings connection/repository → `WindowGeometryStore` single boot read → machine timezone) BEFORE `eframe::run_native`, then opens the window at the persisted geometry when a valid record exists (`launch_size` inner size + saved outer position, native monitor clamping on) or the vertical content-fit fallback, via `TempusDeckApp::with_state` (Wave 2 app shell; geometry restore per the 20261214 Task 1 batch); boot failures propagate to stderr with a non-zero exit and no window (release GUI failure is silent)
  - app/ - egui application shell (Wave 2 complete: app state, tabs, timer cards, debounce, boot errors, live ticking, visual style and window sizing; Wave 3 complete: the initial-time (backdating) input, the per-timer info window with name/comment editing (`info_window_state`/`info_window`/`info_window_details`), the extracted `action_drain`, the generalized `DebounceAction` gates and the combined creation gate; boot wiring lives in `main.rs`)
    - mod.rs - module declarations (incl. `window_geometry`, `window_sizing`, the two initial-time modules, `info_window_state`, `info_window_details`, `info_window` and `action_drain`; the initial-time and info-window modules plus `action_drain` stay private, not re-exported) and public re-exports (`AppState`, `AppStateSources`, `BootError`, `TempusDeckApp`, `now_unix`, `boot_data_dir`, `DATABASE_FILE_NAME`, `WindowGeometry`, `WindowGeometryStore`, `launch_size`, `LaunchInput`, `TimerCounts` — the remaining window-geometry/window-sizing internals stay module-private)
    - tempus_deck_app.rs - `TempusDeckApp`: sole `with_state` constructor (receives the state booted in `main.rs`; runs `style::apply` once, never per frame), owns the `InitialTimeDraft` across frames (passed through `TabView`, reset ONLY after a successful create/save/reload), the `InfoWindows` session map, the private `orientation` (`WindowOrientation`, always `Vertical` in Task 1) and the `latest_geometry` snapshot; the one-shot first-frame sizing restores the persisted geometry or fits content as fallback (the reusable `fit_window_to_content` + `orientation` field are the Wave 5 layout-switch hook), `capture_geometry_snapshot` caches the constrained viewport geometry in memory each frame and `on_exit` writes it once to the geometry store (stderr on failure); `eframe::App` render order cards → open info windows (same frame `now`) → deferred-action drain via `ActionDrain`, and repaint scheduling at `TICK_INTERVAL_MS` (250ms) only while timers run
    - app_state.rs - egui-free state over `TimerRepository` plus the owned `WindowGeometryStore` (boot-cached `restored_window_geometry` by-value accessor; crate-visible `save_window_geometry` for the shell's single clean-exit write): timers by state, merged `active_timers_newest_first` view (running ∪ paused, creation id descending, rebuilt only on reload so pause/resume never moves a card), machine timezone, database path; `create_timer` (creation IS start; validates `OffsetSegments` into an `InitialOffset` that backdates `started_at` and the `Started` event), `apply` (transition), `update_details` (name/comment-only persisted edit; delegates to the repository and reloads once on success), `stored_timer_by_id` (in-memory lookup across active ∪ stopped, never a DB read) and `has_running_timers` (in-memory repaint predicate)
    - app_state_tests.rs - `AppState` tests over load/create/apply (compiled via `#[path]` from app_state.rs; fixtures via `test_helpers`)
    - app_state_ticking_tests.rs - `has_running_timers` predicate tests over empty/running/paused/stopped states (compiled via `#[path]` from app_state.rs; fixtures via `test_helpers`)
    - app_state_ordering_tests.rs - merged active-list ordering tests: newest-first placement, pause/resume keeps cards in place, stop removes the card, plus the three History newest-first ordering tests (stop timestamp primary, id-descending ties, reload stability) (compiled via `#[path]` from app_state.rs; fixtures via `test_helpers`)
    - app_state_backdating_tests.rs - `create_timer` backdating tests via `#[path]` from app_state.rs: backdated start/event/elapsed/persisted-offset plus domain rejection of MM=60/SS=60 without creating a timer (fixtures via `test_helpers`)
    - app_state_details_tests.rs - `stored_timer_by_id` lookup and `update_details` success/error/reload tests via `#[path]` from app_state.rs (fixtures via `test_helpers`)
    - app_state_test_helpers.rs - shared in-memory fixtures (`in_memory_repository`, `in_memory_geometry_store` over a SEPARATE in-memory `SettingsRepository` connection, `sources`, `zero_segments`) for the `#[path]` app-state test modules, declared via `#[cfg(test)] #[path]` from app_state.rs
    - boot_error.rs - `BootError`: boot failure types (data dir, storage, timezone) with `Display`/`Error`/`From` impls
    - tabs.rs - tab dispatch: selector row (sole tab title, no inner headings), Running tab (the initial-time HH/MM/SS input row → "New timer" button → the single merged active list, newest first), History tab (stopped cards, newest stop first via the dedicated stopped-state query; reload-only ordering), Settings placeholder (Wave 5); one per-frame creation gate (`allow_creation`) disables the three editors AND the button together, and user actions queue as `TabAction` (incl. `CreateTimer { initial_segments }` carrying a copied `OffsetSegments`, `OpenInfo { timer_id }` and `SaveTimerDetails { update }` carrying a click-time `TimerDetailsUpdate` copy) for the shell to drain
    - initial_time_draft.rs - `InitialTimeDraft`: egui-free transient creation draft (private `OffsetSegments`) with `segments`/`segments_mut`/`reset` plus pure `parse_segment`/`format_segment` text helpers and inline tests; UI-session state only, never persisted nor stored in `AppState`
    - initial_time_input.rs - thin egui renderer for the Running tab's initial-time row (`Initial time:` Body label, Monospace HH/MM/SS labels and colon separators, one `DragValue` editor per segment); rendering only — no action draining, domain construction, repository access or button creation
    - info_window_state.rs - egui-free info-window session state: `InfoWindows` (`BTreeMap` — many windows at once, at most one per timer) over per-timer `InfoWindowSession`s holding a read-only `Timer` snapshot, raw name/comment drafts and an optional save error; idempotent open, snapshot sync that never touches dirty drafts or the error, close discard, absent-id closing, save-success canonical reconciliation, failure error recording, the filtered pause/resume event view and the pure `counted_cost` derivation; no egui, clock, SQL or repository access (declares both `#[path]` test modules)
    - info_window_state_tests.rs - egui-free session tests via `#[path]` from info_window_state.rs using the private `open_timer` constructor: blank drafts for unnamed timers, open idempotence/multiplicity, close discard, dirty-draft survival across snapshot sync, save reconciliation/error recording, absent-id closing and the complete ordered pause/resume-only filter
    - info_window_derived_tests.rs - `counted_cost` derivation tests via `#[path]` from info_window_state.rs: no-rate row absence, zero rate, nonzero rate × counted-seconds/3600 math and paused/stopped freezing (no egui, repository or wall clock)
    - info_window_lifecycle_tests.rs - lifecycle-sync session tests (nested `#[path]` module `lifecycle_tests` declared from info_window_state_tests.rs): real pause/resume/stop snapshots replace the presentation snapshot while dirty drafts and the recorded save error survive byte-for-byte (egui-free)
    - info_window.rs - thin egui renderer for every open info window: stable `("timer_info", id)` window identity, title from the snapshot `display_name()`, R14 body order (Name/Comment editors → Save changes/Close row → inline error row → readonly details → event list), explicit debounced Save queueing `TabAction::SaveTimerDetails` through the `InfoWindowView` param object; rendering only (delegates the readonly half to `info_window_details`)
    - info_window_details.rs - `InfoDetails` readonly presentation half of the info window: separator + From/To/Timezone/rate/cost rows (From always, To on stopped cards with `-` fallback) rendered as human-readable UTC via `format_human_utc`, then separator + the full pause/resume event list using the same formatter; Body sizing retained; rendering only — no state mutation, AppState, repository or clock access (split from `info_window` for the 200-line rule)
    - timer_card.rs - `TimerCard` widget per stored timer (20261214 Task 2 restyle): strong 20-point name + separator, counter row = 32-point monospace elapsed left + state-valid lifecycle glyph buttons (⏸/▶/⏹ at 28 points in 44-point min-size buttons, 8-point gap, tooltips + accessibility labels) right-aligned and vertically centered, then `From:`/`To:` human UTC timestamp rows (16-point; To only when stopped, `-` fallback), then the tertiary `Info` text button ALONE in a bottom row (queues `TabAction::OpenInfo`; details entry point, not a lifecycle action) — all lifecycle clicks gated by `DebounceClock` with the allow→render→mark→queue order intact; name/comment editing lives only in the info window, never inline on the card; rendering only (defers actions); every metric comes from `style.rs`
    - style.rs - single source of visual constants (text sizes, card spacing, the `window_sizing` sizing constants that derive from card metrics, the two creation-input metrics `INITIAL_TIME_ACTION_SPACING`/`INITIAL_TIME_INPUT_HEIGHT_ESTIMATE` pinned by spec R7, the four info-window metrics `INFO_WINDOW_DEFAULT_WIDTH`/`INFO_WINDOW_DEFAULT_HEIGHT`/`INFO_WINDOW_SECTION_SPACING`/`INFO_COMMENT_ROWS` plus the amended `CARD_HEIGHT_ESTIMATE` = 208 pinned by spec R19, the four derived window-sizing aliases `WINDOW_VERTICAL_CHROME` 184/`EMPTY_LIST_WIDTH` 520/`VERTICAL_MIN_WINDOW_WIDTH` 520/`HORIZONTAL_MIN_WINDOW_HEIGHT` 208 pinned by R15 of the 20261214 Task 1 frontend spec, and the five Task 2 card-local metrics `TIMER_NAME_TEXT_SIZE` 20/`TIMER_TIMESTAMP_TEXT_SIZE` 16/`ACTION_ICON_TEXT_SIZE` 28/`ACTION_ICON_BUTTON_SIZE` 44/`ACTION_ICON_SPACING` 8 pinned by R2 of the 20261214 Task 2 frontend spec; base set frozen by spec R5.2) plus `apply`: the one-shot app-wide egui text-style application run from the `TempusDeckApp::with_state` constructor; sizes pinned by the frontend spec revision; conventions in docs/egui-ui-conventions.md
    - window_sizing.rs - egui-free window sizing (rewritten by the 20261214 Task 1 batch): `WindowOrientation` (`Vertical`/`Horizontal`), the `TimerCounts`/`LaunchInput`/`SizeConstraints` DTOs, the vertical/horizontal content-fit formulas (`content_size` dispatches by orientation; the larger active/stopped list drives; creation-row allowance folded into `WINDOW_VERTICAL_CHROME`), the orientation base minima (resize guards: vertical width ≥ card width, horizontal height ≥ card height), the floor-then-monitor-cap-LAST pipeline (`constrain_size`, cap wins over floor; `minimum_size` for the effective native minimum) and the launch-size selection (`launch_size`: restored size first, vertical content estimate fallback); constants in `style.rs`, no eframe/egui imports
    - window_sizing_tests.rs - sizing tests via `#[path]` from window_sizing.rs: frozen vertical/horizontal formula regressions, larger-list equality, launch restore-precedence/fallback/flooring, cap-wins-over-floor and over-minimum, monitor-None uncapped, vertical/horizontal minimum guards (compiled via `#[path]` from window_sizing.rs)
    - window_geometry.rs - egui-free persisted window geometry (new in the 20261214 Task 1 batch): validated `WindowGeometry` value (inner size + outer top-left, logical points, private fields, `Copy`) with the versioned `v1,<w>,<h>,<x>,<y>` codec — any invalid record rejects the WHOLE value, negative/zero outer positions stay valid — and `WindowGeometryStore` owning `SettingsRepository` under key `window.geometry`: single boot `get` cached in memory (malformed/missing → silent `None` fallback), one `set` per clean-exit save; no eframe/egui imports
    - window_geometry_tests.rs - geometry tests via `#[path]` from window_geometry.rs: codec round trip with fractional size/negative position, per-field decode rejection (version/field count/non-numeric/NaN/infinity/non-positive size), store save→reconstruct→restore round trip, second-save replacement (one setting row), and cached-read isolation after construction
    - debounce.rs - `DebounceClock`: click gates keyed per `(timer id, DebounceAction)` where the app-level `DebounceAction` = `Transition(TimerAction)`/`OpenInfo`/`SaveDetails` (domain `TimerAction` unchanged), plus an independent creation gate (`BUTTON_DEBOUNCE_MS` = 300ms); tests moved to `debounce_tests.rs` via `#[path]`
    - debounce_tests.rs - debounce gate tests via `#[path]` from debounce.rs: injected `Instant` fake clock, 299/300 ms boundary for transition/OpenInfo/SaveDetails and creation gates, and cross-key independence (creation gate stays independent of timer keys)
    - action_drain.rs - egui-free post-render `ActionDrain` dispatcher (extracted from the shell to keep it under the file limit): drains `TabAction`s in queue order — Create/Apply (one drain-time `now_unix()` each), OpenInfo (in-memory open only, silent unknown-id no-op) and SaveTimerDetails (no clock read; failure records the inline error and reloads defensively once) — and after every Create/Apply/Save outcome synchronizes open snapshots and closes genuinely absent sessions
    - clock.rs - sole Unix wall-clock call site; `now_unix` maps `SystemTime::now()` to `UnixSeconds` (click gates use `debounce.rs`'s `Instant`, injectable in tests)
    - data_dir.rs - data-dir resolution (`%APPDATA%\TempusDeck`, fallback to current dir) and `DATABASE_FILE_NAME`
  - domain/ - framework-free timer model (no egui or rusqlite imports)
    - mod.rs - module declarations and public re-exports
    - timer.rs - `Timer` entity (private fields): start, from_record, accessors, rename, set_comment; declares the editability tests module
    - timer_transitions.rs - `pause`, `resume`, `stop` methods on `Timer` and their transition tests
    - timer_state.rs - `TimerState` and `TimerAction` (`Hash` on the latter for debounce keys); allowed transition table (`after_action`)
    - timer_event.rs - `EventKind` and `TimerEvent` (kind + UnixSeconds timestamp)
    - timer_start_request.rs - `TimerStartRequest` input for creating a timer
    - timer_record.rs - `TimerRecord` rehydration input and validation (ordering, stop time vs state, event replay vs state); includes timer_record_tests.rs
    - timer_record_tests.rs - tests for `TimerRecord` validation (compiled via `#[path]` from timer_record.rs)
    - timer_editability_tests.rs - tests for name/comment editability and stop freezing (compiled via `#[path]` from timer.rs)
    - initial_offset.rs - `InitialOffset` (HH/MM/SS backdating offset) with `OffsetSegment` and `OffsetSegments`
    - hourly_rate.rs - `HourlyRate` validated value
    - unix_seconds.rs - `UnixSeconds` timestamp value type
    - elapsed.rs - `elapsed_seconds(timer, now)`: elapsed time from stored timestamps minus paused spans
    - domain_error.rs - `DomainError` typed errors
  - time/ - pure time helpers
    - mod.rs - module declarations and public re-exports (incl. `format_human_utc` from `human_date_time`)
    - time_units.rs - `SECONDS_PER_MINUTE`, `SECONDS_PER_HOUR`, `SECONDS_PER_DAY`
    - time_error.rs - `TimeError` typed errors (includes `BothSegmentsHidden`)
    - segment_visibility.rs - `SegmentVisibility`: validated HH/SS visibility; both hidden is rejected
    - hhmmss.rs - `format_hhmmss` renders seconds as HH:MM:SS using a SegmentVisibility
    - human_date_time.rs - `format_human_utc` renders `UnixSeconds` as human-readable `YYYY-MM-DD HH:MM UTC` display text (seconds truncated, never rounded; std-only, infallible, reuses the shared `iso_fields` decomposition; inline R18 matrix tests)
    - civil_date.rs - calendar date arithmetic (leap years, day counts) used by the ISO helpers
    - iso_date_time.rs - `format_iso_utc` (via the shared `iso_fields` UTC decomposition) and `parse_iso_utc` for fixed-width ISO UTC storage text
    - iso_fields.rs - field-level validation for ISO text (layout, separators, digit ranges) plus the shared `pub(super)` Unix-seconds → `IsoFields` decomposition `utc_fields_from_unix_seconds` (`IsoFields` fields are `pub(super)`, consumed by both ISO and human formatters)
  - persistence/ - SQLite persistence via rusqlite (bundled)
    - mod.rs - module declarations and public re-exports (incl. the `TimerDetailsUpdate` request DTO)
    - schema.rs - `apply_schema` (versioned by PRAGMA user_version, `SCHEMA_VERSION` = 1), `enable_foreign_keys`; the only place with DDL
    - statements.rs - named SQL statements for all DML and queries (incl. `UPDATE_TIMER_DETAILS_SQL` for the name/comment-only edit and the dedicated `SELECT_STOPPED_TIMER_IDS_BY_STATE_SQL` ordering History by `stopped_at DESC, id DESC`)
    - storage_codes.rs - encode/decode of state, event kind and timestamps stored as SQL text
    - storage_error.rs - `StorageError` typed storage errors
    - timer_update_error.rs - `TimerUpdateError` for rejected timer updates
    - timer_repository.rs - `TimerRepository`: save, load_by_id, list_by_state, apply_transition and `update_details` (transactional name/comment-only edit via `rename`/`set_comment`; writes only the name/comment columns, never an event row or lifecycle field)
    - timer_reader.rs - reads timer rows and rehydrates them into domain timers, selecting the stopped-state ID query for `TimerState::Stopped`
    - timer_transition.rs - `TimerTransition` request (timer id + action + timestamp)
    - timer_details_update.rs - `TimerDetailsUpdate` request DTO (timer id + raw editor name/comment); blank/whitespace normalization stays with the domain edit methods
    - event_insert.rs - internal carrier for one event row insert
    - stored_timer.rs - `StoredTimer` (row id + Timer)
    - settings_repository.rs - `SettingsRepository`: key/value get and set
    - checkpoint_repository.rs - `CheckpointRepository`: single-row save, load, clear
    - checkpoint_snapshot.rs - `CheckpointSnapshot` DTO for the single-row checkpoint
    - tests/ - in-memory SQLite tests (compiled only with cfg(test))
      - mod.rs - test module declarations
      - fixtures.rs - shared test helpers (timestamps, requests, open repository)
      - timer_round_trip_tests.rs - full timer state round trips
      - timer_transition_tests.rs - transition, foreign-key and cascade tests
      - timer_details_update_tests.rs - `update_details` tests: rename/comment edits and blank normalization in every state, unknown-id failure, and every non-name/comment field plus the ordered event list unchanged
      - settings_repository_tests.rs - settings persistence tests
      - checkpoint_repository_tests.rs - checkpoint persistence tests
- planned (not yet present): settings/ (Wave 5); within app/: exit-confirm and restore
  dialogs (Wave 4), layout switching (Wave 5)

# Other folders

- .agent/ - agent context: project-info/ (brief, product, architecture, tech, context, instructions), todos/ (wave TODO files), workflow indexes and this structure map
- .kilo/ - Kilo Code integration: agents/, rules/, commands/ and plans/
- .opencode/ - opencode integration: agents/, commands/ and opencode.json
- docs/ - Documentation files (build.md, egui-ui-conventions.md, how-to-set-up-git.md, how-to-write-todo-files.md; planned: build-windows.md Wave 6, operator-validation.md Wave 6)
- scripts/ - container dev-check harness (dev-checks.sh; LF line endings enforced by .gitattributes)

# Root files

- AGENTS.md - AI agent onboarding
- README.md - project readme (TempusDeck)
- LICENSE - MIT license (2026 kazuyakuza)
- CHANGELOG.md - Keep a Changelog format; stays empty until MVP v1.0.0
- .gitignore / .ignore / .kilocodeignore - exclusion lists (git, opencode ignore plugin, codebase indexing)
- Cargo.toml - Rust package `tempusdeck` 0.2.0 (edition 2021; eframe, egui, iana-time-zone, rusqlite with bundled feature)
- Cargo.lock - tracked lockfile; all harness cargo checks use --locked
- Dockerfile - container image `rust:1.99.1-bookworm` with rustfmt, clippy, MinGW-w64 x86_64 and the x86_64-pc-windows-gnu target
- docker-compose.yml - service `rust` (image tempusdeck-rust:latest); project bind mount and named volume tempusdeck-target for build artifacts
- .gitattributes - pins `*.sh text eol=lf`
