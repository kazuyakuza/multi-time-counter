# Front-end Technical Spec — Wave 2: egui App Shell & Tabs (4.1a)

> Source TODO: `.agent/todos/20261209/20261209-todo-4-wave2-app-shell-tabs.md`
> Global plan: `.kilo/plans/20261209-wave2-app-shell-tabs.md` (decisions D1–D12 are
> FIXED inputs — this spec details them for implementation, it does not re-decide).
> Covers Wave 2 UI Tasks 1–4 only. Produced BEFORE implementation; this file is the
> baseline the 4.5a front-end verification report will diff against.

## 0. Scope & Out-of-Scope

**In scope (Wave 2):** window shell, three-tab skeleton, create-timer flow, single
timer card, action buttons + debounce, live ticking readout, data-dir boot,
timezone reading at boot.

**Out-of-scope (marked explicitly; later waves implement them):**

| Feature | Wave |
|---|---|
| Info window (second window, name/comment editing, pause/resume event list) | Wave 3 |
| Backdating input (initial time before start) — creation always uses offset 0 | Wave 3 |
| Settings tab content (segment visibility, layout, exit behavior, hourly-rate mode defaults) | Wave 5 |
| Vertical/horizontal layout switching — module structure only prepares for it | Wave 5 |
| Exit-confirm dialog, crash-checkpoint restore prompt | Wave 4 |
| History search/filter/deletion | Future |
| Hourly-rate UI on cards (rate display next to start ISO + live total) | Later wave (rate is `None` at Wave 2 creation) |
| Name/comment editing UI (Wave 2 card name is display-only) | Wave 3 |

## 1. Window Shell Spec (Task 1; D1 + D2 + D3 + D4)

### 1.1 Native window

- Single window. `main.rs` keeps `eframe::run_native("TempusDeck", native_options, …)`
  with the app identifier string exactly `"TempusDeck"`.
- `NativeOptions.viewport` = `egui::ViewportBuilder::default().with_title("TempusDeck")`
  (title bar text `"TempusDeck"`). `resizable(true)` explicitly set on the builder
  (it is egui's default, but the spec requires it be visible/explicit so Wave 5
  resize behavior is guaranteed).
- Inner size may keep the Wave 0 value `[600.0, 400.0]`; no minimum/maximum size
  constraints are required in Wave 2.
- The Wave 0 placeholder content ("Placeholder - full app shell arrives in Wave 2.")
  is removed. Wave 0's inline `TempusDeckApp` struct in `main.rs` is deleted and
  replaced by the `app/` module (D1).

### 1.2 Module structure (D1 + D2, fixed)

```
src/app/
  mod.rs               module decls + pub use re-exports
  tempus_deck_app.rs   TempusDeckApp (impl eframe::App): owns AppState; update() renders tabs
  app_state.rs         AppState: StoredTimer lists, repos, data-dir path; egui-free
  tabs.rs              tab dispatch (Running | History | Settings)
  timer_card.rs        one timer card rendering (name, elapsed, start ISO, buttons)
  debounce.rs          DebounceClock: per (timer id, action) Instant gate
  clock.rs             now_unix(): SystemTime::now() -> UnixSeconds (sole system-clock call site)
  data_dir.rs          resolve_data_dir() -> PathBuf (pure, injected env base)
```

- `lib.rs` adds `pub mod app;` next to the existing three modules.
- `main.rs` becomes thin: builds `NativeOptions`, opens the app, calls
  `TempusDeckApp::new(cc)`; `TempusDeckApp::new` resolves the data dir, opens the
  SQLite `Connection`, applies schema via `TimerRepository::new` (which calls
  `prepare_connection`), builds `AppState`.
- **Data-dir rule (D3):** on Windows read `std::env::var("APPDATA")` →
  `%APPDATA%\TempusDeck\tempusdeck.sqlite3`; non-Windows (container tests)
  falls back to the current directory. `resolve_data_dir()` must be pure/testable:
  accept the env value as a parameter (injected base), no direct `env::var` inside
  the tested function body. `data_dir.rs` creates the `TempusDeck` directory if
  missing before `Connection::open` (std `fs::create_dir_all`).
- **Timezone rule (D4):** `Cargo.toml` gains `iana-time-zone = "0.1"`;
  `TempusDeckApp::new` (or `clock.rs`-adjacent helper) calls
  `iana_time_zone::get_timezone()` once at boot to obtain the machine IANA tz
  name, stored in `AppState`; that string is passed to every
  `TimerStartRequest::timezone`. `Cargo.lock` must be regenerated/committed for
  the `--locked` gate.

