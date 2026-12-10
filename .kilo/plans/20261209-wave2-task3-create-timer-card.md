# Task 3 Implementation Plan — Create-timer & Single-timer Card (Wave 2)

> 4.1b plan for Task 3 of `.agent/todos/20261209/20261209-todo-4-wave2-app-shell-tabs.md`
> ("Create-timer and single-timer card"). Front-end related: implemented against the
> 4.1a spec `.kilo/plans/20261209-wave2-app-shell-tabs-frontend-spec.md` (§3 card,
> §4 interaction, §6 styling; checklist V6, V7, V9–V14, V17, V19 rechecked in 4.5a).
> Global plan: `.kilo/plans/20261209-wave2-app-shell-tabs.md` — Task 3 = D5
> (`timer_card.rs`), D6 (creation flow), D7 (buttons + debounce), D11 (egui-free tests).
> Implementer: JUNIOR developer under 50% restriction. All structural/scope decisions
> are fixed below; do not re-decide anything. If a step is ambiguous or blocked, STOP
> and return a question to the caller.

## 0. Environment & Execution Constraints (fixed)

- Host (Windows) has **no Rust/Cargo**. All cargo/rustfmt/clippy commands run inside
  the Docker container on the Alpine VM via the `alpine-vm` MCP:
  1. ALWAYS call `alpine-vm_vm_status` first; if the VM is down, stop and report.
  2. Gate command (exit code is authoritative; stderr may be missing; logs land in
     `logs/checks/` which is gitignored):
     ```
     docker compose -f /multi-time-counter/docker-compose.yml run --rm rust sh scripts/dev-checks.sh
     ```
  3. Gate = `ALL CHECKS PASSED` in output **and exit code 0**. Required after every
     step that touches `src/`, before its commit.
  4. To run more than one shell step on the VM, compose them as a single
     `sh -c "<command>"` invocation (no chained commands outside `sh -c`).
- All `src/` files must stay ≤ 200 lines (max-lines rule), methods ≤ 50 lines,
  nesting ≤ 2 levels, methods ≤ 2 params (param-object exception for DTOs, precedent
  already in the codebase: `TimerStartRequest`, `AppStateSources`, `TabView`).
- No commented-out code, no comments-heavy style (self-documenting code rule).
- No pushes (push is restricted to workflow step 5), no TODO-file edits (4.6),
  no version changes (D10: stays 0.1.0), no new dependencies.

## 1. Preconditions (verify before writing anything)

1. **Branch check (STOP if not met):**
   `git rev-parse --abbrev-ref HEAD` must print `feat/wave2-egui-app-shell-tabs`.
   If it does not, STOP and return the question to the caller.
2. `git status --porcelain` must be empty (Task 2 was committed). Untracked
   `logs/` output is acceptable only if `.gitignore` already covers it — read
   `.gitignore` and confirm `logs/` (or `logs/checks/`) is ignored; never stage it.
3. Baseline files this task modifies/creates (current state after Task 2):
   - `src/app/mod.rs` — 5 module decls (`app_state`, `clock`, `data_dir`, `tabs`,
     `tempus_deck_app`), re-exports `AppState`, `AppStateSources`, `BootError`, `now_unix`, `TempusDeckApp`.
   - `src/app/app_state.rs` — 184 lines; holds `AppState` + **inline `BootError`
     (lines 69–106)** + **3 inline tests (lines 108–184)**.
   - `src/app/tabs.rs` — `Tab` enum, `TabView` (`app_state`, `selected`), and the two
     helpers `provisional_running_row` / `provisional_stopped_row` (to be DELETED).
   - `src/app/tempus_deck_app.rs` — owns `app_state: AppState`, `selected_tab: Tab`.
   - No `src/app/timer_card.rs`, no `src/app/debounce.rs` yet.
4. Wave 1 API surface used (already implemented — do NOT change these signatures
   except the one additive derive in step 2.1):
   - `Timer::start(TimerStartRequest, UnixSeconds) -> Result<Timer, DomainError>`
   - `TimerStartRequest { name: Option<String>, comment: Option<String>, timezone: String, hourly_rate: Option<f64>, initial_offset: InitialOffset }`
   - `InitialOffset::zero()`; `Timer::display_name() -> String` (ISO default for `name: None`);
     `Timer::state()`, `Timer::started_at()`, `Timer::stopped_at()`, `Timer::name()`,
     `Timer::timezone()`, `Timer::hourly_rate()`, `Timer::created_at()`
   - `elapsed_seconds(&Timer, UnixSeconds) -> Result<i64, DomainError>` (`crate::domain::elapsed_seconds`)
   - `TimerState::{Running, Paused, Stopped}`, `TimerAction::{Pause, Resume, Stop}`,
     `TimerState::after_action`
   - `crate::time::{format_hhmmss, format_iso_utc, SegmentVisibility::all_visible}`
   - `TimerRepository::{save(&mut self, &Timer) -> Result<i64, StorageError>,
     list_by_state(TimerState) -> Result<Vec<StoredTimer>, StorageError>,
     apply_transition(TimerTransition) -> Result<(), TimerUpdateError>}`
   - `TimerTransition { timer_id: i64, action: TimerAction, at: UnixSeconds }`
   - `StoredTimer::{id() -> i64, timer() -> &Timer}`
   - `TimerUpdateError::{Storage(StorageError), Domain(DomainError)}` with
     `From<StorageError>` and `From<DomainError>` impls (so `?` auto-converts).
   - `app/clock.rs::now_unix() -> UnixSeconds` (sole system-clock call site).

