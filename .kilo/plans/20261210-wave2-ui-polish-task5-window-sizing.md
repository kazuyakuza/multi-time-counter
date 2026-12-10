# Task 5 Implementation Plan — Window Opens Sized to Fit the Timer List (Wave 2 Follow-up)

> Sub-step 4.1b of the Critical Workflow for TODO Task 5
> (`.agent/todos/20261210/20261210-todo-1-wave2-ui-polish.md` §"Task 5").
> Global plan (D-F binding): `.kilo/plans/20261210-wave2-ui-polish.md`.
> Spec revision R5 (binding — constants and API names are frozen):
> `.kilo/plans/20261209-wave2-app-shell-tabs-frontend-spec.md` §R5, §R7 items V29–V35.
> Target implementer: JUNIOR developer under 50% restriction (step 4.2 only).
> Front-end related task: 4.1a (R5) is already done; 4.5a verification comes later;
> this plan covers ONLY the 4.2 implementation sub-step.
> egui/eframe 0.31.1 API facts below were verified via Context7 during 4.1b
> (no guessing): `InputState::viewport() -> &ViewportInfo`,
> `ViewportInfo::monitor_size: Option<Vec2>` (egui points),
> `Context::send_viewport_cmd(ViewportCommand::InnerSize(Vec2))`,
> `ViewportBuilder::with_inner_size(impl Into<Vec2>)` (accepts `[f32; 2]`).

## 1. Task Statement (verbatim source of truth)

> ### Task 5: Window starts sized to fit the timer list
> - The app window must open sized to fit the timer list content (width and
>   height), with max height capped by the screen resolution (never larger than
>   the screen). Content smaller than a sensible minimum → use the minimum.
> - Every time the app opens it performs this fit-to-content resize (same
>   behavior on every launch).
> - The future vertical ↔ horizontal layout switch (Wave 5) must apply the same
>   fit-to-content resize on switch. (Structure hooks now; the switch itself
>   arrives in Wave 5.)
> - Future note (do NOT implement now): a Wave 5 setting may let the user keep
>   a manually-set window size instead of auto-fit.

## 2. Fixed Decisions (do NOT re-decide)

- **D-F (global plan):** boot restructure to `main.rs`; egui-free
  `app/window_sizing.rs`; first-frame clamp via viewport info +
  `ViewportCommand::InnerSize` applied once.
- **R5.1 (spec, binding):** `main.rs` holds a `boot_app_state() ->
  Result<AppState, BootError>` helper running `boot_data_dir()` → database
  path → `rusqlite::Connection::open` (via `StorageError::from_rusqlite`) →
  `TimerRepository::new` → `iana_time_zone::get_timezone()` →
  `AppState::new(AppStateSources { .. })`, all BEFORE `NativeOptions` and
  `eframe::run_native`. `main` returns `Result<(), Box<dyn std::error::Error>>`
  so `BootError` and `eframe::Error` propagate with `?`. Sole construction is
  `TempusDeckApp::with_state(cc, app_state) -> Self`; `TempusDeckApp::new` is
  REMOVED — no `#[cfg(test)]` alternate production path.