### 1.3 App-state vs UI split (D2 + D11)

- `app_state.rs` and `debounce.rs` are **egui-free** plain Rust with inline
  `#[cfg(test)]` tests (in-memory SQLite, mirroring `persistence/tests/fixtures.rs`
  patterns). They carry the logic; egui files stay thin renderers.
- `tempus_deck_app.rs`, `tabs.rs`, `timer_card.rs` contain only immediate-mode
  rendering + delegation into `AppState`; no domain or persistence logic in them.
- Every `src/` file ≤ 200 lines (max-lines rule).

## 2. Tab Spec (Task 2; D8 + D9)

- `tabs.rs` defines an enum `Running | History | Settings` with a top-level
  tab selector rendered above the tab content (egui `ui.selectable_label` or
  equivalent row of three labels — implementer may use either, content rules below
  are normative, not the widget choice).
- Default selected tab at boot: **Running**.
- **Running tab** content: timers whose state is `Running` or `Paused`, loaded via
  `AppState` from `TimerRepository::list_by_state(TimerState::Running)` and
  `list_by_state(TimerState::Paused)`, merged into one list (running timers
  first, then paused — deterministic order; within each group, ascending `id`).
  Each non-stopped timer renders a timer card (§3).
- **History tab** content: stopped timers via
  `list_by_state(TimerState::Stopped)`, ascending `id`; cards are **read-only**:
  name, stop ISO date/time (`format_iso_utc(stopped_at)`), final elapsed
  (`format_hhmmss(elapsed_seconds(timer, now), all_visible)` — for stopped timers
  `elapsed_seconds` ignores `now` per Wave 1). **No action buttons** on history
  cards in Wave 2 (D8). Name/comment editing is Wave 3.
- **Settings tab** content: empty placeholder panel with the tab label only (D9) —
  a heading/label reading "Settings" and no controls.
- The tab switch does not itself reload the DB; reload happens on state-changing
  actions (§4) and once at boot. (Immediate mode re-reads the in-memory
  `AppState` lists every frame.)

## 3. Timer Card Spec (Task 3; D5 + D6 + D7)

### 3.1 Card layout (one card per timer, vertical stack inside the tab)

Card shows, top to bottom:

1. **Name**: `Timer::display_name()` — returns the user name, or the default
   ISO date/time string rendered from `created_at` when unset. Wave 2 cards
   render this value as plain text (no editing field — editing is Wave 3).
2. **Live elapsed readout**: `format_hhmmss(elapsed_seconds(timer, now_unix()),
   SegmentVisibility::all_visible())` — always full `HH:MM:SS` in Wave 2
   (segment hiding is a settings feature, Wave 5). `elapsed_seconds` errors are
   not expected for consistent data; if `Err`, the card renders `"--:--:--"`
   instead of panicking (defensive display fallback; the state is logged via
   nothing — no logging dependency in Wave 2).
3. **Start ISO date/time**: `format_iso_utc(timer.started_at())` — **always
   visible while the timer is running or paused** (brief requirement). Wave 2
   also shows it on stopped cards is NOT required (history shows the stop ISO
   instead; showing start ISO there is allowed but not required).
4. **Action buttons row**: only state-valid actions (§3.2). No Start button ever
   exists on a card (creation IS start; creation lives in the tab, §4).

### 3.2 State-valid buttons (D7)

| State | Buttons shown |
|---|---|
| `Running` | Pause, Stop |
| `Paused` | Resume, Stop |
| `Stopped` | none (Wave 2) |

Button press → `AppState::apply(action, id, now)` (§4) — cards never touch
`TimerRepository` or `Connection` directly (boundary rule; D7).

### 3.3 Debounce (D7 + brief "disabled a few milliseconds after use")

- `app/debounce.rs` holds `DebounceClock` keyed by `(timer_id: i64, action:
  TimerAction)`. API: `allow(id, action) -> bool` and `mark_used(id, action)`.
- Constant `BUTTON_DEBOUNCE_MS: u64 = 300` (frozen in `debounce.rs`; 300ms chosen
  over "a few ms" to actually stop double-clicks — plan decision D7).
- Flow: before rendering each state-valid button enabled, the card asks
  `allow(id, action)`; if `false` the button is rendered disabled. On a click
  that is accepted, the card calls `mark_used(id, action)` **and**
  `AppState::apply(...)` — order: check `allow` → if clicked, `mark_used` then
  `apply`. The gate remains disabled for 300ms wall-clock from `mark_used`.
- `DebounceClock` uses `std::time::Instant` internally and is egui-free and
  unit-testable (inject/construct instants in tests).

