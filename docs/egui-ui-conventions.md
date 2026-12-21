# egui UI Conventions

Conventions for future egui waves (3–6), derived from the Wave 2 app shell, the
Wave 3 info window and the 20261214 operator-feedback batch (window sizing §10,
card restyle §§4/11/12, History Remove/Restore §13 with amendments to §§3–5/7/8/11,
and Task 5 `Pause all` + the full Q1 repaint fix — §6 replaced outright, §§3/5/7/8/9
amended), the Wave 4 dialogs (§14/§15) and Wave 5 Task 1 (Settings tab §16 with
amendments to §§2/3/5/6/7/8/11/15) and Wave 5 Task 2 (whole-app layout orientation — the §10
orientation-switch rule implemented, with amendments to §§3/4/7/16; zero new style tokens)
and Wave 5 Task 3 (per-timer hourly rate at creation — the creation rate row §3 and the
card rate/total row §4 with amendments to §§5/7/8/11/16; no new style tokens and no new
debounce gates: the creation controls reuse the single creation gate).

## 1. Purpose

These rules keep new UI work consistent with the structure Wave 2 established: thin
renderers, egui-free state and logic, the two-site post-drain repaint rule (§6), and
the container gate.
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
- [13. History Remove/Restore (`egui::Modal`)](#13-history-removerestore-eguimodal)
- [14. Crash recovery (`egui::Modal`)](#14-crash-recovery-eguimodal)
- [15. Exit behavior & close interception (`egui::Modal` + viewport commands)](#15-exit-behavior--close-interception-egui-modal--viewport-commands)
- [16. Settings tab (dual persistence)](#16-settings-tab-dual-persistence)

## 3. Tab structure

- Tabs live in `src/app/tabs.rs`: a `Tab` enum (`Running`, `History`, `Settings`) with
  labels single-sourced from `Tab::label()` — never duplicate label strings.
- Render the selector row OUTSIDE any scroll region so it stays reachable on long lists.
- Tab content shape: optional creation controls (Running: the initial-time input row
  above the `New timer` + `Pause all` action row — 20261214 Task 5), then an orientation-dispatched
  card container (Wave 5 Task 2): `Vertical` keeps the vertical
  `egui::ScrollArea` list, `Horizontal` renders the SAME cards in ONE non-wrapped row inside
  `ScrollArea::both` (§10). No inner tab
  headings: the selector row is the sole tab title (20261214 Task 3). Keep creation
  controls outside the scroll region; put only the dynamic rows inside.
- **Initial-time (backdating) input (Wave 3 Task 1):** on Running only, one
  `ui.horizontal_wrapped` row sits above the Running action row, OUTSIDE the card
  `ScrollArea`: `Initial time:` (Body) then `HH`/`MM`/`SS` labels and `:` separators
  (Monospace), each with a `DragValue` editor. Default is `00:00:00`; HH is `0..=u32::MAX`
  (no day rollover), MM/SS clamp to `0..=59` (no carry into the next segment). The draft
  lives in `initial_time_draft.rs` (egui-free, never persisted, inline tests), is rendered
  by `initial_time_input.rs`, is owned by the shell across frames, and resets to
  `00:00:00` ONLY after a successful create. Invalid/empty typed text is value-safe (the
  draft keeps the last valid value) — add NO error dialog, toast or inline error label.
  History/Settings get no initial-time controls.
- **Creation rate row (Wave 5 Task 3, spec R7/R8/R10):** while the hourly-rate MODE is
  enabled the Running tab renders ONE additional `ui.horizontal_wrapped` row BETWEEN the
  initial-time row and the `INITIAL_TIME_ACTION_SPACING` gap, OUTSIDE the card
  `ScrollArea`: checkbox `Hourly rate` → read-only cached default symbol label → ONE
  `DragValue` editor (2 fixed decimals, speed 0.25, `0.0..=f64::MAX`,
  `update_while_editing(false)`, a `custom_parser` accepting only text that parses as
  `f64` AND passes `HourlyRate::new` — negative/NaN/infinite/malformed commits are
  impossible; the editor response is `labelled_by` the checkbox id). The row is rendered
  ONLY while the mode is enabled — mode OFF hides it entirely and stores no rate; the
  checkbox is gated solely by the reused creation gate (named `creation_row_enabled`
  helper) and the editor is additionally closed while unchecked (named
  `rate_editor_enabled`; it stays visible greyed — layout-stable). The decision lives in
  the shell-owned egui-free `CreationRateDraft` (like `InitialTimeDraft` in the shell,
  never in `AppState` nor egui memory, never persisted): seeded CHECKED with the cached
  default amount at boot, amount-only reconciled on a successful defaults save (the
  checked flag survives), reset to checked + default ONLY after a full create/save/reload
  success — an error preserves it. `New timer` copies it at click time: unchecked, invalid
  or mode-off ⇒ the payload `hourly_rate` is `None` (via
  `resolved_rate_for_mode(mode_enabled)`), so an unrated timer shows no rate/cost anywhere,
  even while the mode stays enabled.
  Editing the row never queues anything; only `New timer` marks the reused gate.
  History/Settings get no creation-rate row.
- **Running action row (20261214 Task 5, spec R1/R2):** after the initial-time row and
  the existing `INITIAL_TIME_ACTION_SPACING` gap sits ONE `ui.horizontal_wrapped` row:
  `New timer` first, then `Pause all`, entirely OUTSIDE the card `ScrollArea` (only
  cards and the exact `No active timers.` label scroll). `Pause all` renders whenever
  the Running tab renders — empty and paused-only sessions included — and lack of
  RUNNING timers or a closed gate DISABLES it with default `add_enabled` visuals; it
  is never hidden. Ordinary frames run only the emptiness check plus one gate
  predicate; the id capture happens on an accepted click only. No inner heading,
  confirmation, count or progress label is added, and History/Settings get no
  Pause-all control. Narrow windows may wrap the row; no custom breakpoint or fixed
  button width.
- **Settings tab structure (Wave 5 Task 1, spec R1/R7):** the Settings selector renders
  in the Vertical arrangement ONE vertical `egui::ScrollArea` — Horizontal (Wave 5 Task 2, DT2-1) lays the SAME sections out as ONE `horizontal_wrapped` row of self-contained vertical section columns inside `ScrollArea::both`, each at least `CARD_WIDTH_TARGET` wide, About right-most/last, the error column only while an error is present (§10) — (the selector row stays OUTSIDE — `tabs.rs`'s job) with
  the FIXED section order `Time display` → `Layout` → `Exit behavior` → `Hourly rate` →
  inline error row (only when present) → `About` ALWAYS last, sections separated by
  `style::SETTINGS_SECTION_SPACING` (12). Every section opens with a strong default-Body
  label (`egui::RichText::new(text).strong()`); no inner `Settings` heading anywhere — the
  selector row stays the sole tab title. Each control row is one `horizontal_wrapped` row:
  time display = `Show HH (hours)` checkbox → read-only Body text `MM (minutes) is always
  shown` → `Show SS (seconds)` checkbox; layout = radios `Vertical list` then `Horizontal
  list`; exit = radios `Close directly` / `Notify before close` / `Pause all running
  timers` / `Stop all running timers`; hourly rate = `Enable hourly rate mode` checkbox
  with the conditional `Default money symbol`/`Default hourly rate` editors and the
  `Save hourly rate defaults` button (§16). The error row is one `colored_label` in
  `ui.visuals().error_fg_color` with text `Settings save error: {error}` — never a modal,
  toast, focus steal or retry button. The About section is the single read-only line
  `TempusDeck v<version>` built from `env!("CARGO_PKG_VERSION")` (the crate's only
  occurrence; no hard-coded version, no editor/button/link).
- Wave 5 layout switching must re-render the same content in a different arrangement,
  not fork it into separate tab implementations (implemented exactly this way in Wave 5 Task 2:
  the `tabs/card_lists.rs` container dispatch and the `settings_tab.rs` DT2-1 dispatch reuse
  the identical cards, sections, order, empty labels, gates and actions in both orientations).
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
- **History Remove/Restore (20261214 Task 4):** the conditional `Restore` row sits
  ABOVE the History `ScrollArea`, OUTSIDE the scrolling, so it stays reachable with a
  long list and when every visible card has been removed; a zero-removal session
  renders NO row, spacer or removed-count label. Per-card `Remove` (§4) hides the
  card into the session temp table (§13) — history rendering only, never a DB delete.
  The exact `No stopped timers.` empty text stays also when all stopped rows are
  temporarily hidden; no second heading and no removed-count label.
- **Real examples:** `src/app/tabs.rs` — `Tab::label` (single-sourced labels),
  `TabView::show` + `show_selector_row` (selector outside the scroll region),
  `render_running_tab` / `render_history_tab` (creation controls → the orientation-dispatched
  card container for Running; conditional `show_restore_controls` row → the container for
  History — `tabs/card_lists.rs`, Wave 5 Task 2),
  `show_creation_controls` / `show_running_action_row` / `show_new_timer_button`,
  `src/app/pause_all_button.rs`, `src/app/initial_time_input.rs` and
  `src/app/creation_rate_input.rs` (the initial-time row, the Wave 5 Task 3 creation rate
  row, and the Task 5 action row).

## 4. TimerCard composition

- One card component (`TimerCard`) serves all states: `Running`, `Paused`, `Stopped`.
- Top-to-bottom order (20261214 Task 2 restyle; Wave 5 Task 3 adds the optional rate row):
  name → counter row (live elapsed
  left, lifecycle glyph icons right) → `From:` [→ rate/total row, rated timers only] →
  `To:` (stopped cards) → `Info` row.
  Running and Paused cards show `From:` only; Stopped cards show `From:` then
  `To:` (preserving the existing `-` stop fallback).
- **Card rate/total row (Wave 5 Task 3, spec R5):** a timer WITH a rate renders ONE
  read-only label directly after the `From:` row (before the optional `To:`), at the
  16 px timestamp tier — `style::TIMER_TIMESTAMP_TEXT_SIZE` REUSED, no new token — in the
  pinned format `Rate: ¤ 25.00/h — Total: ¤ 12.50` (two decimals, em-dash separator; the
  symbol is the CACHED default money symbol per D1 — only the amount is stored per timer,
  `currency_symbol` stays NULL and symbol changes never alter stored amounts). The total
  is rate × counted time through the REUSED egui-free `counted_cost`: Running recomputes
  live every frame, Paused/Stopped stay frozen on the counted total; cost absence or an
  elapsed error renders `Total: unavailable`. An UNRATED timer renders NO rate content at
  all (even while the mode is enabled), and enabling/disabling the mode never adds or
  removes the row from running or historical timers. The row is display-only: no
  interaction, no debounce key, no queueing. The launch-height estimates stay frozen —
  the conditional creation row is a recorded ≈32 px accepted estimate-drift risk while the
  mode is on (D3; no `style.rs`/`window_sizing.rs` change). All rendering plus the pure
  text/decision helpers live in the crate-private `card_rate_row.rs` (its own
  file-cap-safe module beside `timer_card.rs`, egui-free `#[path]` tests);
  `timer_card.rs`'s param object gained `money_symbol: &'a str`, captured ONCE per list by
  `tabs/card_lists.rs::render_cards` (zero per-card allocation).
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
   accessibility label carrying the word Pause/Resume/Stop; the tertiary bottom action
   row is ONE `ui.horizontal_wrapped` row below the dates — full-word `Info` first in
   every state, plus `Remove` only on Stopped cards (20261214 Task 4, §13). Display
   format is human-readable; storage stays ISO (`format_iso_utc`/`parse_iso_utc` unchanged,
   never shown raw on the card). Do not restyle individual buttons per card.
- Buttons are STATE-VALID only via an exact `TimerState` match — Running: Pause + Stop +
  Info; Paused: Resume + Stop + Info; Stopped: Info + Remove (lifecycle actions render as
  glyph icons in the counter row; `Info`/`Remove` stay full-word text buttons). `Remove`
  hides the card into the session temp table only (§13) — not a lifecycle transition, no
  per-card style override, its visible text is the accessibility label, and its one-row
  composition keeps `CARD_HEIGHT_ESTIMATE` at 208. There is no Start
  button: creation IS start. The `Info` button is the details/editing entry point (§12), not
  a lifecycle transition, and is allowed in History.
- The card is a param object (`TimerCard`) per the max-args rule; do not grow its
  constructor argument list.
- The card name stays display-only (`display_name()`); name/comment editing lives only in
  the per-timer info window (§12), never inline on the card row — History rows are fully
  readonly otherwise, excepting only the session-only `Remove` hide of the 20261214
  Task 4 (§13; no DB write).
- **Real examples:** `src/app/timer_card.rs` — `TimerCard::show` (frame + top-to-bottom
  order), `render_counter_row` / `render_lifecycle_buttons` (exact `TimerState` match),
  `render_timestamps` (which since Wave 5 Task 3 calls `card_rate_row::show_rate_row`
  immediately after the `From:` label), `render_info_button` / `render_remove_button` /
  `render_bottom_actions` (the Stopped Info+Remove row),
  `action_glyph` / `action_label` / `lifecycle_button`;
  `src/app/tabs/card_lists.rs::render_cards` (child module of the Wave 5 Task 2 container
   split) builds one card per stored timer in BOTH orientations — only the container differs.

## 5. Debounce (`DebounceClock`)

- Window: 300 ms (`BUTTON_DEBOUNCE_MS`). Gates are keyed per `(timer id, DebounceAction)`
  where the app-level `DebounceAction` is `Transition(TimerAction)` (lifecycle),
  `OpenInfo`, `SaveDetails` or `RemoveHistoryTimer` (20261214 Task 4) — Info/Save/Remove
  never join the domain `TimerAction`, its
  transition table or persistence. Different timers and different action kinds never
  block each other (an open-Info click never blocks Save). Creation keeps its independent
  gate (`allow_creation` / `mark_creation_used`).
- **History Restore gates (20261214 Task 4, spec R6):** the History section `Restore`
  button and the modal `Yes` button use TWO independent global optional-instant gates
  beside the creation gate (`allow_history_restore_prompt` /
  `mark_history_restore_prompt_used`, `allow_history_restore` /
  `mark_history_restore_used`), both on the same 300 ms `DEBOUNCE_WINDOW`. Never a
  sentinel timer id for either; one gate is never reused for prompt and confirmation,
  so opening the prompt cannot disable `Yes` (and vice versa). `No`, Escape, backdrop
  dismissal, tab switching and info-window Close are UI dismissal/navigation and are
  NOT debounced.
- **Pause-all gate (20261214 Task 5, spec R7):** the Running tab `Pause all` button uses
  ONE independent global optional-instant gate beside creation and the two Restore gates
  (`allow_pause_all` / `mark_pause_all_used` on the same 300 ms `DEBOUNCE_WINDOW`).
  Never a sentinel timer id and never a `DebounceAction` key. Marking Pause all never
  closes the creation, both Restore, Transition, OpenInfo, SaveDetails or
  RemoveHistoryTimer gates, and marking any of those never closes Pause all; the button
  never marks the per-timer Transition gates of the timers it pauses.
- **Crash-recovery gates (Wave 4 Task 2, spec R13):** the crash modal's `Restore`
  and `Pause all` buttons use TWO INDEPENDENT global optional-instant gates
  (`allow_crash_restore` / `mark_crash_restore_used`, `allow_crash_pause_all` /
  `mark_crash_pause_all_used`) on the same 300 ms `DEBOUNCE_WINDOW`. Marking one
  never closes the other or any pre-existing gate (including the Running tab's
  separate `allow_pause_all`); neither uses a sentinel timer id nor a
  `DebounceAction` key. Dismissal is not debounced. See §14.
- **Exit-dialog gates (Wave 4 Task 3, spec R9):** the exit modal's `Close` and `Cancel`
  buttons use TWO INDEPENDENT global optional-instant gates
  (`allow_exit_close` / `mark_exit_close_used`, `allow_exit_cancel` /
  `mark_exit_cancel_used`) on the same 300 ms `DEBOUNCE_WINDOW`. Marking one never
  closes the other or any pre-existing gate; Escape/backdrop dismissal is NOT
  debounced, and automatic pause/stop-on-close marks neither gate. Neither uses a
   sentinel timer id nor a `DebounceAction` key. See §15.
- **Settings gates (Wave 5 Task 1, spec R16):** the Settings tab controls use FIVE
  INDEPENDENT global optional-instant gates declared in the private child
  `src/app/debounce/settings.rs` (`SettingsGates` struct + the ten allow/mark methods), all
  on the same 300 ms `DEBOUNCE_WINDOW`: `allow_segment_visibility` /
  `mark_segment_visibility_used` (both HH/SS toggles), `allow_layout_orientation` /
  `mark_layout_orientation_used`, `allow_exit_behavior_setting` /
  `mark_exit_behavior_setting_used` (the SETTINGS radios — DISTINCT gates from the exit
  modal's `allow_exit_close`/`allow_exit_cancel`, which stay independent),
  `allow_hourly_rate_mode` / `mark_hourly_rate_mode_used` and `allow_hourly_rate_defaults`
  / `mark_hourly_rate_defaults_used` (the explicit Save button only). Never a sentinel
  timer id, never a `DebounceAction` key, and never a periodic repaint for gate expiry.
  The five gates are mutually independent and independent of every pre-existing gate in
  BOTH directions (incl. exit-modal Close/Cancel and Running Pause-all); settings marks
  never close the per-timer transition gates. The symbol/rate EDITORS are never gated —
  only accepted clicks and the Save mark their gate. See §16.
- **Combined creation gate (Wave 3 Task 1; extended by Wave 5 Task 3):** the one per-frame
  `allow_creation()` boolean feeds ALL creation controls — the three initial-time
  `DragValue` editors, the `New timer` button and, since Wave 5 Task 3, the creation-rate
  checkbox and its `DragValue` editor — through `ui.add_enabled`, so for 300 ms after an
  accepted click every creation control renders disabled (no duplicate creation, no segment
  or rate edit mid-gate). The hourly-rate creation row adds NO new debounce gate
  (`debounce.rs` is unchanged — single-gate reuse, spec R8). Editing a segment or the rate
  never calls `mark_creation_used`; only `New timer` does, once and before queueing the
  copied `OffsetSegments` + the mode-gated `hourly_rate` decision. The card rate/total row
  (§4) is display-only — no interaction, no gate, no queueing. Per-timer action gates stay
  independent.
- Mandatory pattern for every clickable action: check `allow` / `allow_creation` /
  `allow_history_restore_prompt` / `allow_history_restore` / `allow_pause_all` /
  `allow_crash_restore` / `allow_crash_pause_all` / `allow_exit_close` /
  `allow_exit_cancel` / the five settings gates `allow_segment_visibility` /
  `allow_layout_orientation` / `allow_exit_behavior_setting` / `allow_hourly_rate_mode` /
  `allow_hourly_rate_defaults` →
  render with `ui.add_enabled` → on click call the matching `mark_used` /
  `mark_creation_used` / `mark_history_restore_prompt_used` /
  `mark_history_restore_used` / `mark_pause_all_used` /
  `mark_crash_restore_used` / `mark_crash_pause_all_used` /
  `mark_exit_close_used` / `mark_exit_cancel_used` / `mark_segment_visibility_used` /
  `mark_layout_orientation_used` / `mark_exit_behavior_setting_used` /
  `mark_hourly_rate_mode_used` / `mark_hourly_rate_defaults_used` →
  queue the action (`TabAction`). Never apply the action inline in the renderer.
- `DebounceClock` is egui-free and uses an injected `Instant` clock for unit tests (moved
  to `src/app/debounce_tests.rs` via `#[path]` when the gate keys were generalized).
- **Real examples:** `src/app/debounce.rs` (gate) + `src/app/debounce_tests.rs` (fake-clock
  boundary and cross-key independence tests);
  the full mandatory pattern at the call sites `src/app/timer_card.rs::render_action_button`
  (per-timer gate), `src/app/timer_card.rs::render_info_button` /
  `render_remove_button` and `src/app/info_window.rs::render_save_button`
  (OpenInfo/SaveDetails/RemoveHistoryTimer gates) and
  `src/app/tabs.rs::show_creation_controls` / `show_new_timer_button` /
  `show_restore_controls`, `src/app/history_restore_dialog.rs::render_yes_button`
  (the creation and the two Restore gates feeding the buttons) and
  `src/app/pause_all_button.rs::show` (Task 5: `allow_pause_all` → `add_enabled` →
   `mark_pause_all_used` → queue, with the named `pause_all_enabled` compound predicate)
   and the Wave 5 Task 1 settings call sites `src/app/settings_choice_controls.rs`
   (gate → `add_enabled` → validate → mark → clear the session error → queue) and
   `src/app/settings_hourly_rate.rs` (`save_defaults_enabled` named predicate gating the
   explicit Save).

## 6. Repaint cadence rule

Replaced outright by 20261214 Task 5 (spec R18–R24 — the approved full Q1 fix). The
shell has exactly TWO application repaint call sites, both AFTER the action drain, in
this order:

- Keep the single post-render action drain. `ActionDrain::drain` returns `repaint_required`, true iff at least one accepted Create/Apply, row-moving History Remove, nonempty History Restore, or settings `UpdateSettings` (accepted OR failed — Wave 5 Task 1) ran; all other no-op outcomes are false.
- Immediately after the drain, call `ctx.request_repaint()` exactly once iff `repaint_required` is true. This supplies one follow-up frame for state drained after rendering.
- Keep the separate sole `request_repaint_after(TICK_INTERVAL_MS)` call site after that immediate request, guarded by `AppState::has_running_timers()`.
- Never request an immediate repaint for OpenInfo, SaveTimerDetails, OpenHistoryRestoreDialog, rejected/stale/no-op actions, or an empty drain. Never add an unconditional per-frame repaint or a paused/stopped/empty periodic cadence.
- A follow-up frame with an empty queue and no RUNNING timers requests no repaint, so the immediate request cannot busy-loop. Clock discipline remains one display read plus one per drained Create/Apply.

Per-action matrix summary (spec R18, OR-accumulated in queue order — never short-circuit,
never an action-variant pre-scan): accepted `CreateTimer` → `true`; accepted `Apply` →
`true`; `RemoveHistoryTimer` that moved a visible row → `true`; `RestoreRemovedHistoryTimers`
with nonzero pre-drain removed count → `true` (even if the ignored reconciliation reload
later fails); rejected/failed/stale/unknown outcomes, repeated/no-row-moved Remove,
empty-temp Restore, `OpenInfo` (accepted, idempotent or unknown), `SaveTimerDetails`
(success or failure), `OpenHistoryRestoreDialog` and an empty drain → `false`. Wave 5 Task 1
(spec R17/R21) adds: `UpdateSettings` → `true` for BOTH outcomes — success changes the
resolved settings snapshot (immediate follow-up for card formatting and the error row's
disappearance), failure changes the inline error row; a following empty drain still returns
`false` (no-self-loop witness, tested in `action_drain/settings_tests.rs`).

`OpenInfo`, `SaveTimerDetails` and `OpenHistoryRestoreDialog` mutate session state only
after their renderers already ran and are deliberately NOT guaranteed a same-frame
repaint (spec R20 exclusions) — never "fix" them locally, never reorder the renderers.
No `request_discard`, no timer/thread, no unconditional request, no Pause-all-only
predicate is permitted.

- Q1 (paused-only stale-frame risk) is addressed by the accepted-change immediate repaint
  implemented 2026-12-14; Windows operator confirmation is PENDING (OP-T5-9). Container
  evidence is not runtime proof.
- **Real examples:** `src/app/tempus_deck_app.rs::update` (the TWO post-drain call
  sites: guarded immediate `ctx.request_repaint()` then the RUNNING-only 250 ms
  `ctx.request_repaint_after`); `src/app/app_state.rs::has_running_timers` (predicate,
  tested in `src/app/app_state_ticking_tests.rs`).

## 7. Immediate-mode data flow

- State lives in `AppState` (egui-free); UI files are thin renderers and delegators.
- User actions are queued as `TabAction` and drained by the shell after rendering. The
  shell `update` order is fixed: one-shot sizing (restore-first, §10) → in-memory
  geometry snapshot capture (§10) → frame action vector + native close interception
  (Wave 4 Task 3, §15) → one display `now_unix()` → cards →
  currently open info windows (same frame `now`) → History restore modal, only while
  open (20261214 Task 4, §13) → crash-recovery modal, only while its one-shot boot
  state is open (Wave 4 Task 2, §14) → exit confirmation modal, only while open and
  last/topmost (Wave 4 Task 3, §15) → one action drain returning `repaint_required` → its `orientation_switch` report consumed once by
   `apply_orientation_switch` (Wave 5 Task 2, the single non-boot fit, §10)
  → post-drain checkpoint scheduling `save_checkpoint_after_drain(display now)`,
  skipped while the crash prompt is open → one immediate `ctx.request_repaint()` iff
  the drain returned `repaint_required` → running-only 250 ms cadence (20261214 Task 5, §6)
  → deferred `close_after_drain_if_authorized` (Wave 4 Task 3, §15).
- **Exit behavior (Wave 4 Task 3, §15):** NO new `TabAction` — the interception child
  queues one existing `Apply(Pause)`/`Apply(Stop)` per request-time RUNNING id; the
  drain's existing rollback-and-continue and §6 classification apply; the programmatic
  Close is sent only after the complete drain and both post-drain repaint sites.
- NO direct DB writes from UI code: all writes go through `AppState` → `TimerRepository`.
- NO per-frame DB reads: DB access only at boot and on `reload_from_db()` after state
  changes or error recovery, plus the window-geometry boot `get` and single clean-exit
  `set` (§10); frames read in-memory lists only. Settings add the same shape: the portable
  file + six `settings` rows are read ONCE at boot (zero boot writes) and written ONLY by
  a drained save (§16); the Settings tab and cards read the cached snapshot per frame.
- **Settings data flow (Wave 5 Task 1, §16):** boot-only reads (one portable-file read +
  six DB gets resolved per field file > DB > default, ZERO writes); drain-only dual writes
  (portable FILE first, then the six DB rows; the in-memory cache commits only after BOTH
  succeed); granular copied `SettingsUpdate` payloads queued as
  `TabAction::UpdateSettings { update }`; hourly-default drafts + the inline save error are
  shell-owned egui-free `SettingsSession` state (NOT `AppState`, NOT egui memory, never
  persisted); no renderer touches a repository or the file; no per-frame DB/file IO.
- **Creation-rate data flow (Wave 5 Task 3, §3/§4):** the `New timer` click queues
  `TabAction::CreateTimer { initial_segments, hourly_rate }` — the two-field click-time
  copy, `hourly_rate` resolved through `resolved_rate_for_mode` (mode off, unchecked or an
  invalid amount ⇒ `None`) — and the drain converts it into the egui-free `TimerCreation`
  DTO, calling `AppState::create_rated_timer` (private child `app_state/creation.rs`, the
  file-cap extraction; the legacy `create_timer` keeps its signature and delegates with
  `TimerCreation::without_rate`). `Timer::start` validates the amount at the domain
  boundary; the rate is IMMUTABLE after start (no domain/persistence rate mutator exists;
  no schema change — the stored row carries the amount only, `currency_symbol` stays
  NULL). Both shell-owned creation drafts reset ONLY on a full create/save/reload success
  and survive an error byte-identical; the drain reads the current default amount through
  the shared `cached_default_rate_amount` (`pub(super)` in the `action_drain/settings.rs`
  child — the single cached-default chain). Renderers still never call `AppState` directly.
- One display `now_unix()` per frame, plus one per drained Create/Apply; OpenInfo/Save and
  the three History Remove/Restore actions read no clock; `clock.rs` is the sole
  `SystemTime::now()` call site.
- Error policy: operation errors are a no-op plus a defensive `reload_from_db()` in the
  UI layer; no logging dependency in Wave 2.
- Extending actions (Wave 3+): add the `TabAction` variant in `src/app/tab_action.rs` (since
  Wave 5 Task 1 the enum lives there, re-exported through `tabs.rs`), queue it
  from the renderer, handle it in `src/app/action_drain.rs::ActionDrain::drain` (the
  egui-free dispatcher called by `src/app/tempus_deck_app.rs::drain_actions`; settings
  handling lives in the private `action_drain/settings.rs` child) — the
  exhaustive `match` forces every new action to be wired. Renderers never call `AppState`,
  `TimerRepository`, the settings store or domain mutation methods directly.
- **History Remove/Restore actions (20261214 Task 4):** `TabAction::RemoveHistoryTimer
  { timer_id }`, `OpenHistoryRestoreDialog` and `RestoreRemovedHistoryTimers` drain
  through the same `ActionDrain` (its param object gained `history_restore_dialog`),
  in queue order and with NO clock read in any arm: Remove hides in memory and, only
  when a row moved, runs the existing info-window synchronization (no reload); Open
  opens the dialog with the live removed count (zero stays closed, no sync/reload);
  confirmed Restore dismisses the dialog defensively, restores in memory (reload
  `StorageError` ignored under the no-new-error-surface policy, §13) and synchronizes
  info windows exactly once. The shell renders the modal after info windows and before
  the single drain.
- **Pause all (20261214 Task 5):** NO new `TabAction` variant — the button queues one
  existing `Apply(Pause)` per click-time RUNNING id, taken from
  `AppState::running_timers()` only, in ascending persisted-creation (`ORDER BY id`)
  slice order — not the visual newest-first card order. Each action keeps the existing
  per-Apply drain timestamp, persisted transition and canonical reload. A stale or
  invalid Pause (stopped/paused between click and its turn) errors, rolls back only
  that timer's transaction and the drain continues with the remaining actions: no
  bulk rollback, no all-or-nothing atomicity, no new error surface. The accepted
   changes are what set §6's `repaint_required`.
- **Crash-recovery Pause all (Wave 4 Task 2, §14):** NO new `TabAction` variant —
  the crash modal queues one existing `TabAction::Apply { action: Pause }` per
  click-time `AppState::running_timers()` id in ascending persisted-creation
  slice order, and the SAME `ActionDrain` handles those actions with their
  existing per-Apply timestamp, persistence, reload and §6 classification;
  Restore queues nothing. The crash Pause-all gate is independent of the
  Running-tab `allow_pause_all` gate (§5). No bulk repository path is added.
- **Real examples:** `src/app/app_state.rs` (egui-free state; writes only via
  `TimerRepository`), `src/app/app_state/creation.rs` (Wave 5 Task 3: creation methods
  extracted from `app_state.rs` for the file cap), `src/app/tempus_deck_app/views.rs`
  (Wave 5 Task 3: the two shell view helpers moved VERBATIM for the file cap, call sites
  unchanged),   `src/app/action_drain.rs::ActionDrain::drain` (post-render drain returning
  `repaint_required` — Task 5 §6 — plus defensive reload, extracted from the shell),
  `src/app/clock.rs::now_unix` (the only `SystemTime::now()` site —
  `src/app/debounce.rs`'s injected `Instant` clock is the sanctioned monotonic exception
  for click gates).

## 8. Test placement

- egui-free logic (app state, debounce) carries its own tests: inline `#[cfg(test)]` or
  `#[path]` split files, with in-memory SQLite like `persistence/tests/`.
- Rendering files (`tabs.rs`, `timer_card.rs`, `tempus_deck_app.rs`, `initial_time_input.rs`,
  `info_window.rs`, `info_window_details.rs`, `history_restore_dialog.rs`,
  `crash_recovery_dialog.rs`, `pause_all_button.rs`, `exit_confirm_dialog.rs`,
  `tempus_deck_app/exit.rs`, and since Wave 5 Task 1 `settings_tab.rs` +
  `settings_hourly_rate.rs` and since Wave 5 Task 3 `creation_rate_input.rs` + the
  extracted `tempus_deck_app/views.rs`)
  stay thin and untested; their egui-free logic lives in `info_window_state.rs` /
  `action_drain.rs` / `history_restore_dialog_state.rs` / `settings_session.rs` /
  `settings_choice_controls.rs` (whose enabled helpers are unit-tested without any egui
  context) / `settings/`, so window behavior is testable
  without an egui context (sessions even
  use the private `open_timer` constructor — no repository fixture needed).
- egui-free app-state `#[path]` test modules share their fixtures (`in_memory_repository`,
  `sources`, `zero_segments`) via one `test_helpers` module (`app_state_test_helpers.rs`,
  declared `#[cfg(test)] #[path]` from `app_state.rs`) instead of re-declaring them per file;
  the egui-free `initial_time_draft.rs` carries inline `#[cfg(test)]` tests.
- Every `src/` change passes the container gate (`scripts/dev-checks.sh`) before commit.
- **Real examples:** `#[path]` test splits `src/app/app_state_tests.rs` /
  `src/app/app_state_ticking_tests.rs` / `src/app/app_state_backdating_tests.rs` /
  `src/app/app_state_details_tests.rs` / `src/app/app_state_history_tests.rs`
  (20261214 Task 4: remove/reload-partition/restore/restart, declared at
  the bottom of `src/app/app_state.rs`; in-memory SQLite via `Connection::open_in_memory`
  through the shared `src/app/app_state_test_helpers.rs`),
  `src/app/action_drain_history_tests.rs` (Task 4 drain integration, declared from
  `src/app/action_drain.rs`; local fixtures because the app_state test helpers are
  unreachable from this module), `src/app/action_drain_pause_all_tests.rs` (Task 5
  Pause-all drain integration) + its sibling fixture module
  `src/app/action_drain_pause_all_test_helpers.rs`, and
  `src/app/action_drain_repaint_tests.rs` (Task 5 accepted-change repaint
  classification per §6) + its nested `#[path]` child
  `src/app/action_drain_repaint_test_helpers.rs` — the Task 5 modules are declared
  from `src/app/action_drain.rs` (the repaint helper from its test file) with local
  in-memory fixtures,
  `src/app/history_restore_dialog_state_tests.rs`
  (Task 4 dialog state, declared from `src/app/history_restore_dialog_state.rs`),
  `src/app/info_window_state_tests.rs` +
  `src/app/info_window_derived_tests.rs` (declared from `src/app/info_window_state.rs`),
  `src/app/info_window_lifecycle_tests.rs` (nested `#[path]` child declared from
  `src/app/info_window_state_tests.rs`) and `src/app/debounce_tests.rs` (declared from
   `src/app/debounce.rs`; the former inline tests moved out to respect the 200-line file
   rule; incl. the Task 5 Pause-all 300 ms boundary and cross-gate independence);
   Wave 4 Task 2 adds `src/app/checkpoint_store_tests.rs` (declared from
   `checkpoint_store.rs`, nine real in-memory SQLite / injected-time scenarios),
   `src/app/crash_recovery_dialog_state_tests.rs` (declared from
   `crash_recovery_dialog_state.rs`, five one-shot/focus/idempotence scenarios) and
   `src/app/debounce_crash_recovery_tests.rs` (a SECOND `#[path]` child of
   `debounce.rs` so the frozen `debounce_tests.rs` stays unchanged, three boundary
   and cross-independence scenarios);
   Wave 4 Task 3 adds `src/app/exit_behavior_tests.rs` (seven codec/default/directive/
   store scenarios via real in-memory SQLite), `src/app/exit_confirm_dialog_state_tests.rs`
   (five one-shot open/focus/confirm/dismiss/reopen scenarios),
   `src/app/debounce_exit_tests.rs` (a THIRD `#[path]` child of `debounce.rs` so the
   frozen `debounce_tests.rs` stays unchanged, three boundary/cross-independence
   scenarios) and `src/app/action_drain_exit_tests.rs` (two Stop-all and
   stale-continuation drain scenarios declared from `action_drain.rs`, reusing the
   Pause-all fixtures); the renderer files `exit_confirm_dialog.rs` and
   `tempus_deck_app/exit.rs` are untested by design (§15).
   Wave 5 Task 1 adds the settings-module tests `src/settings/app_settings_tests.rs` (3),
   `src/settings/layout_orientation_tests.rs` (2), `src/settings/exit_behavior_tests.rs`
   (2 moved codec scenarios), `src/settings/hourly_rate_defaults_tests.rs` (8),
   `src/settings/settings_codec_tests.rs` (4), `src/settings/portable_settings_tests.rs`
   (10 real-file tests in unique gitignored `target/settings-tests/` dirs, each cleared best-effort at creation against PID-reuse leftovers — Wave 5 Task 4, via the test-only
   `src/settings/test_helpers.rs`) and the store files `src/settings/app_settings_store_tests.rs`
   (7) + `src/settings/app_settings_store_failure_tests.rs` (5, `PRAGMA query_only` /
   directory-as-path failure injection) — all declared `#[path]` from their production
   owners; the app-side `src/app/settings_session_tests.rs` (10, incl. the four review-cycle dirty-comparison tests),
   `src/app/settings_choice_controls_tests.rs` (1, egui-free enabled matrix),
   `src/app/debounce/settings_tests.rs` (4, declared from `debounce/settings.rs`),
   `src/app/action_drain/settings_tests.rs` (3) + `src/app/action_drain/settings_rate_tests.rs`
   (3, both declared from `action_drain/settings.rs`), and the file-cap split
   `src/app/action_drain_repaint_extra_tests.rs` (four repaint tests moved VERBATIM as a
   nested `#[path]` child of `action_drain_repaint_tests.rs`); the shell's
   `src/app/exit_behavior_tests.rs` is trimmed to the 4×2 close-directive matrix.
   Wave 5 Task 3 adds `src/app/creation_rate_draft_tests.rs` (8 scenarios, `#[path]` from
   `creation_rate_draft.rs`), `src/app/app_state_creation_tests.rs` (4, from
   `app_state.rs`), `src/app/action_drain_creation_tests.rs` (3, from `action_drain.rs`),
   `src/app/card_rate_row_tests.rs` (6, from `card_rate_row.rs`; the fixture reuses the
   shared `test_helpers::zero_segments`) and TWO new scenarios in
   `src/app/action_drain/settings_rate_tests.rs` (5 total: defaults-save success
   reconciles the creation draft amount-only, a mode toggle never touches it) — all
   egui-free, real in-memory SQLite where a repository is needed; the 29 `ActionDrain`
   fixture literals and the two `CreateTimer` literals were synced mechanically with NO
   assertion weakened, and the untouched domain/persistence round-trip suites remain the
   lifecycle-immutability authority; `creation_rate_input.rs` is an untested renderer by
   design and the extracted `tempus_deck_app/views.rs` is behavior-unchanged.
    persistence coverage in
  `src/persistence/tests/timer_details_update_tests.rs`; inline `#[cfg(test)] mod tests` in
  `src/app/clock.rs`, `src/app/data_dir.rs`,
  `src/app/initial_time_draft.rs`. `src/app/tabs.rs`,
  `src/app/timer_card.rs`, `src/app/initial_time_input.rs`, `src/app/info_window.rs`,
  `src/app/info_window_details.rs`, `src/app/history_restore_dialog.rs`,
   `src/app/pause_all_button.rs`, `src/app/settings_tab.rs`,
   `src/app/settings_hourly_rate.rs` and
   `src/app/tempus_deck_app.rs` carry no tests by design.

## 9. Known gaps / observations

- `scripts/dev-checks.sh:45` runs clippy WITHOUT `--all-targets`, so `#[cfg(test)]` code
  is not linted. This is a known gap for a future wave — do not fix it ad hoc in a UI task.
- The paused-only stale-frame risk (Q1, escalated in the consolidated report's issues
  register `.kilo/plans/20261210-wave2-ui-polish-consolidated-frontend-verification.md`)
  has its planner-approved FULL amendment implemented 2026-12-14 (Task 5): the
  accepted-change immediate repaint of §6. Q1 stays OPEN until Windows operator
  confirmation OP-T5-9 passes — container tests prove classification/wiring, not frame
  delivery — and a reproduced stale frame must be recorded, NOT patched during
  validation.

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
  create/pause/resume/stop actions never auto-resize — user resizes are kept; the sole
  non-boot/launch resize is the accepted orientation-switch re-fit (below).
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
- **Orientation switch (Wave 5 — IMPLEMENTED in Task 2):** `fit_window_to_content`
  (orientation-dispatched) plus the shell's private `orientation: WindowOrientation` field
  (the type IS `settings::LayoutOrientation`, re-exported under the old name since Task 1)
  is the APPLIED orientation-switch path: `with_state` seeds the shell field from the cached
  resolved `AppSettings` (boot-only; `Vertical` is only the no-source default), and an
  accepted `SettingsUpdate::LayoutOrientation` save (complete dual persistence, §16) is
  reported through `ActionDrain.orientation_switch` and consumed exactly once, right after
  the drain, by `tempus_deck_app/window.rs::apply_orientation_switch`: assign the shell
  field, then fit through the unchanged hook (`content_size` → floor at the orientation base
  minimum → monitor cap LAST, monitor `None` = uncapped single send never polled/retried →
  `MinInnerSize` then `InnerSize`). The drain's follow-up frame re-renders Running, History
  AND Settings in the new arrangement: card containers dispatch in `tabs/card_lists.rs`
  (`Vertical` = the unchanged stacked `ScrollArea::vertical`; `Horizontal` = ONE non-wrapped
  card row inside `ScrollArea::both`, matching the frozen `row_width`/`horizontal_content_size`
  basis; empty-state labels stay inside the scroll area and creation/action/Restore rows
  outside every container) and Settings follows the DT2-1 column dispatch (§3) — identical
  content, order, labels and gates, zero new `style.rs` tokens, no per-orientation fork. A
  failed save or a no-op click on the already-selected radio reports `None`: no assignment,
  no fit, the existing inline error row appears instead. This re-fit is the ONLY
  non-boot/launch resize; geometry persistence and the restore-first launch precedence are
  unchanged.
- **Derived `style.rs` constants (pinned by spec R15, aliases only — never
  independently tuned):** `WINDOW_VERTICAL_CHROME` 184, `EMPTY_LIST_WIDTH`
  520, `VERTICAL_MIN_WINDOW_WIDTH` 520, `HORIZONTAL_MIN_WINDOW_HEIGHT` 208.
- **Real examples:** `src/app/window_geometry.rs` +
  `src/app/window_geometry_tests.rs` (codec, validation, store cadence);
  `src/app/window_sizing.rs` + `src/app/window_sizing_tests.rs` (formulas,
  minima, floor/cap);   `src/main.rs::boot_app_state` / `initial_window_size`;
  `src/app/tempus_deck_app/window.rs::apply_initial_window_size_once` /
  `apply_restored_size_once` / `fit_window_to_content` / `apply_orientation_switch` /
  `capture_geometry_snapshot` (`window.rs` was extracted behavior-unchanged by the 20261214
  Task 4 file-cap split; Wave 5 Task 2 then added `apply_orientation_switch` as the single
  non-boot fit consumer) and
  `src/app/tempus_deck_app.rs::on_exit`.

## 11. Style policy (`style.rs`)

- `src/app/style.rs` is the SINGLE source of all visual constants: text sizes
  (Body 18, Heading 24, Button 16, Small 14, Monospace 18, Elapsed 32), the five
  Task 2 card-local metrics (`TIMER_NAME_TEXT_SIZE` 20 with bold strong text,
  `TIMER_TIMESTAMP_TEXT_SIZE` 16, `ACTION_ICON_TEXT_SIZE` 28,
  `ACTION_ICON_BUTTON_SIZE` 44, `ACTION_ICON_SPACING` 8 — card-local
  RichText/button metrics, NOT new global text styles;
  `TIMER_TIMESTAMP_TEXT_SIZE` is card-only: info-window rows keep Body),
   spacing (`CARD_SECTION_SPACING` 8, `CARD_SPACING` 12, and the History action gap
   `HISTORY_ACTION_SPACING` 8 — 20261214 Task 4's ONLY new style token, pinned by spec
    R16: the trailing spacer of the Restore row and the modal prompt/Yes-No gap;
    `CARD_HEIGHT_ESTIMATE` stays 208 for the wrapping Info+Remove row), the Settings-tab
    section gap `SETTINGS_SECTION_SPACING` 12 (Wave 5 Task 1's only new style token, pinned
    by R7 of `.kilo/plans/20261217-wave5-task1-settings-tab-frontend-spec.md`: the fixed
    section/error/About gaps — the hourly-rate decimals/drag-speed constants are BEHAVIOR
    constants in `settings_hourly_rate.rs`, NOT style tokens), the creation-input metrics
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
- **Wave 5 Task 3 adds NO new style token:** the card rate/total row reuses
  `TIMER_TIMESTAMP_TEXT_SIZE` (16 px) at the timestamp tier and the creation-rate row adds
  no spacing/size constant (`INITIAL_TIME_ACTION_SPACING` unchanged); the
  `CREATION_RATE_DECIMALS`/`CREATION_RATE_DRAG_SPEED`/`CREATION_RATE_LABEL` constants in
  `creation_rate_input.rs` and `MONEY_DECIMAL_PLACES` in `card_rate_row.rs` are
  behavior/format constants local to those renderers, mirroring the Wave 5 Task 1 pattern
  in `settings_hourly_rate.rs`. The rate editor keeps the established `Response::labelled_by`
  accessibility pattern — labelled by the row's checkbox id, the same technique as the
  Settings symbol/rate editors and the info-window fields (no new labeling convention).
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

## 13. History Remove/Restore (`egui::Modal`)

20261214 operator-feedback Task 4 (spec
`.kilo/plans/20261214-feedback-task4-history-remove-restore-frontend-spec.md`,
R1–R16). The History tab can hide stopped cards for the session and bulk-restore
them through a confirm modal; nothing in this flow writes to the database.

- **Session temp table (in-memory only):** `AppState` owns a private
  `HistoryRemovals` member (egui-free child module
  `src/app/app_state/history_removals.rs`) wrapping one `Vec<StoredTimer>`.
  Empty at every app open BY CONSTRUCTION (`HistoryRemovals::default()`
  initialized before the boot `reload_from_db`); never persisted — no SQLite temp
  table, settings row, file or shutdown cleanup, no schema/`SCHEMA_VERSION` change.
  DB rows are NEVER deleted: Remove moves a visible stopped row by value into temp
  (no clone, zero repository calls); close/crash simply drops the vector and a
  restart starts clean with every persisted stopped row visible again.
- **Reload-partition semantics:** every `reload_from_db()` passes the freshly
  loaded stopped rows through `HistoryRemovals::partition_stopped_rows`, so a
  reload can never unhide a session removal. Empty temp returns the loaded vector
  directly (allocation-free fast path); non-empty temp rebuilds temp from the
  SQL-ordered rows (removed snapshots refresh from the DB; an id gone from
  persisted stopped rows drops out) and returns the rest as the visible list.
  Running/paused/merged-active ordering and query counts are untouched.
- **Restore ordering rule (in-memory first, then one reload):** a non-empty
  confirmed Restore drains temp completely (empty BEFORE any DB read), appends only
  ids not already visible (dedup — idempotent restores), sorts the visible list
  ONCE at the action boundary by stop timestamp descending / id descending
  (matching the stopped SQL order — never creation, removal or temp order), then
  runs exactly ONE reconciliation `reload_from_db()`. Empty-temp Restore is an
  immediate `Ok(())` no-op. A failed reconciliation cannot undo or repopulate the
  in-memory restore; the error is ignored (no-new-error-surface) and never triggers
  a second reload.
- **Restore button + confirm modal policy:** the `Restore` row appears ONLY while
  the temp count is nonzero, above the History `ScrollArea` (§3). Clicking it
  opens the real egui 0.31.1 modal
  `egui::Modal::new(egui::Id::new("history_restore_confirm")).show(ctx, ...)` —
  default centered foreground area, popup frame and input-blocking backdrop;
  never `egui::Window`, `.open(...)`, a custom `Area`/backdrop color,
  `show_viewport_*` or a second `ViewportBuilder`. Content: Body label with EXACT
  text `Restore <X> removed timers?` (live count re-read every frame, never
  captured in state or actions; plural wording even at X = 1), then
  `style::HISTORY_ACTION_SPACING`, then a `horizontal_wrapped` row `Yes` then `No`
  — no title, timer list, checkbox, close icon, error row or loading state.
- **Dismissal precedence:** Yes first (mark gate → `confirm()` → queue
  `RestoreRemovedHistoryTimers` only when `confirm` returns true); otherwise `No`
  (`dismiss()`, queues nothing); otherwise `ModalResponse::should_close()` (backdrop
  click, or Escape while topmost) as the final dismissal. `No` and `should_close()`
  never queue Restore and never alter temp. Escape/outside are NOT consumed
  separately — `should_close()` owns both. On each closed-to-open transition `No`
  gets exactly ONE `request_focus()` via the state's `take_no_focus_request()`
  one-shot (no per-frame focus request); Yes/No stay keyboard-focusable standard
  buttons (Tab/Enter/Space; Escape cancels) and the full-word labels are the
  accessible names.
- **Dialog wiring:** the egui-free `HistoryRestoreDialogState`
  (`history_restore_dialog_state.rs` — open/closed, zero-count rejection that
  defensively dismisses stale open state, one-shot No-focus, confirm/dismiss; it
  stores no timer, count snapshot, repository or egui type) is owned by
  `TempusDeckApp` as UI-session state (NOT in `AppState`, NOT in egui memory),
  rendered between the info windows and the single `ActionDrain`, and passed to
  the same drain through its param object. The renderer
  (`history_restore_dialog.rs`, `HistoryRestoreDialogView` param object) is thin.
- **Remove-closes-info policy:** a Remove that moved a row synchronizes the info
  windows, so the hidden timer's window CLOSES and unsaved drafts are discarded —
  no confirmation, no implicit save; other windows keep their sessions/drafts. A
  stale `OpenInfo` for a removed id is a silent no-op
  (`stored_timer_by_id` searches active ∪ visible stopped only, never temp).
  Restore never reopens a closed window; Info opens a fresh session from the
  reloaded values. Opening the modal does not close unrelated info windows.
- **Debounced gates (see §5):** per-card `Remove` → timer-keyed
  `DebounceAction::RemoveHistoryTimer`; section `Restore` →
  `allow_history_restore_prompt`; modal `Yes` → `allow_history_restore`
  (independent 300 ms global gates; cancel paths not debounced).
- **Restart-empties-temp:** after any restart all previously removed persisted
  stopped rows reappear in normal History order and the `Restore` row is absent
  until a new Remove (spec R14; container evidence
  `app_state_history_tests::restart_starts_with_empty_temp_and_reloads_removed_rows`).
- **Real examples:** `src/app/app_state/history_removals.rs` (temp vector,
  `partition_stopped_rows`, `removed_history_timer_count` /
  `remove_history_timer` / `restore_removed_history_timers`),
  `src/app/history_restore_dialog_state.rs` + `src/app/history_restore_dialog.rs`,
  `src/app/tabs.rs::show_restore_controls`,
  `src/app/timer_card.rs::render_remove_button`,
  `src/app/action_drain.rs::drain_remove_history_timer` /
  `drain_open_history_restore_dialog` / `drain_restore_removed_history_timers`,
  tests `src/app/app_state_history_tests.rs`,
  `src/app/action_drain_history_tests.rs`,
  `src/app/history_restore_dialog_state_tests.rs`.

## 14. Crash recovery (`egui::Modal`)

Wave 4 Task 2 (spec `.kilo/plans/20261215-wave4-task2-crash-checkpoint-frontend-spec.md`,
R1–R22). A crash leaves the timestamp-only checkpoint row; the next boot shows a
real one-shot modal offering Restore-keep or the Pause-all fallback. Nothing here
replays timer state or adds a second checkpoint clear site.

- **One-shot boot state:** `TempusDeckApp::with_state` reads the `AppState` cached
  boot decision (`stale` iff `now - saved_at >= 300` seconds) BEFORE moving the
  state, and constructs the egui-free `CrashRecoveryDialogState::new(stale)`.
  The state is UI-session state owned by the shell (NOT in `AppState`, NOT in egui
  memory) and has deliberately NO `open`/`reopen`/`evaluate` method: every
  choice consumes the single boot prompt, which can never reappear in that
  process (later saves, waiting, tab switches and History Restore never reopen
  it). Only a new process with a newly evaluated stale boot row can show it.
- **Modal composition (R9):** exactly
  `egui::Modal::new(egui::Id::new("crash_recovery_restore")).show(ctx, ...)` with
  the default centered foreground area, popup frame and input-blocking backdrop
  — never `egui::Window`, `.open(...)`, a custom `Area`/backdrop color,
  `show_viewport_*`, a second native viewport, a titlebar, a close icon or a
  fixed width/height. Fixed content order: Body `TempusDeck did not close
  cleanly.`, Body `Restore running timers from their saved timestamps?`,
  `ui.add_space(style::CRASH_RECOVERY_DIALOG_SPACING)` (8.0), then ONE
  `horizontal_wrapped` row with full-word `Restore` then full-word `Pause all`.
  No timestamp, elapsed diff, count, timer list, error/loading row or extra
  style token; default fonts, colors and theme.
- **Focus and dismissal precedence (R12):** Resolve intent Restore first,
  otherwise Pause all, otherwise `ModalResponse::should_close()` (Escape while
  topmost or backdrop click) → `dismiss()`. `should_close()` owns Escape and
  backdrop — never consume them separately. The one boot opening requests
  focus exactly once on **Pause all** through `take_pause_all_focus_request()`
  (never per frame); both choices stay keyboard-focusable standard buttons
  whose full-word labels are their accessible names. Escape/backdrop queue no
  action and leave RUNNING timers running (same timer-state effect as Restore).
- **Restore-keep (R10):** `allow_crash_restore()` → `add_enabled()` → on an
  accepted click `mark_crash_restore_used()` → `confirm_restore()`. It queues no
  `TabAction`, mutates no timer, runs no defensive reload, writes/clears no
  checkpoint and contributes no `repaint_required` classification — the
  already-reloaded timers stay exactly as persisted.
- **Pause-all fallback (R11):** `allow_crash_pause_all()` → `add_enabled()` →
  on an accepted click `mark_crash_pause_all_used()` → `confirm_pause_all()`, and
  only on a true confirmation copy the click-time `running_timers()` ids in slice
  order (ascending persisted creation id, not newest-first card order) and queue
  one existing `TabAction::Apply { timer_id, action: TimerAction::Pause }` per id. NO new
  `TabAction` variant, bulk method, shared timestamp or per-timer debounce
  marking; the existing `ActionDrain` supplies per-Apply persistence, reload,
  info-window sync and the §6 accepted-change repaint classification. A
  zero-RUNNING stale start queues an empty batch and still consumes the dialog.
- **Debounced gates (§5):** two INDEPENDENT global optional-instant gates,
  `allow_crash_restore` / `mark_crash_restore_used` and
  `allow_crash_pause_all` / `mark_crash_pause_all_used`, both on the same
  300 ms `DEBOUNCE_WINDOW`. The crash Pause-all gate is independent of the
  Running tab's `allow_pause_all` and of every pre-existing gate. Dismissal is
  not debounced; the closed dialog state is the second line of defense against
  a duplicate confirmation.
- **Shell order and cadence:** the crash modal renders between the History
  restore modal and the single action drain; post-drain checkpoint scheduling
  (`save_checkpoint_after_drain`) is SKIPPED while the prompt is open so the
  stale row stays untouched, and resumes after dismissal in the same
  post-drain position. Scheduling uses the one display `now`, adds no repaint
  request (the two §6 sites remain exactly two), no clock read, thread, sleep
  or timer. Clean exit (`on_exit`) clears the checkpoint ONCE before the
  existing geometry write; no renderer, dialog choice or `Drop` clears it.
- **Test placement:** egui-free `checkpoint_store_tests.rs` (nine store
  scenarios via real in-memory SQLite and injected `UnixSeconds`),
  `crash_recovery_dialog_state_tests.rs` (five one-shot/focus/idempotence
  scenarios) and `debounce_crash_recovery_tests.rs` (three 300 ms boundary and
  cross-independence scenarios); `crash_recovery_dialog.rs` is an untested
  renderer by design (§8).

## 15. Exit behavior & close interception (`egui::Modal` + viewport commands)

Wave 4 Task 3 (spec `.kilo/plans/20261215-wave4-task3-exit-behavior-frontend-spec.md`,
R1–R22). A boot-cached setting governs how a native close request is handled
while timers are RUNNING. The Wave 5 Task 1 Settings tab (§16) made the setting
user-selectable; the close confirmation modal remains the only close-flow UI.

- **Store contract (amended by Wave 5 Task 1):** `ExitBehaviorStore` is REMOVED. The
  canonical `ExitBehavior` enum + strict lowercase codec (`close`/`notify`/`pause_all`/
  `stop_all`, default `Notify`) moved to `src/settings/exit_behavior.rs` (re-exported
  through `app/exit_behavior.rs`, which now keeps only the pure close-directive matrix);
  `src/app/exit_behavior_tests.rs` is trimmed to the 4×2 matrix test. Persistence moved
  into the unified `settings::AppSettingsStore`: boot resolution is per-field portable file
  > SQLite > default with NO eager `notify` upsert — the old missing/malformed boot
  materialization is deliberately gone, boot performs ZERO writes, and a valid portable
  exit value can never be overwritten by a default; reads stay cached (no close-time DB
  read). The shell's copied `ExitBehavior` refreshes ONLY after a successful drained
  `UpdateSettings` save. The close matrix, native-close interception, modal and repaint
  arrangement are UNCHANGED.
- **Decision matrix:**

  | Stored behavior | ≥1 RUNNING timer | Zero RUNNING timers |
  |---|---|---|
  | `close` | Close directly | Close directly |
  | `notify` | Cancel request, show confirmation | Close directly |
  | `pause_all` | Cancel, queue `Apply(Pause)`, close after drain | Close directly, no batch |
  | `stop_all` | Cancel, queue `Apply(Stop)`, close after drain | Close directly, no batch |

  The pure `(behavior, has_running_timers)` matrix is the only decision table;
  Paused/Stopped/empty sessions always close directly for every option and receive no
  action.
- **Modal composition:** exactly
  `egui::Modal::new(egui::Id::new("exit_confirm_close")).show(ctx, ...)` with the
  default centered foreground area, popup frame and input-blocking backdrop — never
  `egui::Window`, `.open(...)`, a custom `Area`/backdrop color, `show_viewport_*`, a
  second viewport, a titlebar/close icon or a fixed width/height. Fixed content order:
  Body `Timers are still running.`, Body `Close TempusDeck?`,
  `ui.add_space(style::EXIT_CONFIRM_DIALOG_SPACING)` (8.0), then ONE `horizontal_wrapped`
  row with full-word `Close` then full-word `Cancel` — no count, timer list, timestamp,
  checkbox, error/loading row, extra button or extra style token. §6's two repaint sites
  and §14's crash semantics are unchanged.
- **Focus and dismissal precedence:** resolve intent Close first, otherwise Cancel,
  otherwise `ModalResponse::should_close()` (Escape while topmost or backdrop click) →
  `dismiss()`. `should_close()` owns Escape/backdrop — never consume them separately
  and never debounce them. On every closed-to-open transition `Cancel` gets exactly ONE
  `request_focus()` through the state's `take_cancel_focus_request()` one-shot; a
  repeated close request while open is idempotent (no stacked modal, no focus rearm).
  After a dismissal a later close request may reopen it (reusable per opening, not once
  per process). Both choices stay keyboard-focusable standard buttons (Tab/Enter/Space)
  with their full-word labels as accessible names.
- **Native-close protocol:** read
  `ctx.input(|input| input.viewport().close_requested())` only in the private
  `tempus_deck_app/exit.rs` child. If `allowed_to_close` is true the request proceeds;
  otherwise the matrix applies. `ViewportCommand::CancelClose` is sent exactly once per
  intercepted request; a `CloseDirectly` decision sends neither command. Confirmation
  or an automatic batch sets `close_after_drain`, and the final
  `close_after_drain_if_authorized` first sets `allowed_to_close = true`, clears the
  flag, then sends one `ViewportCommand::Close` so the same interception cannot cancel
  it. `on_exit` is never called manually and remains the sole checkpoint-clear site
  (clear before the geometry write); a cancelled Notify request reaches neither write.
- **Gates:** the modal's Close/Cancel use two INDEPENDENT 300 ms gates (§5); the
  automatic pause/stop-on-close path marks neither.
- **Shell order:** close interception runs immediately after the geometry capture and
  before the display `now_unix()`; the exit modal renders after the crash modal and
  before the drain (last/topmost); the deferred `close_after_drain_if_authorized` runs
  after the RUNNING-only 250 ms cadence. One frame's automatic batch is fully drained
  before the deferred Close; no new repaint site, clock read, thread or per-frame DB
  access is added.
- **Test placement:** egui-free store/directive, dialog-state, debounce and drain
  scenarios live in the four `#[path]` modules listed in §8; native close delivery and
  dialog visuals/focus stay OPERATOR evidence (OP-T3-1..10 in the 4.5a report) — a
  passing container gate is never Windows GUI/process proof.

## 16. Settings tab (dual persistence)

Wave 5 Task 1 (spec `.kilo/plans/20261217-wave5-task1-settings-tab-frontend-spec.md`,
R1–R24; mechanism decisions D1–D4 pinned in
`.kilo/plans/20261217-wave5-task1-settings-tab-implementation.md`). The Settings tab
replaces the placeholder: four control sections plus the read-only About line, persisted
in a PORTABLE FILE next to the executable IN ADDITION to the SQLite `settings` table,
behind one unified cached store. Structure/gates/labels are summarized in §3/§5/§6/§11;
this section pins the mechanism.

- **Control inventory + invariant matrix (spec R2):** the HH/SS toggles can NEVER hide
  both segments (MM is always shown). Enforced TWICE: in the UI through the named enabled
  helpers — with both visible both toggles are enabled; hiding one DISABLES the other
  toggle (visibly checked, default `add_enabled` visuals, never hidden); the sole-enabled
  toggle can always restore the hidden segment — and in the domain through
  `SegmentVisibility::new` re-validating every accepted click (`TimeError::BothSegmentsHidden`
  is unrepresentable) plus the strict storage codec, so a both-hidden/MM-only persisted
  value cannot decode. Layout radios persist the value AND apply it since Wave 5 Task 2 (an accepted save
  switches the shell orientation and re-fits the window exactly once, §10; a failed save
  rearranges nothing). The exit radios are the four Wave 4 options (default Notify); selecting one
  takes effect through the existing close flow once the save drains. The hourly-rate
  editors are shown only while the mode is enabled; their stored values/drafts survive
  mode hide/show. Since Wave 5 Task 3 a successful defaults save additionally reconciles
  the shell `CreationRateDraft` AMOUNT-only (the checked flag survives) and the mode
  controls still never add or remove rates on existing timers — the per-timer rate
  behavior lives in the creation row (§3) and the card rate/total row (§4), with the
  mode-off/unchecked ⇒ no-rate rule per §7.
- **Accepted-change order (spec R16):** gate check → render via `add_enabled` → re-validate
  → `mark_*_used` → clear the session error → queue the copied `TabAction::UpdateSettings`.
  Clicks on already-selected radios and ordinary editing/dragging/Enter/focus-loss queue
  NOTHING. Drafts live in the shell-owned egui-free `SettingsSession`, never in `AppState`
  or egui memory; only a successful defaults save reconciles them to canonical values.
- **Portable file (D1):** `tempusdeck-settings.txt`, UTF-8 plain text. FIRST line must be
  exactly `version=1`; any other/missing first line rejects the WHOLE file (zero fields
  contribute). Then six logical keys in the canonical order
  `time.segment_visibility` / `layout.orientation` / `exit.behavior` / `hourly_rate.mode` /
  `hourly_rate.default_symbol` / `hourly_rate.default_rate`. Each line splits at the FIRST
  `=` (the value stays verbatim — no escaping exists; symbol values like `=` or `a=b`
  survive); malformed/blank lines are skipped, unknown keys ignored (forward compatibility),
  duplicate keys resolve to the LAST occurrence. Scalar codecs are strict: no case folding,
  no trimming, exactly `hh:mm:ss`/`mm:ss`/`hh:mm`, `vertical`/`horizontal`,
  `close`/`notify`/`pause_all`/`stop_all`, `true`/`false`; the rate parses as `f64` through
  `HourlyRate` (canonical default text is `"0"`, not `"0.0"`); the symbol validates through
  `HourlyRateDefaults` (trimmed, non-empty, no Unicode control chars). Reading accepts LF
  and CRLF; writing emits LF only.
- **Path resolution (D2):** exe directory first (`current_exe().parent()`), then
  `%APPDATA%\TempusDeck` (mirroring `data_dir.rs`; the fallback directory is created
  before the first write), then `./` when neither is available (non-Windows dev runs).
  Resolution happens ONCE at boot only — a write failure at the chosen location is a
  `PortableWrite` error, NEVER a silent re-fallback to another directory. A missing file
  at boot contributes nothing; an unreadable existing file logs
  `Failed to read portable settings: {error}` to stderr and contributes nothing (boot
  never blocks on the file).
- **Read precedence (D3):** per field, a value that strictly decodes from the file WINS
  over the DB row; the DB supplies fields the file lacks or whose file value is invalid
  (`settings_codec::validated_file_fields` filters per key); `AppSettings::default()`
  (all visible / Vertical / Notify / mode off / `¤` / 0.0) fills the rest. ZERO boot
  writes: no default materialization, no canonical repair (the Wave 4 exit `notify`
  upsert is deliberately gone; see §15). A boot DB READ failure is fatal
  (`SettingsError::DatabaseRead` → `BootError::Settings`, non-zero exit, no window).
- **Dual write + failure story (D4):** every accepted save writes the COMPLETE file
  snapshot FIRST (atomic temp `tempusdeck-settings.txt.tmp` + rename; the old file stays
  intact on rename failure, the temp is best-effort removed), then the six DB rows. The
  in-memory cache commits ONLY after both backends succeed; on any failure the cache,
  drafts and the shell's cached exit copy stay untouched and the typed error shows inline:
  `portable settings write failure: {error}` / `database settings write failure: {error}` /
  `database settings read failure: {error}` (rendered as `Settings save error: {…}`).
  No transaction, no batch, no retry, no rollback, NO claimed cross-backend atomicity.
  Recovery is convergence: a partial DB write is harmless because the higher-precedence
  file wins the next boot, and the next successful save rewrites both.
- **Frame discipline:** settings reads are boot-only through the cached snapshot (the tab,
  the cards' `SegmentVisibility` and the close flow never touch SQLite or the file
  per-frame); writes are drain-only. `window.geometry` stays outside `AppSettings`
  (§10 owns it).
- **Real examples:** `src/settings/` (store, codecs, portable backend, values),
  `src/app/settings_tab.rs` + `settings_choice_controls.rs` + `settings_hourly_rate.rs`
  (renderers), `src/app/settings_session.rs` (drafts), `src/app/action_drain/settings.rs`
  (drain arm), `src/app/debounce/settings.rs` (gates), boot wiring in
  `src/main.rs::boot_app_state`; tests per §8. GUI/runtime behavior stays OPERATOR
  evidence (OP-T1-1..10 PENDING — container success is never Windows GUI/filesystem proof).