- **Boot-error handling (pinned here, per the planner's recommendation):**
  propagate with `?` — the Rust runtime prints `Error: <Debug>` to stderr and
  exits non-zero BEFORE any window exists ("no window beats a broken one").
  Known limitation, accepted: the console only exists in debug builds, so a
  release (GUI-subsystem) boot failure is silent. Do NOT add a placeholder
  window, message box, or logging dependency.
- **R5.2 (spec, binding):** egui-free `content_size(timer_count, stopped_count,
  screen: Option<(f32, f32)>) -> (f32, f32)`. `timer_count` =
  `active_timers_newest_first().len()`, `stopped_count` =
  `stopped_timers().len()`. The estimate fits the LARGER of the two lists
  (`max(timer_count, stopped_count)`) — it never sums both. Width is
  independent of counts. Normative formula (exact constants live in
  `style.rs`; `window_sizing.rs` imports them, exposes no egui types):
  1. `content_width = CARD_WIDTH_TARGET + WINDOW_HORIZONTAL_CHROME` = **560.0**.
  2. For `count = max(timer_count, stopped_count)`: nonzero list estimate =
     `count * CARD_HEIGHT_ESTIMATE + (count - 1) * CARD_SPACING`; zero uses
     `EMPTY_LIST_HEIGHT`.
  3. Add `WINDOW_FIXED_HEIGHT` to the list estimate.
  4. Floor independently at `(MIN_WINDOW_WIDTH, MIN_WINDOW_HEIGHT)`.
  5. If `screen = Some((sw, sh))`, cap the FLOORED result with
     `(min(w, sw), min(h, sh))` — the screen cap is LAST and wins even on a
     screen smaller than the floor. `None` applies no cap.

  Pinned constant values (R5.2 table): `CARD_WIDTH_TARGET = 520.0`,
  `WINDOW_HORIZONTAL_CHROME = 40.0`, `CARD_HEIGHT_ESTIMATE = 176.0`
  (conservative per-card height INCLUDING the History `Stopped:` line),
  `CARD_SPACING = 12.0` (already exists in `style.rs` — reuse, do NOT
  duplicate), `WINDOW_FIXED_HEIGHT = 144.0`, `EMPTY_LIST_HEIGHT = 48.0`,
  `MIN_WINDOW_WIDTH = 480.0`, `MIN_WINDOW_HEIGHT = 320.0`.
- **R5.3 (spec, binding):** initial `ViewportBuilder` inner size =
  `content_size(active, stopped, None)` (monitor info is not reliably
  available before the window exists); keep `.with_title("TempusDeck")` and
  `.with_resizable(true)`; remove the fixed `[600.0, 400.0]`.
  `TempusDeckApp` owns `size_applied: bool`; first `update`, BEFORE panel
  rendering, calls `apply_initial_window_size_once` which sets the flag and
  calls the separate reusable `fit_window_to_content(&self, ctx)` exactly
  once. Monitor size read exactly as
  `ctx.input(|input| input.viewport().monitor_size)` (NOT `screen_rect` /
  `inner_rect`); command exactly
  `ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(egui::Vec2::new(width, height)))`
  (Vec2, not a tuple). If monitor info is `None`, send the uncapped estimate
  once and do NOT retry or poll. Guard is one-shot: later frames, tab
  switches, create/pause/resume/stop never auto-resize (V34) — the guard
  prevents fighting user resizes after the first frame; the unguarded
  `fit_window_to_content` is the Wave 5 layout-switch hook.
- **Invariants (must hold after the restructure):**
  - T3-D3 drain order preserved: `update` still renders → drains
    `TabAction`s → repaint decision. The sizing call is INSERTED as the
    first line of `update`; nothing else moves.
  - Repaint gating semantics unchanged (`has_running_timers()` +
    `request_repaint_after(TICK_INTERVAL_MS)` after the drain; Q1 stays open
    — do not touch it; if any edit would alter Q1 semantics, STOP and report).
  - `style::apply` still runs ONCE per app lifetime — its call site moves
    from the old `new` to the FIRST statement of `with_state` (pinned).
  - Debounce untouched. `AppState` untouched. Card metrics untouched.
- **Test-expectation deviations from the caller's sketch (resolved by the
  binding R5.2 constants — follow the spec, not the sketch):**
  - "1 running card → height > MIN" does NOT hold numerically:
    `1 * 176 + 144 = 320.0 = MIN_WINDOW_HEIGHT` exactly. The plan encodes a
    `== (560.0, 320.0)` test for 1 card and a growth test with 2 cards
    (`== (560.0, 508.0)`).
  - "stopped card height > running card height" does NOT apply: R5.2 uses ONE
    conservative `CARD_HEIGHT_ESTIMATE = 176.0` that already includes the
    History `Stopped:` line, and the estimator fits `max(timer_count,
    stopped_count)`. The equivalent test is equality:
    `content_size(2, 5, None) == content_size(5, 0, None) == (560.0, 1072.0)`.

## 3. Scope