## 2. Fixed Decisions for Task 3 (T3-D1 … T3-D12 — no implementer judgment)

- **T3-D1 — Card component**: `src/app/timer_card.rs` defines param-object
  `TimerCard<'a> { stored_timer: &StoredTimer, now: UnixSeconds, debounce: &mut DebounceClock, actions: &mut Vec<TabAction> }`
  with `pub fn show(&mut self, ui: &mut egui::Ui)`. The SAME component renders
  Running, Paused and Stopped cards (state decides content; spec §2 + §3).
- **T3-D2 — Card separation**: each card is wrapped in `egui::Frame::group(ui.style()).show(...)`
  and `ui.add_space(CARD_SPACING)` (`CARD_SPACING: f32 = 8.0`, private constant in
  `timer_card.rs`) follows each card. No separator variant, no other Frame styling.
- **T3-D3 — Deferred actions (borrow-safe wiring)**: cards/tabs NEVER call
  `AppState` mutators during rendering. They push `TabAction` values into a
  `Vec<TabAction>` created per frame in `TempusDeckApp::update` and drained AFTER
  the `CentralPanel` render closes. `TabAction` lives in `tabs.rs`:
  `pub enum TabAction { CreateTimer, Apply { timer_id: i64, action: TimerAction } }`.
- **T3-D4 — AppState operations**: `AppState::create_timer(&mut self, now: UnixSeconds)
  -> Result<(), TimerUpdateError>` (single `now` param: Wave 2 has no name input —
  name is always `None` — and the timezone comes from the boot-captured
  `machine_timezone` field, reused per creation, never re-read from the OS) and
  `AppState::apply(&mut self, transition: TimerTransition) -> Result<(), TimerUpdateError>`
  (param-object: the max-args rule forces this instead of the spec's textual
  `apply(action, id, now)`; `TimerTransition` is exactly that DTO). Both reload the
  lists via `reload_from_db()` on success.
- **T3-D5 — Error handling (PICK ONE — chosen: ignore-with-reload)**: UI-level
  helpers in `tempus_deck_app.rs` ignore the `Err` (no UI display, no logging —
  Wave 2 has no logging dependency, spec §3.1) and defensively call
  `reload_from_db()`; `create_timer`/`apply` themselves return early on `Err`
  WITHOUT reloading. Rationale: spec §4 fixes domain errors as "no-op + list
  reload"; storage errors on the local SQLite file are boot-fatal in practice.
  Error-surface UI is deferred (not in Wave 2 scope).
- **T3-D6 — Debounce**: `src/app/debounce.rs`, `BUTTON_DEBOUNCE_MS: u64 = 300`
  (public constant, D7). Gate keyed by `(timer_id: i64, action: TimerAction)` →
  requires `Hash` on `TimerAction` (step 2.1). Plus a dedicated creation gate
  (`allow_creation()` / `mark_creation_used()`) so the "New timer" button cannot
  double-fire (brief: prevent accidental double-clicks; D7 keys don't apply since
  creation has no id yet). Clock seam: private `now_fn: Box<dyn Fn() -> Instant>`
  with `new()` = `Instant::now` and a `#[cfg(test)]` constructor `with_now_fn`
  for unit tests (V13: no egui dependency).
- **T3-D7 — Button visibility**: exactly per state (spec §3.2): Running → Pause,
  Stop; Paused → Resume, Stop; Stopped → none. Labels are the full words
  "Pause", "Resume", "Stop" (spec §9; no icons). Disabled rendering via
  `ui.add_enabled(false, egui::Button::new(...))` (egui disabled buttons never
  report `clicked()`), gated by `DebounceClock::allow` per frame; on an accepted
  click: `mark_used` FIRST, then push `TabAction::Apply`.
- **T3-D8 — Timestamps display**: start ISO `format_iso_utc(timer.started_at())`
  rendered with prefix `"Started: "` and ALWAYS visible while Running/Paused
  (V11). Stopped cards show `"Stopped: <iso>"` from `timer.stopped_at()` instead
  (spec §2/§3.1.3 choice: stop ISO only; start ISO NOT shown on stopped cards),
  falling back to `"-"` if `stopped_at()` were `None` (defensive, mirrors the
  deleted provisional row). Elapsed readout:
  `format_hhmmss(elapsed_seconds(timer, now), SegmentVisibility::all_visible())`;
  on `Err` the card renders the private constant
  `ELAPSED_ERROR_TEXT: &str = "--:--:--"` instead of panicking (spec §3.1.2).
- **T3-D9 — Name display**: plain `ui.label(timer.display_name())` (ISO default
  comes from Wave 1; V10). No edit fields (Wave 3).
- **T3-D10 — "New timer" placement**: in the Running tab only, directly under the
  "Running" heading and ABOVE the vertical `egui::ScrollArea` (stays reachable
  while the card list scrolls; spec §4 "Running tab and only there" — exact spot
  chosen here). Label exactly `"New timer"`.