## 4. Interaction Spec — "New timer" (Task 3; D6 + D7)

- The **Running tab** (and only there) renders a **"New timer"** button.
- Click → `AppState::create_timer(name, now, timezone)` with
  `name = None` (no name input exists in Wave 2 — info window brings editing in
  Wave 3) → domain `Timer::start(TimerStartRequest { name: None, comment: None,
  timezone: <machine tz from boot>, hourly_rate: None, initial_offset:
  InitialOffset::zero() }, now)` → `TimerRepository::save(&timer)` → reload lists
  into `AppState` (`reload_from_db()`).
- Creation IS start: the new timer goes directly into `Running`; its stored start
  date is the creation moment (offset 0, no backdating UI in Wave 2).
- Default name = ISO date/time string rendered from start time
  (`time::format_iso_utc`) — this is what `Timer::display_name()` already
  produces for `name: None`; the card simply renders `display_name()`.
- Persistence goes **only** through `TimerRepository` (`save` for creation,
  `apply_transition` for pause/resume/stop). **No direct DB writes from UI code**:
  cards and tabs never reference `Connection`; `AppState` is the single owner of
  repositories.
- `AppState::apply(action, id, now)` → `TimerRepository::apply_transition(
  TimerTransition { timer_id: id, action, at: now })` → `reload_from_db()`.
  Domain errors (`InvalidTransition`, `EventOutOfOrder`) surface as a no-op +
  list reload (defensive; state-valid buttons make them unreachable in normal
  flow).
- `now` for every action/creation comes from `clock.rs::now_unix()` (sole
  `SystemTime::now()` call site), keeping timestamps caller-supplied like the
  domain and persistence layers require.

## 5. Live Ticking Spec (Task 4; D5)

- Immediate mode: each frame, the Running tab computes
  `elapsed_seconds(timer, now_unix())` per running timer and renders it; no
  timers/caching of rendered strings.
- Repaint cadence: while **any** timer is in `Running` state,
  `ctx.request_repaint_after(Duration::from_millis(250))` is called in
  `TempusDeckApp::update` (repaint-on-tick). When no timer is running (only
  paused/stopped, or empty), **no repaint is requested** — the UI is static until
  user interaction.
- Paused timers render their frozen value: `elapsed_seconds` already freezes at
  the last event for `Paused` (Wave 1 `reference_end`), so no special-case code
  is needed — but paused timers must NOT trigger repaint demand.
- Stopped (History) cards render a fixed value computed the same way
  (`elapsed_seconds` ignores `now` for stopped timers).
- A negative elapsed can only appear from data corruption; `format_hhmmss`
  handles it with a `-` prefix (Wave 1 behavior, reused as-is).

## 6. Visual / Styling Baseline (Wave 2)

- **Default egui styling. No custom theme, no custom fonts, no dark/light
  override.** egui 0.31 default (dark) styling is accepted as-is.
- Minimal layout conventions only:
  - Cards visually separated: each card in its own `egui::Frame`/group (or
    equivalent separator + spacing) so adjacent cards are distinguishable.
  - Readable spacing: standard egui spacing; one blank line/`ui.add_space`
    between cards; button row grouped after the readout.
  - Readout text uses egui's monospace-ish default; **no** custom text size
    tuning required (a slightly larger text style for the HH:MM:SS readout is
    permitted but optional and must stay trivial).
- No icons, no colors beyond egui defaults (e.g., no custom red Stop button).
- This section is intentionally minimal: Wave 2 is function-first; polish is not
  part of acceptance.

## 7. Verification Checklist (baseline for the 4.5a report)

Each item is a concrete check the 4.5a verification will diff against:

1. **V1 Window**: app boots a single native window titled "TempusDeck";
   `main.rs` uses `ViewportBuilder::with_title("TempusDeck")` +
   `.resizable(true)`; the Wave 0 placeholder text is gone.
2. **V2 Modules**: `src/app/` contains exactly the 8 files from §1.2 (mod,
   tempus_deck_app, app_state, tabs, timer_card, debounce, clock, data_dir);
   `lib.rs` declares `pub mod app`; no file exceeds 200 lines.
3. **V3 Data dir (Windows)**: DB lives at `%APPDATA%\TempusDeck\tempusdeck.sqlite3`;
   `resolve_data_dir()` is pure (env value injected) and the `TempusDeck`
   directory is created if missing.
4. **V4 Timezone**: `Cargo.toml` contains `iana-time-zone`; machine tz name read
   once at boot and passed into every `TimerStartRequest` (new timers only;
   existing timers keep their stored tz).