**In scope (exactly these files):**
- `src/main.rs` — boot chain + `Result<(), Box<dyn std::error::Error>>` +
  initial inner size (commit 1 and commit 2).
- `src/app/tempus_deck_app.rs` — `with_state` replaces `new`; `size_applied`
  field; two sizing helpers; first-line call in `update`.
- `src/app/mod.rs` — new private `mod window_sizing;` + public re-exports
  (`boot_data_dir`, `DATABASE_FILE_NAME`, `content_size`) + doc header line.
- `src/app/style.rs` — the seven new R5.2 sizing constants (with one-line
  rationales).
- `src/app/window_sizing.rs` — NEW, egui-free estimator.
- `src/app/window_sizing_tests.rs` — NEW, egui-free tests via `#[path]`.

**Out of scope (explicit — implementer MUST NOT touch):**
- `src/app/tabs.rs`, `src/app/timer_card.rs`, `src/app/app_state.rs` (+ test
  files), `src/app/boot_error.rs`, `src/domain/**`, `src/persistence/**`,
  `src/time/**` — all unchanged (V35 scope guard).
- Wave 5 layout switch implementation, size-retention/"keep my size" setting,
  Q1 semantics, card metrics, Task 6 docs/spec/verification artifacts.
- No new dependencies; `Cargo.lock` unchanged; version stays `0.1.0`.
- `docs/egui-ui-conventions.md`, `.agent/project-structure.md`,
  `.agent/project-info/architecture.md` — Task 6 updates those.

## 4. Pre-Implementation Facts (verified in current code)

- `src/main.rs` (26 lines): returns `eframe::Result`; builder uses
  `.with_title(APP_NAME).with_resizable(true).with_inner_size([600.0, 400.0])`;
  creator closure calls `TempusDeckApp::new(cc)?`. The Task 1 attribute
  `#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]` is at
  line 1 and MUST be preserved.
- `src/app/tempus_deck_app.rs` (95 lines): `TempusDeckApp::new(cc)` performs
  the whole boot chain (data dir → `Connection::open` → repos → tz →
  `AppState`) with `style::apply(&cc.egui_ctx)` as its first statement;
  `update()` renders `CentralPanel`/`TabView` → `drain_actions` → repaint
  gated by `has_running_timers()`; `TICK_INTERVAL_MS = 250`.
- `src/app/app_state.rs`: `active_timers_newest_first() -> &[StoredTimer]`,
  `stopped_timers() -> &[StoredTimer]`, `has_running_timers()` (pub(crate)) —
  all count sources already exist; no AppState change needed.
- `src/app/style.rs` (55 lines): `CARD_SPACING = 12.0` already exists; the
  other seven R5.2 constants do not exist yet.
- `src/app/mod.rs` (21 lines): private module list; currently re-exports only
  `AppState`, `AppStateSources`, `BootError`, `now_unix`, `TempusDeckApp`.
- `src/app/data_dir.rs`: `boot_data_dir() -> Result<PathBuf, BootError>` and
  `DATABASE_FILE_NAME = "tempusdeck.sqlite3"` exist (used inside the old
  `new`; after the move they are needed by `main.rs`).
- `src/app/boot_error.rs`: `BootError::{DataDir, Storage, Timezone}` with
  `From<StorageError>` and `From<GetTimezoneError>` — preserved by R5.1's
  `?` chain.
- `TimerRepository::new(Connection) -> Result<_, StorageError>` and
  `StorageError::from_rusqlite(rusqlite::Error)` exist (imports already used
  by `tempus_deck_app.rs` today).
- Test pattern precedent: `#[cfg(test)] #[path = "app_state_tests.rs"] mod
  tests;` (app_state.rs lines 122–128) — reuse for `window_sizing.rs`.
- Existing test count: 144 passing in the container gate.

## 5. Implementation Steps (tiny, ordered; TWO commits)

### Step 1 — Pre-flight git/branch check (STOP condition)

1. Run `git rev-parse --abbrev-ref HEAD` (host shell, single command).
   MUST be exactly `feat/wave2-ui-polish`. If not: STOP, do nothing, report
   the branch back to the caller (branch setup belongs to workflow step 2).