- **T3-D11 — ScrollArea (carry-forward constraint 1)**: vertical `egui::ScrollArea`
  wraps ONLY the dynamic list content in both Running and History tabs; the
  selector row (and the Running heading + New timer button, History heading)
  stay OUTSIDE the scroll region. Running order preserved: all running cards
  first, then paused cards (each group as returned by `list_by_state`, ascending
  id). Empty-state texts stay inside the scroll region, verbatim:
  `"No active timers."` and `"No stopped timers."`. History lists ONLY stopped
  timers.
- **T3-D12 — Clock usage**: `now` for card readouts is read ONCE per frame in
  `TempusDeckApp::update` via `now_unix()` and passed down through `TabView`;
  `now` for drained actions is read per action at drain time. Machine timezone
  is the boot-captured `AppState.machine_timezone` (D4/D6) — never re-read.
- **T3-D13 — No repaint in this task**: NO `request_repaint_after` anywhere
  (Task 4, V15/V16). The elapsed readout is already computed per frame, so it
  will start ticking when Task 4 adds the repaint cadence; until then it
  refreshes on interaction. Do not add any repaint demand.
- **T3-D14 — 200-line mitigations (pre-applied)**: (a) `BootError` moves from
  `app_state.rs` to new `src/app/boot_error.rs` (contingency sanctioned by Task 1's
  plan); (b) ALL `app_state` tests (existing 3 + new) move to new
  `src/app/app_state_tests.rs` via the `#[cfg(test)] #[path = "app_state_tests.rs"] mod tests;`
  pattern (codebase precedent: `domain/timer_editability_tests.rs`). No other
  splits unless a file would exceed 200 lines (step 6 rules).

## 3. Step-by-step Implementation

### Step 0 — Preconditions

Run in order; STOP on any mismatch:
1. `git rev-parse --abbrev-ref HEAD` → must be `feat/wave2-egui-app-shell-tabs`.
2. `git status --porcelain` → must be empty (or only gitignored `logs/` noise).
3. Read `.gitignore` and confirm `logs/` is ignored (gitignore-compliance rule).
No commit in this step.

### Step 1 — `DebounceClock` (new file `src/app/debounce.rs`)

Create `src/app/debounce.rs` with exactly this structure (~140 lines incl. tests):

```rust
//! Per-action debounce gate for timer buttons and timer creation: an accepted
//! click disables its button for `BUTTON_DEBOUNCE_MS` wall-clock milliseconds.

use std::collections::HashMap;
use std::time::{Duration, Instant};

use crate::domain::TimerAction;

/// A few hundred ms so a double-click cannot fire two transitions (D7).
pub const BUTTON_DEBOUNCE_MS: u64 = 300;

const DEBOUNCE_WINDOW: Duration = Duration::from_millis(BUTTON_DEBOUNCE_MS);
type NowFn = Box<dyn Fn() -> Instant>;

pub struct DebounceClock {
    last_used_by_key: HashMap<(i64, TimerAction), Instant>,
    creation_last_used: Option<Instant>,
    now_fn: NowFn,
}

impl Default for DebounceClock {
    fn default() -> Self {
        Self::new()
    }
}

impl DebounceClock {
    pub fn new() -> Self {
        Self::with_now_fn(Box::new(Instant::now))
    }

    #[cfg(test)]
    fn with_now_fn(now_fn: NowFn) -> Self {
        Self {
            last_used_by_key: HashMap::new(),
            creation_last_used: None,
            now_fn,
        }
    }

    /// `true` while the (timer, action) button may be pressed again.
    pub fn allow(&self, timer_id: i64, action: TimerAction) -> bool {
        self.last_used_by_key
            .get(&(timer_id, action))
            .map_or(true, |last_used| self.gate_open(*last_used))
    }

    pub fn mark_used(&mut self, timer_id: i64, action: TimerAction) {
        self.last_used_by_key.insert((timer_id, action), self.now_fn());
    }

    /// `true` while the creation button may be pressed again.
    pub fn allow_creation(&self) -> bool {
        self.creation_last_used
            .map_or(true, |last_used| self.gate_open(last_used))
    }

    pub fn mark_creation_used(&mut self) {
        self.creation_last_used = Some(self.now_fn());
    }

    fn gate_open(&self, last_used: Instant) -> bool {
        self.now_fn().saturating_duration_since(last_used) >= DEBOUNCE_WINDOW
    }
}
```

Inline `#[cfg(test)] mod tests` at the bottom — use an `Rc<Cell<Instant>>` fake
clock through `with_now_fn` (seam per T3-D6; `Instant` is not `const`, so the
fake clock is built in helpers). Test module imports:
`use std::cell::Cell;`, `use std::rc::Rc;`, `use std::time::{Duration, Instant};`,
`use super::*;`

Helpers:

```rust
    fn fake_clock() -> (DebounceClock, Rc<Cell<Instant>>) {
        let now_cell = Rc::new(Cell::new(Instant::now()));
        let cell_clone = Rc::clone(&now_cell);
        let clock = DebounceClock::with_now_fn(Box::new(move || cell_clone.get()));
        (clock, now_cell)
    }

    fn advance(clock_time: &Rc<Cell<Instant>>, millis: u64) {
        clock_time.set(clock_time.get() + Duration::from_millis(millis));
    }
```

Required tests (names exact):
1. `allow_is_true_before_first_use`
2. `mark_used_disables_within_the_window` — mark at t0, advance 299 →
   `allow` false; advance to 300 → `allow` true (`>=` semantics).
