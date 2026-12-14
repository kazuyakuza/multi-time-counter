# egui UI Conventions

Conventions for future egui waves (3–6), derived from the Wave 2 app shell, the
Wave 3 info window and the 20261214 operator-feedback Task 2 card restyle (§§4, 11, 12).

## 1. Purpose

These rules keep new UI work consistent with the structure Wave 2 established: thin
renderers, egui-free state and logic, running-only repaints, and the container gate.
For the full rationale see `.agent/project-info/architecture.md` and the 4.1a spec
`.kilo/plans/20261209-wave2-app-shell-tabs-frontend-spec.md`.

## 2. Contents

- [1. Purpose](#1-purpose)
- [3. Tab structure](#3-tab-structure)
- [4. TimerCard composition](#4-timercard-composition)
- [5. Debounce (`DebounceClock`)](#5-debounce-debounceclock)
- [6. Repaint cadence rule](#6-repaint-cadence-rule)
- [7. Immediate-mode data flow](#7-immediate-mode-data-flow)
- [8. Test placement](#8-test-placement)
- [9. Known gaps / observations](#9-known-gaps--observations)
- [10. Window sizing rule](#10-window-sizing-rule)
- [11. Style policy (`style.rs`)](#11-style-policy-stylers)
- [12. Info window (`egui::Window`)](#12-info-window-eguiwindow)

## 3. Tab structure

- Tabs live in `src/app/tabs.rs`: a `Tab` enum (`Running`, `History`, `Settings`) with
  labels single-sourced from `Tab::label()` — never duplicate label strings.
- Render the selector row OUTSIDE any scroll region so it stays reachable on long lists.
- Tab content shape: optional creation controls (Running: the initial-time input row
  above the "New timer" button), then a vertical `egui::ScrollArea` list. No inner tab
  headings: the selector row is the sole tab title (20261214 Task 3). Keep creation
  controls outside the scroll region; put only the dynamic rows inside.
- **Initial-time (backdating) input (Wave 3 Task 1):** on Running only, one
  `ui.horizontal_wrapped` row sits above "New timer", OUTSIDE the card
  `ScrollArea`: `Initial time:` (Body) then `HH`/`MM`/`SS` labels and `:` separators
  (Monospace), each with a `DragValue` editor. Default is `00:00:00`; HH is `0..=u32::MAX`
  (no day rollover), MM/SS clamp to `0..=59` (no carry into the next segment). The draft
  lives in `initial_time_draft.rs` (egui-free, never persisted, inline tests), is rendered
  by `initial_time_input.rs`, is owned by the shell across frames, and resets to
  `00:00:00` ONLY after a successful create. Invalid/empty typed text is value-safe (the
  draft keeps the last valid value) — add NO error dialog, toast or inline error label.
  History/Settings get no initial-time controls.
- Wave 5 layout switching must re-render the same content in a different arrangement,
  not fork it into separate tab implementations.
- **Stable running-list order:** the Running tab renders ONE list = running ∪
  paused, ordered by persisted creation id descending
  (`AppState::active_timers_newest_first()`). No running/paused group headings or
  separate sections. Pause/Resume changes only a card's readout and buttons,
  never its position; the merged list is rebuilt ONLY inside
  `AppState::reload_from_db` (boot, create, apply, defensive error reload) —
  never per frame, never in `tabs.rs`. Stop removes the id from the active list
  and it reappears in History ordered newest stop first (`stopped_at DESC, id DESC`
  ties broken by id descending; reload-only rebuild — never per frame —
  20261214 Task 3).
- **Real examples:** `src/app/tabs.rs` — `Tab::label` (single-sourced labels),
  `TabView::show` + `show_selector_row` (selector outside the scroll region),
  `render_running_tab` / `render_history_tab` (creation controls → `ScrollArea` for
  Running; `ScrollArea` directly after the selector separator for History),
  `show_creation_controls` / `show_new_timer_button` and `src/app/initial_time_input.rs`
  (the initial-time row).

## 4. TimerCard composition

- One card component (`TimerCard`) serves all states: `Running`, `Paused`, `Stopped`.
- Top-to-bottom order (20261214 Task 2 restyle): name → counter row (live elapsed
  left, lifecycle glyph icons right) → `From:`/`To:` timestamp rows → `Info` row.
  Running and Paused cards show `From:` only; Stopped cards show `From:` then
  `To:` (preserving the existing `-` stop fallback).
- Separate cards with `egui::Frame::group(ui.style())`; the inter-card gap is
  12 px (`style::CARD_SPACING`), and the in-card section gap before the
  timestamps and the buttons is 8 px (`style::CARD_SECTION_SPACING`) — two
  different constants, do not conflate them.
- **Card hierarchy (pinned by the 20261214 Task 2 spec R2, no inversions):** PRIMARY =
  the live HH:MM:SS elapsed readout, 32 px monospace (`style::ELAPSED_TEXT_SIZE`);
  SECONDARY = the timer name as strong 20 px proportional text
  (`style::TIMER_NAME_TEXT_SIZE`, not Heading) immediately followed by
  `ui.separator()`, plus 16 px proportional (`style::TIMER_TIMESTAMP_TEXT_SIZE`)
  `From:`/`To:` timestamps rendered human-readable via `format_human_utc`
  (`src/time/human_date_time.rs`, `YYYY-MM-DD HH:MM UTC`, seconds truncated, UTC
  rendered explicitly); TERTIARY = the state-valid lifecycle glyph buttons
  (⏸/▶/⏹ at 28 px, `style::ACTION_ICON_TEXT_SIZE`, inside 44 px min-size buttons,
  `style::ACTION_ICON_BUTTON_SIZE`, 8 px gap, `style::ACTION_ICON_SPACING`) carried by
  the counter row right-aligned and vertically centered, each with a tooltip and an
  accessibility label carrying the word Pause/Resume/Stop; the full-word `Info`
  button sits ALONE in a bottom row below the dates in every state. Display format
  is human-readable; storage stays ISO (`format_iso_utc`/`parse_iso_utc` unchanged,
  never shown raw on the card). Do not restyle individual buttons per card.
- Buttons are STATE-VALID only via an exact `TimerState` match — Running: Pause + Stop +
  Info; Paused: Resume + Stop + Info; Stopped: Info alone (lifecycle actions render as
  glyph icons in the counter row; `Info` stays a full-word text button). There is no Start
  button: creation IS start. The `Info` button is the details/editing entry point (§12), not
  a lifecycle transition, and is allowed in History.
- The card is a param object (`TimerCard`) per the max-args rule; do not grow its
  constructor argument list.
- The card name stays display-only (`display_name()`); name/comment editing lives only in
  the per-timer info window (§12), never inline on the card row — History rows are fully
  readonly otherwise.
- **Real examples:** `src/app/timer_card.rs` — `TimerCard::show` (frame + top-to-bottom
  order), `render_counter_row` / `render_lifecycle_buttons` (exact `TimerState` match),
  `render_timestamps`, `render_info_button`,
  `action_glyph` / `action_label` / `lifecycle_button`;
  `src/app/tabs.rs::render_cards` builds one card per stored timer.

## 5. Debounce (`DebounceClock`)

- Window: 300 ms (`BUTTON_DEBOUNCE_MS`). Gates are keyed per `(timer id, DebounceAction)`
  where the app-level `DebounceAction` is `Transition(TimerAction)` (lifecycle),
  `OpenInfo` or `SaveDetails` — Info/Save never join the domain `TimerAction`, its
  transition table or persistence. Different timers and different action kinds never
  block each other (an open-Info click never blocks Save). Creation keeps its independent
  gate (`allow_creation` / `mark_creation_used`).
- **Combined creation gate (Wave 3 Task 1):** the one per-frame `allow_creation()` boolean
  feeds ALL creation controls — the three initial-time `DragValue` editors and the
  `New timer` button — through `ui.add_enabled`, so for 300 ms after an accepted click all
  four render disabled (no duplicate creation, no segment edit mid-gate). Editing a segment
  never calls `mark_creation_used`; only `New timer` does, once and before queueing the
  copied `OffsetSegments`. Per-timer action gates stay independent.
- Mandatory pattern for every clickable action: check `allow` / `allow_creation` →
  render with `ui.add_enabled` → on click call `mark_used` / `mark_creation_used` →
  queue the action (`TabAction`). Never apply the action inline in the renderer.
- `DebounceClock` is egui-free and uses an injected `Instant` clock for unit tests (moved
  to `src/app/debounce_tests.rs` via `#[path]` when the gate keys were generalized).
- **Real examples:** `src/app/debounce.rs` (gate) + `src/app/debounce_tests.rs` (fake-clock
  boundary and cross-key independence tests);
  the full mandatory pattern at the call sites `src/app/timer_card.rs::render_action_button`
  (per-timer gate), `src/app/timer_card.rs::render_info_button` /
  `src/app/info_window.rs::render_save_button` (OpenInfo/SaveDetails gates) and
  `src/app/tabs.rs::show_creation_controls` / `show_new_timer_button`
  (the creation gate feeding the three editors and the button).

## 6. Repaint cadence rule

- Repaint only while running timers exist (`AppState::has_running_timers()`, an in-memory
  read — never a DB query).
- Exactly one `request_repaint_after` call site, at `TICK_INTERVAL_MS` (250 ms), placed
  AFTER the action drain so newly created/resumed timers tick and a stopped last timer
  does not schedule a pointless frame.
- Never add periodic repaints for paused/stopped/empty frames; those stay input-driven.
- The paused-only stale-frame risk is tracked as Q1 in the consolidated report
  (`.kilo/plans/20261210-wave2-ui-polish-consolidated-frontend-verification.md`) — do not
  add a blanket repaint to "fix" it.
- **Real examples:** `src/app/tempus_deck_app.rs::update` (the single post-drain
  `ctx.request_repaint_after` call site); `src/app/app_state.rs::has_running_timers`
  (predicate, tested in `src/app/app_state_ticking_tests.rs`).

## 7. Immediate-mode data flow

- State lives in `AppState` (egui-free); UI files are thin renderers and delegators.
- User actions are queued as `TabAction` and drained by the shell after rendering. The
  shell `update` order is fixed: one-shot sizing (restore-first, §10) → in-memory
  geometry snapshot capture (§10) → one display `now_unix()` → cards →
  currently open info windows (same frame `now`) → one action drain → running-only repaint.
- NO direct DB writes from UI code: all writes go through `AppState` → `TimerRepository`.
- NO per-frame DB reads: DB access only at boot and on `reload_from_db()` after state
  changes or error recovery, plus the window-geometry boot `get` and single clean-exit
  `set` (§10); frames read in-memory lists only.
- One display `now_unix()` per frame, plus one per drained Create/Apply; OpenInfo/Save read
  no clock; `clock.rs` is the sole `SystemTime::now()` call site.
- Error policy: operation errors are a no-op plus a defensive `reload_from_db()` in the
  UI layer; no logging dependency in Wave 2.
- Extending actions (Wave 3+): add the `TabAction` variant in `src/app/tabs.rs`, queue it
  from the renderer, handle it in `src/app/action_drain.rs::ActionDrain::drain` (the
  egui-free dispatcher called by `src/app/tempus_deck_app.rs::drain_actions`) — the
  exhaustive `match` forces every new action to be wired. Renderers never call `AppState`,
  `TimerRepository` or domain mutation methods directly.
- **Real examples:** `src/app/app_state.rs` (egui-free state; writes only via
  `TimerRepository`), `src/app/action_drain.rs::ActionDrain::drain` (post-render drain +
  defensive reload, extracted from the shell), `src/app/clock.rs::now_unix` (the only `SystemTime::now()` site —
  `src/app/debounce.rs`'s injected `Instant` clock is the sanctioned monotonic exception
  for click gates).

## 8. Test placement

- egui-free logic (app state, debounce) carries its own tests: inline `#[cfg(test)]` or
  `#[path]` split files, with in-memory SQLite like `persistence/tests/`.
- Rendering files (`tabs.rs`, `timer_card.rs`, `tempus_deck_app.rs`, `initial_time_input.rs`,
  `info_window.rs`, `info_window_details.rs`)
  stay thin and untested; their egui-free logic lives in `info_window_state.rs` /
  `action_drain.rs`, so window behavior is testable without an egui context (sessions even
  use the private `open_timer` constructor — no repository fixture needed).
- egui-free app-state `#[path]` test modules share their fixtures (`in_memory_repository`,
  `sources`, `zero_segments`) via one `test_helpers` module (`app_state_test_helpers.rs`,
  declared `#[cfg(test)] #[path]` from `app_state.rs`) instead of re-declaring them per file;
  the egui-free `initial_time_draft.rs` carries inline `#[cfg(test)]` tests.
- Every `src/` change passes the container gate (`scripts/dev-checks.sh`) before commit.
- **Real examples:** `#[path]` test splits `src/app/app_state_tests.rs` /
  `src/app/app_state_ticking_tests.rs` / `src/app/app_state_backdating_tests.rs` /
  `src/app/app_state_details_tests.rs` (declared at
  the bottom of `src/app/app_state.rs`; in-memory SQLite via `Connection::open_in_memory`
  through the shared `src/app/app_state_test_helpers.rs`), `src/app/info_window_state_tests.rs` +
  `src/app/info_window_derived_tests.rs` (declared from `src/app/info_window_state.rs`),
  `src/app/info_window_lifecycle_tests.rs` (nested `#[path]` child declared from
  `src/app/info_window_state_tests.rs`) and `src/app/debounce_tests.rs` (declared from
  `src/app/debounce.rs`; the former inline tests moved out to respect the 200-line file
  rule); persistence coverage in
  `src/persistence/tests/timer_details_update_tests.rs`; inline `#[cfg(test)] mod tests` in
  `src/app/clock.rs`, `src/app/data_dir.rs`,
  `src/app/initial_time_draft.rs`. `src/app/tabs.rs`,
  `src/app/timer_card.rs`, `src/app/initial_time_input.rs`, `src/app/info_window.rs`,
  `src/app/info_window_details.rs` and `src/app/tempus_deck_app.rs`
  carry no tests by design.

## 9. Known gaps / observations

- `scripts/dev-checks.sh:45` runs clippy WITHOUT `--all-targets`, so `#[cfg(test)]` code
  is not linted. This is a known gap for a future wave — do not fix it ad hoc in a UI task.
- The paused-only stale-frame risk (Q1) is escalated in the consolidated report's issues
  register (`.kilo/plans/20261210-wave2-ui-polish-consolidated-frontend-verification.md`); any fix
  needs a planner-approved amendment plus a full gate rerun.

## 10. Window sizing rule

Task 1 of the 2026-12-14 operator-feedback batch replaced launch-time content
fitting with persisted-geometry restoration. Authority: R1–R15 of
`.kilo/plans/20261214-feedback-task1-window-sizing-frontend-spec.md` — every
value below is a spec-pinned acceptance number, not local tuning.

- **Geometry persistence:** the main window's inner size and outer top-left are
  stored in the SQLite `settings` table under key `window.geometry` with the
  atomic versioned value `v1,<inner_width>,<inner_height>,<outer_x>,<outer_y>`
  (logical egui points; `src/app/window_geometry.rs`). An invalid record
  (wrong version/field count, non-numeric or non-finite field, non-positive
  inner size) rejects the WHOLE value and falls back silently; zero/negative
  outer x/y are valid. Cadence: one `get` at boot (the store's construction is
  the sole read; later reads hit the cache) and one `set` on clean exit only —
  zero per-frame DB access. A crash writes nothing: the last clean-exit record
  stays the restore source; a failing exit write logs to stderr and shutdown
  continues.
- **Restore-first launch:** `main.rs::initial_window_size` calls
  `window_sizing::launch_size` — a valid restored inner size wins over the
  timer count; the vertical content estimate is only the no-valid-record
  fallback (floored, uncapped — no monitor is known before the window
  exists). The builder sets `.with_clamp_size_to_monitor_size(true)` and adds
  `.with_position(outer_x, outer_y)` only when a valid record exists
  (platform default otherwise). Never set `min_inner_size` on the builder —
  it could defeat the first-frame tiny-screen cap.
- **One-shot first frame:** `TempusDeckApp::apply_initial_window_size_once`
  (`size_applied` guard) runs exactly one sizing pass: the restore path
  (`apply_restored_size_once`) constrains the restored inner size and never
  calls the content fit; the fallback path calls `fit_window_to_content`.
  Each pass sends `ViewportCommand::MinInnerSize(effective_minimum)` first,
  then `ViewportCommand::InnerSize(target)`. Later frames, tab switches and
  create/pause/resume/stop actions never auto-resize — user resizes are kept.
- **Floor then cap order:** size from the LARGER list (N = max(active,
  stopped)) → floor at the orientation base minimum → cap by the monitor LAST
  (the cap wins over the floor, even on a screen below the normal minimum);
  monitor `None` sends the uncapped value once, never polled or retried.
  Monitor data comes from `ctx.input(|i| i.viewport().monitor_size)` (NOT
  `screen_rect`/`inner_rect`).
- **Mode formulas (`window_sizing.rs`, egui-free; all constants in
  `style.rs`):**
  - Vertical: width = `CARD_WIDTH_TARGET + WINDOW_HORIZONTAL_CHROME` (560);
    height = `WINDOW_VERTICAL_CHROME` (184) + stacked card heights
    (`CARD_HEIGHT_ESTIMATE` each, `CARD_SPACING` gaps; zero cards →
    `EMPTY_LIST_HEIGHT`). Frozen: empty (560,320), one (560,392), two
    (560,612), five (560,1272), 100 uncapped (560,22172).
  - Horizontal: width = `WINDOW_HORIZONTAL_CHROME` + row width (zero cards →
    `EMPTY_LIST_WIDTH`); height = `CARD_HEIGHT_ESTIMATE +
    WINDOW_VERTICAL_CHROME` (392) — independent of timer count. Frozen:
    empty/one (560,392), two (1092,392), three (1624,392), 100 uncapped
    (53228,392).
- **Resize guards (orientation base minima):** vertical
  `(max(MIN_WINDOW_WIDTH, VERTICAL_MIN_WINDOW_WIDTH), MIN_WINDOW_HEIGHT)` =
  (520, 320) — inner width never below one card; horizontal
  `(MIN_WINDOW_WIDTH, max(MIN_WINDOW_HEIGHT, HORIZONTAL_MIN_WINDOW_HEIGHT))` =
  (480, 320) — the card-height guard (208) stays encoded while the general
  320 floor wins numerically. The effective native minimum sent to egui is
  the base minimum capped by the known monitor.
- **Geometry capture + exit write:** every `update` runs
  `capture_geometry_snapshot` — O(1) in-memory caching of the latest valid
  viewport geometry, inner size constrained BEFORE caching so a close right
  after frame one cannot persist a pre-clamp oversize value; invalid or
  absent rectangles keep the prior snapshot; no repaint is requested.
  `eframe::App::on_exit` (eframe 0.31.1 signature
  `fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>)`) writes that
  cached snapshot once; no snapshot means no write.
- **Wave 5 hook:** `fit_window_to_content` (orientation-dispatched) plus the
  shell's private `orientation: WindowOrientation` field (always `Vertical`
  in Task 1 — no switch, no UI control, no persistence of orientation) are
  the reserved orientation-switch path; Wave 5 sets the orientation before
  calling the reusable fit.
- **Derived `style.rs` constants (pinned by spec R15, aliases only — never
  independently tuned):** `WINDOW_VERTICAL_CHROME` 184, `EMPTY_LIST_WIDTH`
  520, `VERTICAL_MIN_WINDOW_WIDTH` 520, `HORIZONTAL_MIN_WINDOW_HEIGHT` 208.
- **Real examples:** `src/app/window_geometry.rs` +
  `src/app/window_geometry_tests.rs` (codec, validation, store cadence);
  `src/app/window_sizing.rs` + `src/app/window_sizing_tests.rs` (formulas,
  minima, floor/cap); `src/main.rs::boot_app_state` / `initial_window_size`;
  `src/app/tempus_deck_app.rs::apply_initial_window_size_once` /
  `apply_restored_size_once` / `fit_window_to_content` /
  `capture_geometry_snapshot` / `on_exit`.

## 11. Style policy (`style.rs`)

- `src/app/style.rs` is the SINGLE source of all visual constants: text sizes
  (Body 18, Heading 24, Button 16, Small 14, Monospace 18, Elapsed 32), the five
  Task 2 card-local metrics (`TIMER_NAME_TEXT_SIZE` 20 with bold strong text,
  `TIMER_TIMESTAMP_TEXT_SIZE` 16, `ACTION_ICON_TEXT_SIZE` 28,
  `ACTION_ICON_BUTTON_SIZE` 44, `ACTION_ICON_SPACING` 8 — card-local
  RichText/button metrics, NOT new global text styles;
  `TIMER_TIMESTAMP_TEXT_SIZE` is card-only: info-window rows keep Body),
  spacing (`CARD_SECTION_SPACING` 8, `CARD_SPACING` 12), the creation-input metrics
  (`INITIAL_TIME_ACTION_SPACING` 8, `INITIAL_TIME_INPUT_HEIGHT_ESTIMATE` 32 —
  Wave 3 Task 1, pinned by spec R7), the info-window metrics
  (`INFO_WINDOW_DEFAULT_WIDTH` 420, `INFO_WINDOW_DEFAULT_HEIGHT` 300,
  `INFO_WINDOW_SECTION_SPACING` 8, `INFO_COMMENT_ROWS` 4 — Wave 3 Tasks 2+3, pinned by
  spec R19) and window-sizing metrics
  (`CARD_WIDTH_TARGET` 520, `WINDOW_HORIZONTAL_CHROME` 40, `CARD_HEIGHT_ESTIMATE`
  208 — amended from 176 by spec R19 for the always-present Stopped-card Info row,
  `WINDOW_FIXED_HEIGHT` 144, `EMPTY_LIST_HEIGHT` 48, `MIN_WINDOW_WIDTH` 480,
  `MIN_WINDOW_HEIGHT` 320, and the four Task 1 derived aliases
  `WINDOW_VERTICAL_CHROME` 184, `EMPTY_LIST_WIDTH` 520, `VERTICAL_MIN_WINDOW_WIDTH`
  520, `HORIZONTAL_MIN_WINDOW_HEIGHT` 208).
- Rendering files import these constants via `super::style`; no hard-coded sizes
  in `tabs.rs`/`timer_card.rs`/`tempus_deck_app.rs` (no magic numbers).
- `style::apply(ctx)` mutates ONLY `style.text_styles` through `ctx.style_mut`,
  runs ONCE per app lifetime (from the `TempusDeckApp::with_state` constructor,
  never per frame); default egui font families, colors and theme are kept; no
  custom font files, no theme overrides.
- `style` is a PRIVATE module (`mod style;` in `src/app/mod.rs`); consumers use
  `super::style` — no same-name re-export (amended spec R2.1).
- The values are frozen by the "Wave 2 Follow-up Revision" (R2.1, R5.2) of
  `.kilo/plans/20261209-wave2-app-shell-tabs-frontend-spec.md`; the info-window metrics
  and the `CARD_HEIGHT_ESTIMATE` amendment are pinned by R19 of
  `.kilo/plans/20261213-wave3-tasks23-info-window-frontend-spec.md`; the four derived
  window-sizing aliases are pinned by R15 of
  `.kilo/plans/20261214-feedback-task1-window-sizing-frontend-spec.md`; the five Task 2
  card metrics are pinned by R2 of
  `.kilo/plans/20261214-feedback-task2-card-restyle-frontend-spec.md` (card restyle;
  `CARD_HEIGHT_ESTIMATE` stays 208 — the layout keeps one elapsed row, one timestamp
  section and one Info row); changing a value requires a spec amendment.
- **Real examples:** `src/app/style.rs` (constants + `apply`);
  `src/app/timer_card.rs` (constant-driven hierarchy).

## 12. Info window (`egui::Window`)

Wave 3 Tasks 2+3 conventions (4.1a spec `.kilo/plans/20261213-wave3-tasks23-info-window-frontend-spec.md`,
R11–R19):

- The "second window" is an in-app floating, non-modal `egui::Window` in the existing
  native viewport: movable, resizable, `vscroll(true)`, never `show_viewport_*`, never a
  second native viewport, never a modal dialog.
- **Window identity:** stable `egui::Id::new(("timer_info", timer_id))` — equal display
  names or a rename must never merge egui window memory. The visible title
  `Timer info — <display_name>` reflects the persisted snapshot, not unsaved text.
- **Multiplicity:** many timers may have windows open at once but AT MOST ONE WINDOW PER
  TIMER (the `BTreeMap` key in `InfoWindows` enforces it); repeated Info clicks are
  idempotent (no second window, no draft/error/snapshot reset); tab switching never closes
  windows; unknown ids open nothing silently (no DB read).
- **Egui-free sessions** (`info_window_state.rs`): each window holds a read-only `Timer`
  snapshot plus raw name/comment drafts and an optional inline save error. Snapshots sync
  only at open/action boundaries in `action_drain` (never per frame); dirty drafts and the
  error SURVIVE synchronization and only a successful Save canonicalizes them; Close
  discards drafts without confirmation, and stop/pause/resume while open refresh the
  snapshot without closing or moving the window.
- **R14 body order (fixed, top to bottom):** Name singleline editor → Comment multiline
  editor (`INFO_COMMENT_ROWS` rows) → `horizontal_wrapped` row `Save changes` then `Close`
  → inline error row in `ui.visuals().error_fg_color` (when present) → separator +
  readonly From / To (To row on stopped cards only, `-` fallback kept) / Timezone /
  hourly rate + derived cost (rows absent when no rate) → separator + the COMPLETE
  Paused/Resumed event list in original order (Started/Stopped event kinds have the
  dedicated From/To rows; no truncation, grouping or reversal; exact
  `No pause/resume events.` when empty). Labels use `labelled_by`; only
  Name/Comment are editable — in EVERY state, including Stopped.
- **Explicit debounced Save (draft model):** typing, focus loss and Enter never persist
  (Enter in Comment is a newline); `Save changes` is enabled only while dirty AND the
  per-timer `SaveDetails` gate is open — the compound predicate goes behind a named
  helper. On an accepted click: `mark_used(timer_id, DebounceAction::SaveDetails)` → clear
  the old error → queue a copied `TimerDetailsUpdate`; never persist inline. Success
  reloads once and reconciles drafts to canonical trimmed values (blank normalizes to
  `None`, restoring the ISO `display_name()` fallback); failure keeps the window open with
  both raw drafts, shows the full `TimerUpdateError` inline and runs one defensive reload.
- **Readonly data rules:** all timestamps render via `format_human_utc`
  (`src/time/human_date_time.rs`; `YYYY-MM-DD HH:MM UTC`, seconds truncated, fixed UTC
  text, no local-time conversion) — the `From:`/`To:` rows and the Paused/Resumed event
  values; display is human-readable while STORAGE stays ISO (`format_iso_utc`/
  `parse_iso_utc` untouched); the Timezone row is the timer's captured string, never
  `machine_timezone()`; cost comes from the egui-free `counted_cost` helper at two
  decimals (`Cost: unavailable` on elapsed errors, rows hidden when rate is `None`).
- **Style:** window size/spacing/rows come only from the four R19 `style.rs` constants;
  editors use `desired_width(ui.available_width())` (never infinite width); existing text
  styles, default fonts/colors/theme; full-word `Info`/`Save changes`/`Close` labels (no
  icon-only buttons); main-window auto-fit never runs for info windows.
- **Real examples:** `src/app/info_window.rs` (`show_window` identity/config,
  `render_body` order, `save_changes_enabled`), `src/app/info_window_details.rs`
  (readonly rows), `src/app/info_window_state.rs` (sessions, `pause_resume_events`,
  `counted_cost`), `src/app/action_drain.rs::drain_save_details` (deferred Save flow).