2. Run `git status --short` (read-only). Expected pre-existing noise that
   MUST NEVER be staged: `logs/` (gitignored), `.playwright-mcp/`, the
   modified spec file `.kilo/plans/20261209-wave2-app-shell-tabs-frontend-spec.md`,
   and other tasks' plan/verification `.md` files under `.kilo/plans/`.
   Untracked source files other than the two new files created in Step 7
   (`window_sizing.rs`, `window_sizing_tests.rs`) must not exist; if any
   appear, STOP and report.
3. Read `.gitignore` (project root) to reconfirm compliance.

### Step 2 — Commit 1, part A: `src/app/tempus_deck_app.rs` (boot moves out)

**2a. Module doc header.** Replace lines 1–3 with:

```rust
//! The eframe application shell: `with_state` receives the preloaded app
//! state (boot wiring lives in `main.rs`); `update` renders tabs, drains
//! deferred actions, and schedules repaint-on-tick while timers run (D5).
```

**2b. Imports.** Delete these lines (no longer used after the move):
`use super::app_state::{AppState, AppStateSources};` → becomes
`use super::app_state::AppState;`; delete `use super::boot_error::BootError;`,
`use super::data_dir;`, and change
`use crate::persistence::{StorageError, TimerRepository, TimerTransition};`
to `use crate::persistence::TimerTransition;`.

**2c. Constructor.** Replace the entire `pub fn new(...)` method (current
lines 28–46) with (exact signature — 2 params, returns `Self`, no `Result`,
no boot logic, `style::apply` stays the FIRST statement):

```rust
    /// Sole construction path: receives the app state preloaded by
    /// `main.rs` before `run_native`; applies the app-wide style once.
    pub fn with_state(
        creation_context: &eframe::CreationContext<'_>,
        app_state: AppState,
    ) -> Self {
        style::apply(&creation_context.egui_ctx);
        Self {
            app_state,
            debounce: DebounceClock::new(),
            selected_tab: Tab::Running,
        }
    }
```

**2d. Do NOT add `size_applied` yet** — it belongs to commit 2 (Step 7).
After commit 1 the struct is still `{ app_state, debounce, selected_tab }`
and `update()` is byte-identical to today.

### Step 3 — Commit 1, part B: `src/main.rs` (boot chain + error policy)

Rewrite `src/main.rs` preserving line 1 (the Task 1 attribute) and `APP_NAME`.
Exact final content for commit 1 (sizing comes in commit 2; the builder keeps
`[600.0, 400.0]` for this one commit):

```rust
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

//! Binary entry point: boots the app state (data dir, SQLite connection,
//! machine timezone) BEFORE opening the window, then runs the eframe app.
//! Boot failures propagate: the runtime prints the error to stderr and exits
//! non-zero with no window at all (release builds are GUI-only, so the
//! failure is silent there — accepted for now). Debug builds keep the console.

use std::error::Error;

use eframe::egui;

use tempusdeck::app::{
    AppState, AppStateSources, BootError, TempusDeckApp, boot_data_dir,
    DATABASE_FILE_NAME,
};
use tempusdeck::persistence::{StorageError, TimerRepository};

const APP_NAME: &str = "TempusDeck";

fn main() -> Result<(), Box<dyn Error>> {
    let app_state = boot_app_state()?;
    let native_options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title(APP_NAME)
            .with_resizable(true)
            .with_inner_size([600.0, 400.0]),
        ..eframe::NativeOptions::default()
    };
    eframe::run_native(
        APP_NAME,
        native_options,
        Box::new(|creation_context| {
            Ok(Box::new(TempusDeckApp::with_state(
                creation_context,
                app_state,
            )))
        }),
    )?;
    Ok(())
}

/// Boot chain, unchanged in order from the former `TempusDeckApp::new`:
/// data dir → database path → connection → repository → timezone → state.
/// `?` preserves the `BootError::{DataDir, Storage, Timezone}` variants.
fn boot_app_state() -> Result<AppState, BootError> {
    let data_directory = boot_data_dir()?;
    let database_path = data_directory.join(DATABASE_FILE_NAME);
    let connection =
        rusqlite::Connection::open(&database_path).map_err(StorageError::from_rusqlite)?;
    let repository = TimerRepository::new(connection)?;
    let machine_timezone = iana_time_zone::get_timezone()?;
    AppState::new(AppStateSources {
        repository,
        machine_timezone,
        database_path,
    })
}
```