3. `different_keys_do_not_block_each_other` — mark (1, Pause); (1, Resume) and
   (2, Pause) still allowed.
4. `creation_gate_is_independent_of_timer_keys` — `mark_creation_used` blocks
   `allow_creation` inside the window but not `allow(1, Pause)`; vice versa.
5. `mark_creation_used_disables_within_the_window` — 299/300 boundary.

Wire into `src/app/mod.rs`: add `mod debounce;` to the module list (keep
alphabetical placement: after `app_state`? — the existing list is alphabetical:
`app_state, clock, data_dir, tabs, tempus_deck_app`; insert `debounce` between
`data_dir` and `tabs`). NO re-export needed (internal to `app`).

Gate (step 7 procedure). Commit **C1**:
`feat(app): add debounced action gate for timer buttons`

### Step 2 — `AppState` operations + 200-line pre-splits

#### 2.1 Additive domain change (only one line)

`src/domain/timer_state.rs` — extend the `TimerAction` derive ONLY (line 8–9):
`#[derive(Debug, Clone, Copy, PartialEq, Eq)]` →
`#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]`.
Do NOT touch `TimerState` or anything else in domain.

#### 2.2 New file `src/app/boot_error.rs` (~45 lines)

Move from `app_state.rs` lines 69–106, unchanged, plus a module doc:
`//! Boot failure types surfaced by app wiring (data dir, storage, timezone).`
Contents: `BootError` enum (`DataDir(std::io::Error)`, `Storage(StorageError)`,
`Timezone(GetTimezoneError)`), `Display` impl, `Error` impl, `From<StorageError>`,
`From<GetTimezoneError>` — imports:
`use std::fmt::{Display, Formatter};`, `use iana_time_zone::GetTimezoneError;`,
`use crate::persistence::StorageError;`.

#### 2.3 `src/app/mod.rs` updates

- Module decls (alphabetical): `mod app_state; mod boot_error; mod clock;
  mod data_dir; mod debounce; mod tabs; mod tempus_deck_app;`
- Re-exports: `pub use app_state::{AppState, AppStateSources};` and
  `pub use boot_error::BootError;` (BootError no longer re-exported from
  `app_state`). Keep `pub use clock::now_unix;` and `pub use tempus_deck_app::TempusDeckApp;`.
- Update the module doc header to mention `debounce` and `timer_card` (add
  `timer_card` in step 3).

#### 2.4 `src/app/app_state.rs` — remove moved blocks, add operations

- Delete the `BootError` block (now in `boot_error.rs`) and the entire inline
  test module (moving to `app_state_tests.rs` in 2.5). At the file bottom add:
  ```rust
  #[cfg(test)]
  #[path = "app_state_tests.rs"]
  mod tests;
  ```
- Imports change to:
  `use crate::domain::{InitialOffset, Timer, TimerAction, TimerStartRequest, TimerState};`
  `use crate::persistence::{StorageError, StoredTimer, TimerRepository, TimerTransition, TimerUpdateError};`
- Add to `impl AppState` (after the existing accessor methods, before the closing
  brace), following the crate's style:

```rust
    /// Creation IS start (Wave 1 lifecycle): the timer is persisted directly in
    /// `Running`, its start date is the creation moment (no backdating input in
    /// Wave 2). The timezone is the machine timezone captured at boot.
    pub fn create_timer(&mut self, now: UnixSeconds) -> Result<(), TimerUpdateError> {
        let request = TimerStartRequest {
            name: None,
            comment: None,
            timezone: self.machine_timezone.clone(),
            hourly_rate: None,
            initial_offset: InitialOffset::zero(),
        };
        let timer = Timer::start(request, now)?;
        self.repository.save(&timer)?;
        self.reload_from_db()?;
        Ok(())
    }

    /// Applies one state-valid action through the persistence layer and
    /// reloads the lists. Errors return early WITHOUT reloading; the UI layer
    /// reloads defensively (T3-D5).
    pub fn apply(&mut self, transition: TimerTransition) -> Result<(), TimerUpdateError> {
        self.repository.apply_transition(transition)?;
        self.reload_from_db()?;
        Ok(())
    }
```

Notes for the implementer: `?` converts via the existing `From` impls
(`StorageError → TimerUpdateError`, `DomainError → TimerUpdateError`) — do not
add `.map_err` calls. Add `use crate::domain::UnixSeconds;` if not already
imported. `reload_from_db` is `pub(crate)` in the same file — direct call.

#### 2.5 New file `src/app/app_state_tests.rs` (~165 lines)

- Header comment: `//! `AppState` tests (moved out of `app_state.rs` for the
  200-line rule; compiled via `#[path]`).`
- Imports (top):
  `use std::path::Path;`, `use rusqlite::Connection;`, `use super::*;`,
  `use crate::domain::{DomainError, InitialOffset, Timer, TimerAction, TimerStartRequest, TimerState, UnixSeconds};`,
  `use crate::persistence::{TimerTransition, TimerUpdateError};`
- Move the existing 3 tests from `app_state.rs` VERBATIM (with their helpers
  `start_request`, `in_memory_repository`, `sources`).
- Add these tests (names and assertions exact):