5. **V5 Tabs**: exactly three top-level tabs labeled Running, History, Settings;
   Running selected by default.
6. **V6 Running tab**: lists running + paused timers (merged, running first, then
   ascending id); each renders a card.
7. **V7 History tab**: lists stopped timers only; cards show name, stop ISO,
   final elapsed; **zero action buttons**.
8. **V8 Settings tab**: empty placeholder with a "Settings" label only.
9. **V9 New timer**: button on Running tab; creates a timer via
   `Timer::start` with `name: None, comment: None, hourly_rate: None,
   initial_offset: InitialOffset::zero()`; timer is immediately `Running`; row +
   Started event persisted via `TimerRepository::save`; list reloads.
10. **V10 Default name**: a timer created without a name displays the ISO
    date/time of its start (from `Timer::display_name()`).
11. **V11 Card content (running/paused)**: name, live HH:MM:SS
    (`SegmentVisibility::all_visible()`), start ISO visible at all times while
    running/paused.
12. **V12 Buttons per state**: Running shows exactly Pause + Stop; Paused shows
    exactly Resume + Stop; Stopped shows none.
13. **V13 Debounce**: `BUTTON_DEBOUNCE_MS = 300` constant in `debounce.rs`;
    gate keyed by (timer id, action); after a click the button is disabled for
    300ms; `DebounceClock` has unit tests and no egui dependency.
14. **V14 No direct DB writes**: no `Connection`/SQL references in `tabs.rs`,
    `timer_card.rs`, `tempus_deck_app.rs` rendering paths; all writes flow
    through `AppState` → `TimerRepository`.
15. **V15 Live tick**: readout of a running timer advances while the app is idle
    (no mouse input), driven by `request_repaint_after(250ms)` only when at least
    one timer is Running.
16. **V16 Paused frozen**: a paused timer's readout does not change while the app
    idles; no repaint requested when only paused/stopped timers exist.
17. **V17 egui-free logic**: `app_state.rs` and `debounce.rs` import no egui
    items and carry inline `#[cfg(test)]` tests (app_state uses in-memory
    SQLite); egui render files contain no domain/persistence logic.
18. **V18 Gate**: `docker compose -f /multi-time-counter/docker-compose.yml run
    --rm rust sh scripts/dev-checks.sh` exits 0 (`ALL CHECKS PASSED`) after each
    implementation task.
19. **V19 Styling**: default egui theme (no theme overrides in code); cards
    visually separated; no custom fonts/colors.

## 8. Contracts (exact Wave 1 API surface used)

- `domain`: `Timer::start(TimerStartRequest, UnixSeconds) -> Result<Timer,
  DomainError>`, `Timer::display_name() -> String`, `Timer::state()`,
  `Timer::started_at()`, `Timer::stopped_at()`,
  `timer.pause/resume/stop(UnixSeconds)` (via `apply_transition`),
  `elapsed_seconds(&Timer, UnixSeconds) -> Result<i64, DomainError>`,
  `TimerState::{Running, Paused, Stopped}`, `TimerAction::{Pause, Resume, Stop}`,
  `TimerState::after_action`, `InitialOffset::zero()`, `UnixSeconds`.
- `time`: `format_hhmmss(i64, SegmentVisibility) -> String`,
  `format_iso_utc(UnixSeconds) -> String`,
  `SegmentVisibility::all_visible()`.
- `persistence`: `TimerRepository::new(Connection)`, `save(&Timer) -> i64`,
  `list_by_state(TimerState) -> Vec<StoredTimer>`,
  `apply_transition(TimerTransition { timer_id, action, at })`,
  `StoredTimer::{id(), timer()}`.
- New Wave 2 deps: `iana-time-zone = "0.1"` only (eframe/egui 0.31.1, rusqlite
  0.37.0 already pinned — no upgrades).

## 9. Responsive / a11y / performance notes (Wave 2 level)

- **Responsive**: window resizable; tab content flows vertically and stretches
  with the window; no fixed pixel layout. True adaptive layout (vertical vs
  horizontal lists) is Wave 5.
- **A11y**: egui renders native widgets with OS text scaling; Wave 2 accepts
  egui defaults (no custom contrast work). Button labels are full words
  ("Pause", "Resume", "Stop", "New timer") — no icons-only controls.
- **Performance**: single-threaded immediate mode; per-frame cost is O(timers)
  elapsed computations (integer math); DB reads happen only on boot and after
  state changes (`reload_from_db`), not per frame; repaint at most ~4 Hz while
  timers run, none otherwise.