Notes pinned for the implementer:
- `?` works because `BootError` and `eframe::Error` both implement
  `std::error::Error` (auto-converted into `Box<dyn Error>`).
- `app_state` is moved into the creator closure AFTER the (future) initial
  size was computed from `&app_state` — no borrow conflict.
- The `creator` closure `Ok(...)` return type is eframe's
  `Result<Box<dyn App>, ...>`; keep the shape above verbatim.

### Step 4 — Commit 1, part C: `src/app/mod.rs` (re-export the boot surface)

1. Doc header first line: append the boot re-export fact, e.g. make the
   opening read `//! egui application shell: boot wiring (`main.rs` performs
   the chain via the re-exported `boot_data_dir`/`DATABASE_FILE_NAME`), ...`
   — keep the rest of the header lines as-is.
2. Add to the private module list (alphabetical position, after `timer_card`
   is fine — but for commit 1 only the re-exports change; `mod window_sizing;`
   arrives in commit 2).
3. Extend the re-exports block to exactly:

```rust
pub use app_state::{AppState, AppStateSources};
pub use boot_error::BootError;
pub use clock::now_unix;
pub use data_dir::{boot_data_dir, DATABASE_FILE_NAME};
pub use tempus_deck_app::TempusDeckApp;
```

### Step 5 — Static self-verification + gate + cross-build → COMMIT 1

1. Line counts ≤ 200: `main.rs` ≈ 62, `tempus_deck_app.rs` ≈ 78,
   `mod.rs` ≈ 24. Report actual counts.
2. `git diff --stat` shows ONLY `src/main.rs`, `src/app/tempus_deck_app.rs`,
   `src/app/mod.rs`.
3. Container gate (alpine-vm MCP; `alpine-vm_vm_status` FIRST, then one
   command; exit code authoritative):

```
docker compose -f /multi-time-counter/docker-compose.yml run --rm rust sh scripts/dev-checks.sh
```

   Acceptance: exit 0 AND output ends `ALL CHECKS PASSED` (fmt-check, check,
   test — still 144 tests, clippy). On failure STOP, do NOT commit; report
   the failing check from `logs/checks/dev-checks-<ts>.log` (never stage `logs/`).
4. Windows release cross-build link sanity (the boot moved — verify the MinGW
   link; single command via the VM):

```
docker compose -f /multi-time-counter/docker-compose.yml run --rm -e CARGO_TARGET_X86_64_PC_WINDOWS_GNU_LINKER=x86_64-w64-mingw32-gcc rust cargo build --locked --release --target x86_64-pc-windows-gnu
```

   Acceptance: exit 0. No objdump subsystem check (Task 1 territory).
5. Commit (gitignore-compliant; no `git add .`/`-A`):
   `git add src/main.rs src/app/tempus_deck_app.rs src/app/mod.rs` →
   `git status --short` to verify nothing gitignore-matching is staged
   (unstage with `git restore --staged <path>` if needed) → commit with:

```
refactor(app): boot app state in main before run_native
```

### Step 6 — Commit 2, part A: `src/app/style.rs` (sizing constants)

Append after the existing `CARD_SPACING` constant (exact values/rationales
from R5.2 — one-line doc comment each; `CARD_SPACING` itself is NOT duplicated):

```rust
/// Fixed content/card width target for the launch window fit estimate.
pub const CARD_WIDTH_TARGET: f32 = 520.0;
/// Panel/frame horizontal allowance added to the card width target.
pub const WINDOW_HORIZONTAL_CHROME: f32 = 40.0;
/// Conservative per-card height estimate, including the History Stopped line.
pub const CARD_HEIGHT_ESTIMATE: f32 = 176.0;
/// Selector, heading/action, panel and padding vertical allowance.
pub const WINDOW_FIXED_HEIGHT: f32 = 144.0;
/// Empty-state list height allowance for the fit estimate.
pub const EMPTY_LIST_HEIGHT: f32 = 48.0;
/// Launch window width floor.
pub const MIN_WINDOW_WIDTH: f32 = 480.0;
/// Launch window height floor.
pub const MIN_WINDOW_HEIGHT: f32 = 320.0;
```