1. `create_timer_persists_a_running_timer_with_machine_timezone` —
   `AppState::new(sources(in_memory_repository()))`; `state.create_timer(UnixSeconds::new(1_700_000_000)).unwrap()`;
   assert running list len 1, paused 0, stopped 0; stored timer:
   `state() == TimerState::Running`, `timezone() == "Europe/Lisbon"`,
   `created_at() == UnixSeconds::new(1_700_000_000)`, `name().is_none()`,
   `hourly_rate().is_none()`.
2. `create_timer_rejects_an_empty_machine_timezone` — clone `sources(...)`,
   set `machine_timezone = String::new()` before `AppState::new`;
   `create_timer(...)` returns
   `Err(TimerUpdateError::Domain(DomainError::EmptyTimezone))` (assert with
   `matches!`); running list stays 0.
3. `apply_pause_moves_a_running_timer_to_paused` — create via
   `create_timer`, take `state.running_timers()[0].id()`, `apply(TimerTransition
   { timer_id, action: TimerAction::Pause, at: now + 100 })`; assert running 0,
   paused 1.
4. `apply_resume_returns_a_paused_timer_to_running` — pause then resume;
   assert running 1, paused 0.
5. `apply_stop_moves_a_running_timer_to_stopped` — assert stopped 1, running 0.
6. `apply_an_invalid_transition_is_rejected` — create, stop at `now + 100`,
   then `apply` Resume at `now + 200` →
   `matches!(result, Err(TimerUpdateError::Domain(DomainError::InvalidTransition { .. })))`;
   stopped list still 1, running 0 (no-op semantics at this layer).

Fixtures follow the existing helpers (in-memory SQLite via `Connection::open_in_memory`
through `TimerRepository::new`, same as the 3 moved tests).

#### 2.6 Import-path fix-ups (compile-critical)

- `src/app/data_dir.rs`: `use super::app_state::BootError;` → `use super::boot_error::BootError;`
- `src/app/tempus_deck_app.rs`: `use super::app_state::{AppState, AppStateSources, BootError};`
  → `use super::app_state::{AppState, AppStateSources};` plus
  `use super::boot_error::BootError;`

Gate. Commit **C2**:
`feat(app): create-timer and transition application in app state`

### Step 3 — Timer card + tab wiring

#### 3.1 New file `src/app/timer_card.rs` (~120 lines)

Structure exactly as follows (implementer writes the real code; signatures and
constants are normative):

```rust
//! One timer card: display name, live HH:MM:SS elapsed readout, start (or
//! stop) ISO date/time, and the state-valid action buttons with debounce.
//! Rendering only: actions are deferred through `TabAction` and applied by
//! `TempusDeckApp`; no repository or connection access lives here.

use eframe::egui;

use super::debounce::DebounceClock;
use super::tabs::TabAction;
use crate::domain::{TimerAction, TimerState, UnixSeconds, elapsed_seconds};
use crate::persistence::StoredTimer;
use crate::time::{SegmentVisibility, format_hhmmss, format_iso_utc};

const CARD_SPACING: f32 = 8.0;
const ELAPSED_ERROR_TEXT: &str = "--:--:--";

/// Param-object exception to the max-args rule: everything one card needs per frame.
pub struct TimerCard<'a> {
    pub stored_timer: &'a StoredTimer,
    pub now: UnixSeconds,
    pub debounce: &'a mut DebounceClock,
    pub actions: &'a mut Vec<TabAction>,
}

impl TimerCard<'_> {
    pub fn show(&mut self, ui: &mut egui::Ui) {
        egui::Frame::group(ui.style()).show(ui, |card_ui| {
            self.render_name(card_ui);
            self.render_elapsed(card_ui);
            self.render_timestamp(card_ui);
            self.render_buttons(card_ui);
        });
        ui.add_space(CARD_SPACING);
    }
```

Private render helpers (all `fn`, no pub):

- `render_name(&self, ui)` → `ui.label(self.stored_timer.timer().display_name());`
- `render_elapsed(&self, ui)` → `ui.label(self.elapsed_text());`
- `elapsed_text(&self) -> String`:
  ```rust
  match elapsed_seconds(self.stored_timer.timer(), self.now) {
      Ok(seconds) => format_hhmmss(seconds, SegmentVisibility::all_visible()),
      Err(_) => ELAPSED_ERROR_TEXT.to_string(),
  }
  ```
- `render_timestamp(&self, ui)`:
  ```rust
  let timer = self.stored_timer.timer();
  match timer.state() {
      TimerState::Stopped => {
          let stop_text = timer.stopped_at().map(format_iso_utc).unwrap_or_else(|| "-".to_string());
          ui.label(format!("Stopped: {stop_text}"));
      }
      _ => ui.label(format!("Started: {}", format_iso_utc(timer.started_at()))),
  }
  ```
- `render_buttons(&mut self, ui)`:
  ```rust
  ui.horizontal(|row| match self.stored_timer.timer().state() {
      TimerState::Running => {
          self.render_action_button(row, TimerAction::Pause);
          self.render_action_button(row, TimerAction::Stop);
      }
      TimerState::Paused => {
          self.render_action_button(row, TimerAction::Resume);
          self.render_action_button(row, TimerAction::Stop);
      }
      TimerState::Stopped => {}
  });
  ```
