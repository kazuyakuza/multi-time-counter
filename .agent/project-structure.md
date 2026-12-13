# Project Structure

# Folders in src/

- src/ - application source code (crate `tempusdeck`)
  - lib.rs - library root; declares `pub mod app`, `pub mod domain`, `pub mod persistence`, `pub mod time` (the binary boots from `tempusdeck::app`)
  - main.rs - binary entry point; boots the app state (data dir → SQLite connection → machine timezone) BEFORE `eframe::run_native`, then opens the window sized to the timer-list content via `TempusDeckApp::with_state` (Wave 2 app shell); boot failures propagate to stderr with a non-zero exit and no window (release GUI failure is silent)
  - app/ - egui application shell (Wave 2 complete: app state, tabs, timer cards, debounce, boot errors, live ticking, visual style and window sizing; Wave 3 Task 1 adds the initial-time (backdating) input; boot wiring lives in `main.rs`)
    - mod.rs - module declarations (incl. `window_sizing`, `initial_time_draft`, `initial_time_input`; the two initial-time modules stay private, not re-exported) and public re-exports (`AppState`, `AppStateSources`, `BootError`, `TempusDeckApp`, `now_unix`, `boot_data_dir`, `DATABASE_FILE_NAME`, `content_size`)
    - tempus_deck_app.rs - `TempusDeckApp`: sole `with_state` constructor (receives the state booted in `main.rs`; runs `style::apply` once, never per frame), owns the `InitialTimeDraft` across frames (passed through `TabView`, reset ONLY after a successful create/save/reload), the one-shot first-frame `fit_window_to_content` clamp (the Wave 5 layout-switch hook), `eframe::App` render of the selected tab, drain of deferred `TabAction`s (the `CreateTimer` arm runs `AppState::create_timer` with the copied `OffsetSegments`), and repaint scheduling at `TICK_INTERVAL_MS` (250ms) only while timers run
    - app_state.rs - egui-free state over `TimerRepository`: timers by state, merged `active_timers_newest_first` view (running ∪ paused, creation id descending, rebuilt only on reload so pause/resume never moves a card), machine timezone, database path; `create_timer` (creation IS start; validates `OffsetSegments` into an `InitialOffset` that backdates `started_at` and the `Started` event), `apply` (transition) and `has_running_timers` (in-memory repaint predicate)
    - app_state_tests.rs - `AppState` tests over load/create/apply (compiled via `#[path]` from app_state.rs; fixtures via `test_helpers`)
    - app_state_ticking_tests.rs - `has_running_timers` predicate tests over empty/running/paused/stopped states (compiled via `#[path]` from app_state.rs; fixtures via `test_helpers`)
    - app_state_ordering_tests.rs - merged active-list ordering tests: newest-first placement, pause/resume keeps cards in place, stop removes the card (compiled via `#[path]` from app_state.rs; fixtures via `test_helpers`)
    - app_state_backdating_tests.rs - `create_timer` backdating tests via `#[path]` from app_state.rs: backdated start/event/elapsed/persisted-offset plus domain rejection of MM=60/SS=60 without creating a timer (fixtures via `test_helpers`)
    - app_state_test_helpers.rs - shared in-memory fixtures (`in_memory_repository`, `sources`, `zero_segments`) for the `#[path]` app-state test modules, declared via `#[cfg(test)] #[path]` from app_state.rs
    - boot_error.rs - `BootError`: boot failure types (data dir, storage, timezone) with `Display`/`Error`/`From` impls
    - tabs.rs - tab dispatch: selector row, Running tab (heading → the initial-time HH/MM/SS input row → "New timer" button → the single merged active list, newest first), read-only History tab (stopped cards), Settings placeholder (Wave 5); one per-frame creation gate (`allow_creation`) disables the three editors AND the button together, and user actions queue as `TabAction` (incl. `CreateTimer { initial_segments }` carrying a copied `OffsetSegments`) for the shell to drain
    - initial_time_draft.rs - `InitialTimeDraft`: egui-free transient creation draft (private `OffsetSegments`) with `segments`/`segments_mut`/`reset` plus pure `parse_segment`/`format_segment` text helpers and inline tests; UI-session state only, never persisted nor stored in `AppState`
    - initial_time_input.rs - thin egui renderer for the Running tab's initial-time row (`Initial time:` Body label, Monospace HH/MM/SS labels and colon separators, one `DragValue` editor per segment); rendering only — no action draining, domain construction, repository access or button creation
    - timer_card.rs - `TimerCard` widget per stored timer: name, live HH:MM:SS readout, ISO start timestamp plus (when stopped) ISO stop timestamp, state-valid action buttons gated by `DebounceClock`; rendering only (defers actions); card hierarchy: primary elapsed readout, secondary name/dates, tertiary buttons (sized via `style.rs`)
    - style.rs - single source of visual constants (text sizes, card spacing, the `window_sizing` sizing constants that derive from card metrics, and the two creation-input metrics `INITIAL_TIME_ACTION_SPACING`/`INITIAL_TIME_INPUT_HEIGHT_ESTIMATE` pinned by spec R7; frozen by spec R5.2) plus `apply`: the one-shot app-wide egui text-style application run from the `TempusDeckApp::with_state` constructor; sizes pinned by the frontend spec revision; conventions in docs/egui-ui-conventions.md
    - window_sizing.rs - egui-free launch fit-to-content estimator `content_size(timer_count, stopped_count, screen)`: the initial size is content-derived, the height adds the creation-input row allowance (input row + gap) before the floor, fits the larger list, floors at the min window, and caps by the monitor last (cap wins over the floor); the app applies it once on the first frame; constants in `style.rs`
    - window_sizing_tests.rs - `content_size` formula tests: empty/single-card floor, growth, larger-tab drives, width independence, screen cap, tiny-screen wins, no-cap (compiled via `#[path]` from window_sizing.rs)
    - debounce.rs - `DebounceClock`: click gates keyed per (timer id, action) plus an independent creation gate (`BUTTON_DEBOUNCE_MS` = 300ms)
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
    - mod.rs - module declarations and public re-exports
    - time_units.rs - `SECONDS_PER_MINUTE`, `SECONDS_PER_HOUR`, `SECONDS_PER_DAY`
    - time_error.rs - `TimeError` typed errors (includes `BothSegmentsHidden`)
    - segment_visibility.rs - `SegmentVisibility`: validated HH/SS visibility; both hidden is rejected
    - hhmmss.rs - `format_hhmmss` renders seconds as HH:MM:SS using a SegmentVisibility
    - civil_date.rs - calendar date arithmetic (leap years, day counts) used by the ISO helpers
    - iso_date_time.rs - `format_iso_utc` and `parse_iso_utc` for fixed-width ISO UTC text
    - iso_fields.rs - field-level validation for ISO text (layout, separators, digit ranges)
  - persistence/ - SQLite persistence via rusqlite (bundled)
    - mod.rs - module declarations and public re-exports
    - schema.rs - `apply_schema` (versioned by PRAGMA user_version, `SCHEMA_VERSION` = 1), `enable_foreign_keys`; the only place with DDL
    - statements.rs - named SQL statements for all DML and queries
    - storage_codes.rs - encode/decode of state, event kind and timestamps stored as SQL text
    - storage_error.rs - `StorageError` typed storage errors
    - timer_update_error.rs - `TimerUpdateError` for rejected timer updates
    - timer_repository.rs - `TimerRepository`: save, load_by_id, list_by_state, apply_transition
    - timer_reader.rs - reads timer rows and rehydrates them into domain timers
    - timer_transition.rs - `TimerTransition` request (timer id + action + timestamp)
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
      - settings_repository_tests.rs - settings persistence tests
      - checkpoint_repository_tests.rs - checkpoint persistence tests
- planned (not yet present): settings/ (Wave 5); within app/: info window (Wave 3),
  exit-confirm and restore dialogs (Wave 4), layout switching (Wave 5)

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
- Cargo.toml - Rust package `tempusdeck` 0.1.0 (edition 2021; eframe, egui, iana-time-zone, rusqlite with bundled feature)
- Cargo.lock - tracked lockfile; all harness cargo checks use --locked
- Dockerfile - container image `rust:1.99.1-bookworm` with rustfmt, clippy, MinGW-w64 x86_64 and the x86_64-pc-windows-gnu target
- docker-compose.yml - service `rust` (image tempusdeck-rust:latest); project bind mount and named volume tempusdeck-target for build artifacts
- .gitattributes - pins `*.sh text eol=lf`