### Step 7 — Commit 2, part B: NEW `src/app/window_sizing.rs` + tests

**7a. `src/app/window_sizing.rs`** (egui-free: imports only `super::style`;
no `egui::Context`, no text measurement, no DB, no wall clock, no settings).
Declare the test module at the bottom following the project `#[path]`
pattern. Exact body:

```rust
//! egui-free window-size estimation for the launch fit-to-content rule
//! (D-F / R5.2): fits the larger of the Running and History lists, floors at
//! the minimum window, and caps by the monitor when it is known. Constants
//! live in `style.rs`; this module owns only the formula. Width never
//! depends on the timer counts. The Wave 5 vertical/horizontal switch will
//! reuse `content_size` after changing the layout.

use super::style;

/// Estimated window inner size fitting the timer list content.
/// `timer_count` and `stopped_count` drive the LARGER-list estimate;
/// `screen` caps the floored result when the monitor size is known.
pub fn content_size(
    timer_count: usize,
    stopped_count: usize,
    screen: Option<(f32, f32)>,
) -> (f32, f32) {
    let count = timer_count.max(stopped_count);
    let width = style::CARD_WIDTH_TARGET + style::WINDOW_HORIZONTAL_CHROME;
    let height = style::WINDOW_FIXED_HEIGHT + list_height(count);
    let floored = (
        width.max(style::MIN_WINDOW_WIDTH),
        height.max(style::MIN_WINDOW_HEIGHT),
    );
    clamp_to_screen(floored, screen)
}

/// Height of `count` stacked cards, or the empty-state allowance for zero.
fn list_height(count: usize) -> f32 {
    if count == 0 {
        style::EMPTY_LIST_HEIGHT
    } else {
        count as f32 * style::CARD_HEIGHT_ESTIMATE
            + (count - 1) as f32 * style::CARD_SPACING
    }
}

/// The screen cap is last and wins even on a screen smaller than the floor
/// ("never larger than the screen"); `None` applies no cap.
fn clamp_to_screen(size: (f32, f32), screen: Option<(f32, f32)>) -> (f32, f32) {
    match screen {
        Some((screen_width, screen_height)) => {
            (size.0.min(screen_width), size.1.min(screen_height))
        }
        None => size,
    }
}

#[cfg(test)]
#[path = "window_sizing_tests.rs"]
mod tests;
```

**7b. `src/app/window_sizing_tests.rs`** (egui-free; glob-import picks up
`content_size` and `style` since the test module is a descendant of
`window_sizing`). Exact tests — assertions are the spec's V30–V32 values
plus the deviation-resolved cases from §2:

```rust
use super::*;

#[test]
fn empty_content_floors_at_minimum() {
    assert_eq!(content_size(0, 0, None), (560.0, 320.0));
}

#[test]
fn single_card_exactly_meets_the_height_floor() {
    assert_eq!(content_size(1, 0, None), (560.0, 320.0));
}

#[test]
fn two_cards_exceed_the_height_floor() {
    assert_eq!(content_size(2, 0, None), (560.0, 508.0));
}

#[test]
fn larger_tab_drives_the_estimate() {
    assert_eq!(content_size(1, 3, None), (560.0, 696.0));
    assert_eq!(content_size(2, 5, None), (560.0, 1072.0));
    assert_eq!(content_size(2, 5, None), content_size(5, 0, None));
    assert_eq!(content_size(5, 2, None), content_size(5, 0, None));
}

#[test]
fn width_is_independent_of_counts() {
    assert_eq!(content_size(0, 0, None).0, 560.0);
    assert_eq!(content_size(50, 80, None).0, 560.0);
}

#[test]
fn long_list_is_capped_by_the_screen() {
    assert_eq!(
        content_size(100, 0, Some((800.0, 900.0))),
        (560.0, 900.0)
    );
}

#[test]
fn tiny_screen_wins_over_the_floor() {
    assert_eq!(
        content_size(0, 0, Some((400.0, 300.0))),
        (400.0, 300.0)
    );
}

#[test]
fn no_screen_applies_no_cap() {
    assert_eq!(content_size(100, 0, None).1, 18932.0);
}
```