- `render_action_button(&mut self, ui: &mut egui::Ui, action: TimerAction)` (2 params ✓):
  ```rust
  let timer_id = self.stored_timer.id();
  let enabled = self.debounce.allow(timer_id, action);
  let response = ui.add_enabled(enabled, egui::Button::new(button_label(action)));
  if response.clicked() {
      self.debounce.mark_used(timer_id, action);
      self.actions.push(TabAction::Apply { timer_id, action });
  }
  ```
  (order per spec §3.3: `allow` → on click `mark_used` then defer `Apply`.)
- Free fn at file bottom:
  ```rust
  fn button_label(action: TimerAction) -> &'static str {
      match action {
          TimerAction::Pause => "Pause",
          TimerAction::Resume => "Resume",
          TimerAction::Stop => "Stop",
      }
  }
  ```

No tests in this file (D11/V17: egui render files are untested). If this file
were to exceed 200 lines, the sanctioned split is: move `render_buttons`,
`render_action_button` and `button_label` into `src/app/card_buttons.rs` as an
additional `impl<'a> TimerCard<'a>` block with `pub(super)` methods — do this
ONLY if step 6's line check demands it.

#### 3.2 Rewrite `src/app/tabs.rs` (~135 lines)

- DELETE both `provisional_running_row` and `provisional_stopped_row`
  (carry-forward constraint 2 — do not reuse them).
- Update the module doc header: remove the "Row rendering is provisional"
  sentence; say cards render through `timer_card.rs` and the Running tab hosts
  the "New timer" action.
- Imports: keep `use eframe::egui;`, `use super::app_state::AppState;`; add
  `use super::debounce::DebounceClock;`, `use super::timer_card::TimerCard;`,
  `use crate::domain::{TimerAction, UnixSeconds};`,
  `use crate::persistence::StoredTimer;`. REMOVE
  `use crate::domain::{Timer, TimerState};` and `use crate::time::format_iso_utc;`
  (no longer used here).
- Keep `Tab` enum and `label()` unchanged.
- Add after `Tab`:
  ```rust
  /// One user-initiated action queued by the tab content and applied by
  /// `TempusDeckApp` after rendering (T3-D3).
  pub enum TabAction {
      CreateTimer,
      Apply { timer_id: i64, action: TimerAction },
  }
  ```
- `TabView` gains fields (keep the param-object doc comment, updated):
  ```rust
  pub struct TabView<'a> {
      pub app_state: &'a AppState,
      pub selected: &'a mut Tab,
      pub now: UnixSeconds,
      pub debounce: &'a mut DebounceClock,
      pub actions: &'a mut Vec<TabAction>,
  }
  ```
- `show(&mut self, ui)` keeps the selector row + `ui.separator()` + match
  dispatch (selector row OUTSIDE the scroll regions, constraint 1).
- `render_running_tab(&mut self, ui)`:
  ```rust
  ui.heading(Tab::Running.label());
  self.show_new_timer_button(ui);
  egui::ScrollArea::vertical().show(ui, |scroll_ui| {
      self.render_active_cards(scroll_ui);
  });
  ```
- `show_new_timer_button(&mut self, ui)`:
  ```rust
  let enabled = self.debounce.allow_creation();
  let response = ui.add_enabled(enabled, egui::Button::new("New timer"));
  if response.clicked() {
      self.debounce.mark_creation_used();
      self.actions.push(TabAction::CreateTimer);
  }
  ```
- `render_active_cards(&mut self, scroll_ui)`:
  ```rust
  if !self.has_active_timers() {
      scroll_ui.label("No active timers.");
      return;
  }
  for stored_timer in self.app_state.running_timers() {
      let mut card = TimerCard {
          stored_timer,
          now: self.now,
          debounce: &mut *self.debounce,
          actions: &mut *self.actions,
      };
      card.show(scroll_ui);
  }
  for stored_timer in self.app_state.paused_timers() {
      let mut card = TimerCard {
          stored_timer,
          now: self.now,
          debounce: &mut *self.debounce,
          actions: &mut *self.actions,
      };
      card.show(scroll_ui);
  }
  ```
  BORROW-CHECK RULE (do not "simplify" into a helper method): the `TimerCard`
  literal must be constructed inline in each loop exactly as above. Field-level
  borrows (`self.app_state` immutably + `&mut *self.debounce` + `&mut *self.actions`)
  are disjoint and compile; a helper taking `&mut self` together with a
  `stored_timer` reference borrowed from `self.app_state` will NOT compile.
- `has_active_timers(&self) -> bool` (single-section-boolean extraction):
  ```rust
  !self.app_state.running_timers().is_empty()
      || !self.app_state.paused_timers().is_empty()
  ```
- `render_history_tab(&mut self, ui)`:
  ```rust
  ui.heading(Tab::History.label());
  egui::ScrollArea::vertical().show(ui, |scroll_ui| {
      if self.app_state.stopped_timers().is_empty() {
          scroll_ui.label("No stopped timers.");
          return;
      }
      for stored_timer in self.app_state.stopped_timers() {
          let mut card = TimerCard {
              stored_timer,
              now: self.now,
              debounce: &mut *self.debounce,
              actions: &mut *self.actions,
          };
          card.show(scroll_ui);
      }
  });
  ```
  (History cards get no buttons for free: `TimerState::Stopped` renders none.)
- `render_settings_tab(&self, ui)` unchanged.

#### 3.3 `src/app/tempus_deck_app.rs` (~100 lines)

