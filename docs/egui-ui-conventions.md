# egui UI Conventions

Conventions for future egui waves (3–6), derived from the Wave 2 app shell.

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

## 3. Tab structure

- Tabs live in `src/app/tabs.rs`: a `Tab` enum (`Running`, `History`, `Settings`) with
  labels single-sourced from `Tab::label()` — never duplicate label strings.
- Render the selector row OUTSIDE any scroll region so it stays reachable on long lists.
- Tab content shape: a heading, an optional action (currently "New timer" on Running),
  then a vertical `egui::ScrollArea` list. Keep headings and actions outside the scroll
  region; put only the dynamic rows inside.
- Wave 5 layout switching must re-render the same content in a different arrangement,
  not fork it into separate tab implementations.
- **Real examples:** `src/app/tabs.rs` — `Tab::label` (single-sourced labels),
  `TabView::show` + `show_selector_row` (selector outside the scroll region),
  `render_running_tab` / `render_history_tab` (heading → optional action → `ScrollArea`).

## 4. TimerCard composition

- One card component (`TimerCard`) serves all states: `Running`, `Paused`, `Stopped`.
- Top-to-bottom order: name → live elapsed → timestamp → buttons.
- Separate cards with `egui::Frame::group(ui.style())` plus 8 px spacing (`CARD_SPACING`).
- Buttons are STATE-VALID only via an exact `TimerState` match — Running: Pause + Stop;
  Paused: Resume + Stop; Stopped: none. There is no Start button: creation IS start.
- The card is a param object (`TimerCard`) per the max-args rule; do not grow its
  constructor argument list.
- The name is display-only (`display_name()`) until the Wave 3 info window adds editing.
- **Real examples:** `src/app/timer_card.rs` — `TimerCard::show` (frame + top-to-bottom
  order), `render_buttons` (exact `TimerState` match), `button_label`;
  `src/app/tabs.rs::render_cards` builds one card per stored timer.

## 5. Debounce (`DebounceClock`)

- Window: 300 ms (`BUTTON_DEBOUNCE_MS`). Gates are keyed per `(timer id, action)` plus
  an independent creation gate (`allow_creation` / `mark_creation_used`).
- Mandatory pattern for every clickable action: check `allow` / `allow_creation` →
  render with `ui.add_enabled` → on click call `mark_used` / `mark_creation_used` →
  queue the action (`TabAction`). Never apply the action inline in the renderer.
- `DebounceClock` is egui-free and uses an injected `Instant` clock for unit tests.
- **Real examples:** `src/app/debounce.rs` (gate + its inline `#[cfg(test)]` tests);
  the full mandatory pattern at the call sites `src/app/timer_card.rs::render_action_button`
  (per-timer gate) and `src/app/tabs.rs::show_new_timer_button` (creation gate).

## 6. Repaint cadence rule

- Repaint only while running timers exist (`AppState::has_running_timers()`, an in-memory
  read — never a DB query).
- Exactly one `request_repaint_after` call site, at `TICK_INTERVAL_MS` (250 ms), placed
  AFTER the action drain so newly created/resumed timers tick and a stopped last timer
  does not schedule a pointless frame.
- Never add periodic repaints for paused/stopped/empty frames; those stay input-driven.
- The paused-only stale-frame risk is tracked as Q1 in the consolidated report — do not
  add a blanket repaint to "fix" it.
- **Real examples:** `src/app/tempus_deck_app.rs::update` (the single post-drain
  `ctx.request_repaint_after` call site); `src/app/app_state.rs::has_running_timers`
  (predicate, tested in `src/app/app_state_ticking_tests.rs`).

## 7. Immediate-mode data flow

- State lives in `AppState` (egui-free); UI files are thin renderers and delegators.
- User actions are queued as `TabAction` and drained by the shell after rendering.
- NO direct DB writes from UI code: all writes go through `AppState` → `TimerRepository`.
- NO per-frame DB reads: DB access only at boot and on `reload_from_db()` after state
  changes or error recovery; frames read in-memory lists only.
- One `now_unix()` display read per frame, plus one per drained action; `clock.rs` is
  the sole `SystemTime::now()` call site.
- Error policy: operation errors are a no-op plus a defensive `reload_from_db()` in the
  UI layer; no logging dependency in Wave 2.
- Extending actions (Wave 3+): add the `TabAction` variant in `src/app/tabs.rs`, queue it
  from the renderer, handle it in `src/app/tempus_deck_app.rs::drain_actions` — the
  exhaustive `match` forces every new action to be wired.
- **Real examples:** `src/app/app_state.rs` (egui-free state; writes only via
  `TimerRepository`), `src/app/tempus_deck_app.rs::drain_actions` (post-render drain +
  defensive reload), `src/app/clock.rs::now_unix` (the only `SystemTime::now()` site —
  `src/app/debounce.rs`'s injected `Instant` clock is the sanctioned monotonic exception
  for click gates).

## 8. Test placement

- egui-free logic (app state, debounce) carries its own tests: inline `#[cfg(test)]` or
  `#[path]` split files, with in-memory SQLite like `persistence/tests/`.
- Rendering files (`tabs.rs`, `timer_card.rs`, `tempus_deck_app.rs`) stay thin and untested.
- Every `src/` change passes the container gate (`scripts/dev-checks.sh`) before commit.
- **Real examples:** `#[path]` test splits `src/app/app_state_tests.rs` /
  `src/app/app_state_ticking_tests.rs` (declared at the bottom of `src/app/app_state.rs`;
  in-memory SQLite via `Connection::open_in_memory`); inline `#[cfg(test)] mod tests` in
  `src/app/debounce.rs`, `src/app/clock.rs`, `src/app/data_dir.rs`. `src/app/tabs.rs`,
  `src/app/timer_card.rs` and `src/app/tempus_deck_app.rs` carry no tests by design.

## 9. Known gaps / observations

- `scripts/dev-checks.sh:45` runs clippy WITHOUT `--all-targets`, so `#[cfg(test)]` code
  is not linted. This is a known gap for a future wave — do not fix it ad hoc in a UI task.
- The paused-only stale-frame risk (Q1) is escalated in the consolidated report's issues
  register (`.kilo/plans/20261209-wave2-consolidated-frontend-verification.md`); any fix
  needs a planner-approved amendment plus a full gate rerun.