Expected math (verify before running): 2 cards = `2*176 + 12 + 144 = 508`;
3 cards = `3*176 + 24 + 144 = 696`; 5 cards = `5*176 + 48 + 144 = 1072`;
100 cards = `100*176 + 99*12 + 144 = 18932` (uncapped, > floor).

### Step 8 — Commit 2, part C: `src/app/mod.rs` (declare + re-export sizing)

1. Doc header: mention the window-size estimator (one clause).
2. Add `mod window_sizing;` to the private module list (alphabetical: last).
3. Add the public re-export (R5.1's binary surface):

```rust
pub use window_sizing::content_size;
```

### Step 9 — Commit 2, part D: `src/main.rs` initial size + `tempus_deck_app.rs` first-frame clamp

**9a. `src/main.rs`.** Extend the `tempusdeck::app` import with
`content_size` (keeping the others). Replace the fixed inner size line
`.with_inner_size([600.0, 400.0])` with
`.with_inner_size(initial_window_size(&app_state))`, and add (after
`boot_app_state`):

```rust
/// Launch size from the preloaded state, without monitor info (the monitor
/// is not reliably known before the window exists; the first-frame clamp in
/// the app applies the screen cap).
fn initial_window_size(app_state: &AppState) -> [f32; 2] {
    let (width, height) = content_size(
        app_state.active_timers_newest_first().len(),
        app_state.stopped_timers().len(),
        None,
    );
    [width, height]
}
```

**9b. `src/app/tempus_deck_app.rs`.**
1. Add `use super::window_sizing;` to the imports.
2. Struct gains the field (private by default):

```rust
pub struct TempusDeckApp {
    app_state: AppState,
    debounce: DebounceClock,
    selected_tab: Tab,
    size_applied: bool,
}
```

3. `with_state`'s `Self { .. }` gains `size_applied: false` (last field).
4. Add the two helpers inside the existing `impl TempusDeckApp` block
   (exact code; the guard fires before panel rendering on the first frame
   only, so the window is never re-fitted after user resizes — V34; the
   unguarded helper is the Wave 5 layout-switch hook):

```rust
    /// Launch-only one-shot guard: the fit runs exactly once, on the first
    /// `update`, before any panel rendering. Later frames, tab switches and
    /// actions never auto-resize, so user resizes are never fought.
    fn apply_initial_window_size_once(&mut self, ctx: &egui::Context) {
        if self.size_applied {
            return;
        }
        self.size_applied = true;
        self.fit_window_to_content(ctx);
    }

    /// Reusable fit-to-content resize (the Wave 5 hook): caps the content
    /// estimate by the monitor size when known and issues exactly one
    /// `InnerSize` command. A missing monitor size sends the uncapped
    /// estimate once; it is never polled or retried.
    fn fit_window_to_content(&self, ctx: &egui::Context) {
        let monitor_size = ctx.input(|input| input.viewport().monitor_size);
        let screen = monitor_size.map(|size| (size.x, size.y));
        let (width, height) = window_sizing::content_size(
            self.app_state.active_timers_newest_first().len(),
            self.app_state.stopped_timers().len(),
            screen,
        );
        ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(
            egui::Vec2::new(width, height),
        ));
    }
```

5. `update()` — insert exactly ONE line as the first statement, before the
   `let mut actions` line; everything else stays byte-identical (drain order
   and repaint gating untouched):

```rust
        self.apply_initial_window_size_once(ctx);
```

### Step 10 — Static self-verification + gate + cross-build → COMMIT 2

1. Line counts ≤ 200: `window_sizing.rs` ≈ 55, `window_sizing_tests.rs`
   ≈ 65, `style.rs` ≈ 85, `main.rs` ≈ 78, `tempus_deck_app.rs` ≈ 115,
   `mod.rs` ≈ 27. Report actual counts.
2. Confirm imports check out: `window_sizing_tests.rs` uses `super::*` only;
   `tempus_deck_app.rs` has no leftover unused imports (clippy is
   `-D warnings`).
3. Container gate (same command as Step 5.3; `vm_status` first). Acceptance:
   exit 0 AND `ALL CHECKS PASSED`; tests now 144 + 8 = 152. STOP on failure.
4. Windows release cross-build (same command as Step 5.4). Acceptance: exit 0.
5. Commit: `git add src/app/style.rs src/app/window_sizing.rs
   src/app/window_sizing_tests.rs src/app/mod.rs src/main.rs
   src/app/tempus_deck_app.rs` → verify staged set with `git status --short`
   (never stage `logs/`, `.playwright-mcp/`, spec revision, other plan
   files) → commit with:

```
feat(app): fit window to timer list content on launch
```

### Step 11 — Completion signal

Report to the caller, explicitly:
- What was done: boot chain moved into `main.rs::boot_app_state` before
  `run_native` (errors propagate → stderr + non-zero exit, no window);
  sole constructor `TempusDeckApp::with_state` (`new` removed;
  `style::apply` still first statement); egui-free `window_sizing.rs` +
  `style.rs` constants (values as pinned in R5.2); builder inner size from
  `content_size(..., None)`; first-frame one-shot clamp via
  `viewport().monitor_size` + `ViewportCommand::InnerSize(Vec2)`; Wave 5
  hook `fit_window_to_content` left unguarded; gate `ALL CHECKS PASSED`
  (exit 0, 152 tests) before each commit; both cross-builds exit 0; two
  commits on `feat/wave2-ui-polish`.
- What was NOT done: no layout switch, no size-retention setting, no Q1
  change, no card/tab/AppState edits, no docs/spec updates (Task 6), no TODO
  `[DONE]` mark (step 4.6), no push (step 5), no Cargo.toml/lock change.
- The actual line counts of the six touched/new files.

## 6. Review Points for 4.3 (informational — separate sub-agent steps)

- Commit 1 diff = exactly the three files; commit 2 diff = exactly the six
  files; no commented-out code, no `#[allow]` attributes anywhere.
- R5.1 conformance: single construction path (`with_state`), `new` gone
  (including no cfg-test alias), `boot_app_state` order and `BootError`
  variants preserved, `Result<(), Box<dyn Error>>` main signature.
- R5.2 conformance: constants live in `style.rs` with the exact pinned
  values; formula order = width fixed, larger-list height, floor, then
  screen cap LAST; `window_sizing.rs` imports no egui types.
- R5.3 conformance: monitor read via `input.viewport().monitor_size` (never
  `screen_rect`/`inner_rect`); command is `InnerSize(Vec2::new(w, h))`;
  `size_applied` one-shot; initial builder size = `content_size(..., None)`;
  title + `with_resizable(true)` retained; `[600.0, 400.0]` removed.
- Invariants: `update` drain order and repaint gating byte-identical besides
  the inserted first line; `style::apply` once in `with_state`; debounce and
  `AppState` untouched; V29–V35 are the 4.5a evidence items (V30–V32 are the
  unit-test assertions exactly as written in Step 7b).

## 7. Risk Notes

- Numeric trap: with the pinned constants, 1 active card estimates exactly
  the height floor (176 + 144 = 320) — this is correct per R5.2; do not
  "fix" constants or tests to force `>`.
- Borrow discipline: set `size_applied = true` BEFORE calling
  `fit_window_to_content` (sequential borrows); never call the fit from
  inside a closure holding `&mut self`.
- The command size sent on the first frame may briefly differ from the
  builder size (monitor cap applies only once the monitor is known); egui
  applies the command after the frame — expected, no repaint added.
- If the branch, either gate, or either cross-build fails: pause and report
  per Critical Workflow error handling; do NOT retry with variations, do NOT
  commit partial work, do NOT amend a failed commit.