- Add field `debounce: DebounceClock` to `TempusDeckApp`; `new` initializes it
  with `DebounceClock::new()`.
- Imports add: `use super::clock::now_unix;`, `use super::debounce::DebounceClock;`,
  `use super::tabs::{Tab, TabAction, TabView};`, `use crate::domain::TimerAction;`,
  `use crate::persistence::TimerTransition;`.
- Replace `update` with:

```rust
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        let mut actions = Vec::new();
        let now = now_unix();
        egui::CentralPanel::default().show(ctx, |ui| {
            let Self { app_state, debounce, selected_tab } = self;
            let mut tab_view = TabView {
                app_state: &*app_state,
                selected: selected_tab,
                now,
                debounce,
                actions: &mut actions,
            };
            tab_view.show(ui);
        });
        self.drain_actions(actions);
    }
```

- Private helpers on `TempusDeckApp`:

```rust
    /// Errors are ignored at the UI layer and the lists are reloaded
    /// defensively (T3-D5: no-op + reload; no logging dependency in Wave 2).
    fn create_timer(&mut self) {
        let now = now_unix();
        if self.app_state.create_timer(now).is_err() {
            let _ = self.app_state.reload_from_db();
        }
    }

    fn apply_action(&mut self, timer_id: i64, action: TimerAction) {
        let transition = TimerTransition { timer_id, action, at: now_unix() };
        if self.app_state.apply(transition).is_err() {
            let _ = self.app_state.reload_from_db();
        }
    }

    fn drain_actions(&mut self, actions: Vec<TabAction>) {
        for tab_action in actions {
            match tab_action {
                TabAction::CreateTimer => self.create_timer(),
                TabAction::Apply { timer_id, action } => self.apply_action(timer_id, action),
            }
        }
    }
```

#### 3.4 `src/app/mod.rs` final state

Module decls (alphabetical): `app_state`, `boot_error`, `clock`, `data_dir`,
`debounce`, `tabs`, `tempus_deck_app`, `timer_card`. Re-exports:
`AppState`, `AppStateSources` (from `app_state`), `BootError` (from
`boot_error`), `now_unix` (from `clock`), `TempusDeckApp` (from
`tempus_deck_app`). `timer_card`/`tabs`/`debounce` stay private to `app`.

Gate. Commit **C3**:
`feat(app): timer cards with live readout and state-valid buttons`

### Step 4 — Windows cross-build check (carry-forward constraint 3)

`scripts/build-windows.sh` does NOT exist in this repo (verified: `scripts/`
holds only `dev-checks.sh`), so run the cross-build directly in the container.
The Dockerfile already ships MinGW-w64 (`gcc-mingw-w64-x86-64`) and the
`x86_64-pc-windows-gnu` target; there is no `.cargo/config.toml`, so supply the
linker via Cargo's config env var:

```
docker compose -f /multi-time-counter/docker-compose.yml run --rm \
  -e CARGO_TARGET_X86_64_PC_WINDOWS_GNU_LINKER=x86_64-w64-mingw32-gcc \
  rust cargo build --locked --target x86_64-pc-windows-gnu
```

Exit code 0 required (authoritative). On failure: report the failing check and
STOP — do not "fix" by removing `--locked` or changing dependencies.

### Step 5 — Manual validation note for the user (required deliverable)

Interactive GUI smoke testing cannot run headlessly in the container. The
implementer MUST append this section, verbatim-adjusted to reality, to the
Task 3 completion summary returned to the caller:

> **Windows manual validation (user action required):** run the app on Windows
> (host build or cross-built `x86_64-pc-windows-gnu` binary). 1) Click
> "New timer" 4–5 times so the Running list exceeds the 600×400 default window —
> the tab selector row must stay visible and reachable while the cards scroll
> into view inside the vertical scroll area. 2) Each new timer appears
> immediately as a Running card with the ISO date/time default name, a live
> HH:MM:SS readout and "Started: <ISO>" — click somewhere in the window to
> trigger a repaint and confirm the readout advances (auto-ticking arrives in
> Task 4). 3) Pause → card shows Resume + Stop; Resume → Pause + Stop; Stop →
> card disappears from Running and appears in History read-only (name,
> "Stopped: <ISO>", final elapsed, zero buttons). 4) A just-clicked button is
> briefly disabled (300 ms debounce). 5) The DB file exists at
> `%APPDATA%\TempusDeck\tempusdeck.sqlite3` and survives an app restart
> (timers reload into the right lists).

### Step 6 — Verification

1. **Line/structure audit** (`wc -l` equivalent inside the container or host
   read): every touched `src/` file ≤ 200 lines. If `timer_card.rs` or
   `tabs.rs` exceeds it, apply ONLY the sanctioned splits (T3-D14 /
   step 3.1 contingency) and re-run the gate before committing.
