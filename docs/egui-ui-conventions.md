# egui UI Conventions

Conventions for future egui waves (3–6), derived from the Wave 2 app shell.

## 1. Purpose

These rules keep new UI work consistent with the structure Wave 2 established: thin
renderers, egui-free state and logic, running-only repaints, and the container gate.
For the full rationale see `.agent/project-info/architecture.md` and the 4.1a spec
`.kilo/plans/20261209-wave2-app-shell-tabs-frontend-spec.md`.

## 2. Contents

- [1. Purpose](#1-purpose)
- [2. Contents](#2-contents)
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

## 4. TimerCard composition

- One card component (`TimerCard`) serves all states: `Running`, `Paused`, `Stopped`.
- Top-to-bottom order: name → live elapsed → timestamp → buttons.
- Separate cards with `egui::Frame::group(ui.style())` plus 8 px spacing (`CARD_SPACING`).
- Buttons are STATE-VALID only via an exact `TimerState` match — Running: Pause + Stop;
  Paused: Resume + Stop; Stopped: none. There is no Start button: creation IS start.
- The card is a param object (`TimerCard`) per the max-args rule; do not grow its
  constructor argument list.
- The name is display-only (`display_name()`) until the Wave 3 info window adds editing.

## 5. Debounce (`DebounceClock`)

- Window: 300 ms (`BUTTON_DEBOUNCE_MS`). Gates are keyed per `(timer id, action)` plus
  an independent creation gate (`allow_creation` / `mark_creation_used`).
- Mandatory pattern for every clickable action: check `allow` / `allow_creation` →
  render with `ui.add_enabled` → on click call `mark_used` / `mark_creation_used` →
  queue the action (`TabAction`). Never apply the action inline in the renderer.
- `DebounceClock` is egui-free and uses an injected `Instant` clock for unit tests.

## 6. Repaint cadence rule

- Repaint only while running timers exist (`AppState::has_running_timers()`, an in-memory
  read — never a DB query).
- Exactly one `request_repaint_after` call site, at `TICK_INTERVAL_MS` (250 ms), placed
  AFTER the action drain so newly created/resumed timers tick and a stopped last timer
  does not schedule a pointless frame.
- Never add periodic repaints for paused/stopped/empty frames; those stay input-driven.
- The paused-only stale-frame risk is tracked as Q1 in the consolidated report — do not
  add a blanket repaint to "fix" it.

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

## 8. Test placement

- egui-free logic (app state, debounce) carries its own tests: inline `#[cfg(test)]` or
  `#[path]` split files, with in-memory SQLite like `persistence/tests/`.
- Rendering files (`tabs.rs`, `timer_card.rs`, `tempus_deck_app.rs`) stay thin and untested.
- Every `src/` change passes the container gate (`scripts/dev-checks.sh`) before commit.

## 9. Known gaps / observations

- `scripts/dev-checks.sh:45` runs clippy WITHOUT `--all-targets`, so `#[cfg(test)]` code
  is not linted. This is a known gap for a future wave — do not fix it ad hoc in a UI task.
- The paused-only stale-frame risk (Q1) is escalated in the consolidated report's issues
  register (`.kilo/plans/20261209-wave2-consolidated-frontend-verification.md`); any fix
  needs a planner-approved amendment plus a full gate rerun.