2. **Spec checklist recheck for 4.5a** (frontend-specialist will diff against
   the 4.1a spec; Task 4 owns V15/V16 — out of this task):
   - V6: Running lists running first then paused, each as a card.
   - V7: History lists stopped only; cards show name, stop ISO, final
     elapsed; zero action buttons.
   - V9: New timer button on Running tab only; creation via `Timer::start`
     with `name: None, comment: None, hourly_rate: None,
     initial_offset: InitialOffset::zero()`; immediately `Running`; persisted
     via `TimerRepository::save`; list reloads.
   - V10: unnamed timer displays ISO date/time of its start
     (`Timer::display_name()`).
   - V11: card shows name, full `HH:MM:SS` via
     `SegmentVisibility::all_visible()`, start ISO always visible while
     running/paused.
   - V12: buttons exactly per state (Running: Pause+Stop; Paused: Resume+Stop;
     Stopped: none).
   - V13: `BUTTON_DEBOUNCE_MS = 300` in `debounce.rs`; keyed by (timer id,
     action); disabled for 300 ms after click; `DebounceClock` unit-tested and
     egui-free.
   - V14: no `Connection`/SQL references in `tabs.rs`, `timer_card.rs`,
     `tempus_deck_app.rs`; all writes flow `AppState` → `TimerRepository`.
   - V17: `app_state.rs` and `debounce.rs` import no egui items; egui files
     (`tabs.rs`, `timer_card.rs`, `tempus_deck_app.rs`) contain no
     domain/persistence logic beyond rendering calls into `AppState`/`time`
     helpers.
   - V19: default egui styling (no theme/color/font overrides anywhere in the
     new code); cards visually separated (`Frame::group` + spacing).
3. **Carry-forward constraint audit (4.5b input)**:
   - Vertical `egui::ScrollArea` around Running/History list content only;
     selector row outside; heading + New timer button outside (Running).
   - `provisional_running_row` / `provisional_stopped_row` are gone
     (`grep provisional src/` must return nothing).
   - Running-before-paused ordering preserved; stopped-only History; both
     empty-state texts verbatim.
4. **Gitignore compliance before each commit**: `git status --porcelain`;
   verify no `logs/` path is staged (`logs/checks/` must stay untracked);
   stage only the intended files per commit.

### Step 7 — Gate procedure (every gate run)

Via `alpine-vm` MCP only:
1. `alpine-vm_vm_status` (always first).
2. `docker compose -f /multi-time-counter/docker-compose.yml run --rm rust sh scripts/dev-checks.sh`
3. Acceptance: exit code 0 AND `ALL CHECKS PASSED` in output. The harness runs
   fmt-check, `cargo check --locked`, `cargo test --locked`, clippy
   (`-D warnings`) — all four must pass.
4. If the MCP tools are unavailable, write the code and return
   "gate run requested" to the caller; do not commit ungated `src/` changes.

### Step 8 — Commits (only these three, each gated)

| Commit | Message | Contents |
|---|---|---|
| C1 | `feat(app): add debounced action gate for timer buttons` | `src/app/debounce.rs`, `src/app/mod.rs` (mod decl) |
| C2 | `feat(app): create-timer and transition application in app state` | `src/app/app_state.rs`, `src/app/app_state_tests.rs`, `src/app/boot_error.rs`, `src/app/mod.rs`, import fix-ups in `data_dir.rs`/`tempus_deck_app.rs`, `src/domain/timer_state.rs` (Hash derive) |
| C3 | `feat(app): timer cards with live readout and state-valid buttons` | `src/app/timer_card.rs`, `src/app/tabs.rs`, `src/app/tempus_deck_app.rs`, `src/app/mod.rs` |

Rules: no pushes, no branch changes, no TODO-file edits, no version changes,
no doc-file edits (`.agent/project-structure.md`, `architecture.md`, `docs/`
are Task 5 / 4.4 scope).

## 4. Out of Scope (explicit — do NOT touch)

- Repaint-on-tick: NO `request_repaint_after` call in this task (Task 4,
  V15/V16). The readout is computed per frame from `now`; it only refreshes on
  user interaction until Task 4.
- Info window; name/comment editing UI (Wave 3); backdating input (Wave 3 —
  creation always uses `InitialOffset::zero()`); hourly-rate UI (rate `None`).
- Settings tab content (Wave 5); layout switching (Wave 5).
- Docs updates: `.agent/project-structure.md`, `architecture.md`,
  `docs/egui-ui-conventions.md` (Task 5 / 4.4).
- TODO file `[DONE]` marking (4.6), merge/push (step 5), version bump (D10).
- Any error-display UI for `create_timer`/`apply` failures (T3-D5 chose
  ignore-with-reload; revisit if a later wave requests it).

## 5. Risks & Fallbacks

- **egui API drift**: this plan uses `egui::Frame::group(ui.style())`,
  `ui.add_enabled(bool, egui::Button::new(..))`, `egui::ScrollArea::vertical().show`
  — all standard egui 0.31.1 API (deps pinned in `Cargo.toml`; do NOT upgrade).
  If `Frame::group` fails to compile on the pinned version, STOP and report the
  compiler error to the caller instead of substituting a different container.
- **Borrow checker**: the inline `TimerCard` construction inside the list loops
  is deliberate (T3-D3 + step 3.2 borrow rule). If a "cleaner" refactor is
  attempted and fails, revert to the plan's literal structure.
- **Clippy strictness** (`-D warnings`): likely friction points — unused
  `#[cfg(test)]` constructor (already cfg-gated), `Default` impl for
  `DebounceClock::new` (provided), `let _ = result;` on `Result` (allowed).
  Fix lint findings inside the planned structure only.
- **VM/Docker unavailable** ⇒ gate cannot run ⇒ pause and notify the user
  (no host fallback; host has no Cargo).
