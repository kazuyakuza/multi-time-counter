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

---

# Wave 2 Follow-up Revision — UI Polish & Fixes (4.1a, 2026-12-10)

> Source TODO: `.agent/todos/20261210/20261210-todo-1-wave2-ui-polish.md`.
> Global plan: `.kilo/plans/20261210-wave2-ui-polish.md`; decisions D-A through
> D-I are fixed inputs. This revision details Tasks 1–5 and records Task 6's
> documentation/verification obligations. Framework versions remain eframe/egui
> **0.31.1**, Rust edition 2021, application version 0.1.0.

## R0. Normative precedence and preserved behavior

This section is an append-only revision, not a replacement history. It supersedes
only the conflicting parts of baseline §§1.1, 1.2, 2, 3.1 and 6, plus V1's fixed
size allowance, V2's exact module inventory, V6's grouped order, V7's single
History timestamp, and V19's prohibition on text-style overrides. In particular:

- Running order is now the single id-descending list in R3, not running-then-paused.
- History now requires both timestamps in R4.
- Text sizing is now the pinned style policy in R2; default egui colors, theme and
  bundled fonts remain mandatory.
- Initial window size and boot ownership are now R5, not `[600.0, 400.0]` with boot
  inside `TempusDeckApp::new`.

All unmodified V1–V19 requirements remain normative. Window title/resizability,
three tabs, state-valid buttons, 300 ms debounce, post-render `TabAction` drain,
running-only 250 ms repaint scheduling, in-memory frame reads, ScrollArea
boundaries, empty-state texts, and defensive error reloads MUST NOT change. Q1
(paused-only stale-frame risk) remains open; this revision neither fixes it nor
permits a repaint-semantics change.

## R1. Task 1 — console-free release launch (D-A)

- Add this exact crate attribute at the top of `src/main.rs`:

  ```rust
  #![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
  ```

- **Release policy:** `tempusdeck.exe` built without `debug_assertions` uses the
  Windows GUI subsystem. Double-clicking it opens only the TempusDeck GUI; no
  console/cmd window is created alongside it.
- **Debug/test policy:** debug builds retain the console subsystem for `cargo run`
  diagnostics. Tests are not migrated to a separate entry point and no logging or
  console-window management API is introduced.
- No other subsystem attribute or platform-specific launcher is added. The Windows
  release cross-build must continue to link with the existing MinGW toolchain.

## R2. Task 2 — app-wide readability and card hierarchy (D-B + D-C)

### R2.1 `src/app/style.rs` contract

Create `src/app/style.rs` as the single owner of visual/sizing constants and expose
one `pub fn apply(ctx: &egui::Context)` entry point. Declare `mod style;` in
`src/app/mod.rs` (private; internal consumers use `super::style`). Do not re-export
it with `pub use style;`: re-exporting a private module by the same name is invalid
Rust (E0255/E0365), and private visibility follows the prefer-private rule. Task 2
calls `apply` once from the existing app constructor; Task 5 moves that same one-time
call into the final `with_state` constructor defined in R5. It is not called per frame.

The exact egui 0.31.1 API is
`Context::style_mut(&self, mutate_style: impl FnOnce(&mut Style))`; mutate the
existing `style.text_styles: BTreeMap<TextStyle, FontId>` with `insert`. Do not
replace the whole map, install `FontDefinitions`, or change visuals/colors/theme.
The pinned call shape is:

```rust
ctx.style_mut(|style| {
    style.text_styles.insert(
        egui::TextStyle::Body,
        egui::FontId::proportional(BODY_TEXT_SIZE),
    );
    style.text_styles.insert(
        egui::TextStyle::Heading,
        egui::FontId::proportional(HEADING_TEXT_SIZE),
    );
    style.text_styles.insert(
        egui::TextStyle::Button,
        egui::FontId::proportional(BUTTON_TEXT_SIZE),
    );
    style.text_styles.insert(
        egui::TextStyle::Small,
        egui::FontId::proportional(SMALL_TEXT_SIZE),
    );
    style.text_styles.insert(
        egui::TextStyle::Monospace,
        egui::FontId::monospace(MONOSPACE_TEXT_SIZE),
    );
});
```

Exact text constants (px values expressed in egui logical points):

| Constant | Value | Use |
|---|---:|---|
| `BODY_TEXT_SIZE` | `18.0` | ISO timestamps, empty states, ordinary labels |
| `HEADING_TEXT_SIZE` | `24.0` | tab headings and strong timer names |
| `BUTTON_TEXT_SIZE` | `16.0` | tertiary action and tab buttons |
| `SMALL_TEXT_SIZE` | `14.0` | egui small-text consumers |
| `MONOSPACE_TEXT_SIZE` | `18.0` | app-wide built-in monospace text style |
| `ELAPSED_TEXT_SIZE` | `32.0` | per-card dominant elapsed override only |

Regular text keeps egui's built-in Proportional family; monospace uses egui's
built-in Monospace family. There are no custom font files or new dependencies.

### R2.2 Timer-card composition and spacing

`TimerCard::show` remains one `egui::Frame::group(ui.style())` per timer. Its
top-to-bottom structure is exactly:

1. **Name (secondary, emphatic):** render `display_name()` with
   `ui.add(egui::Label::new(egui::RichText::new(name).heading().strong()))`.
   Immediately follow it with `ui.separator()` on every Running, Paused and
   History card. The name remains display-only.
2. **Elapsed (primary):** render the existing `HH:MM:SS` string with
   `ui.label(egui::RichText::new(self.elapsed_text()).monospace().size(
   style::ELAPSED_TEXT_SIZE))`. Thus it is 32 px monospaced and visually dominant
   over the 24 px name and 18 px body text. The existing live/frozen calculation
   and `"--:--:--"` error fallback are unchanged.
3. Add `ui.add_space(style::CARD_SECTION_SPACING)`, then the Body-size ISO line(s)
   from R4. Running/Paused show `Started:`; Stopped shows `Started:` then
   `Stopped:`. Do not use Small or Monospace for these lines.
4. Add another `ui.add_space(style::CARD_SECTION_SPACING)`, then the existing
   horizontal state-valid button row. Buttons retain their labels, enabled/
   debounce behavior and queued actions; only the app-wide 16 px Button text
   style changes. Stopped cards still have no action buttons.
5. After the frame, retain inter-card separation with
   `ui.add_space(style::CARD_SPACING)`.

Additional exact layout constants in `style.rs` are
`CARD_SECTION_SPACING = 8.0` and `CARD_SPACING = 12.0`. The old private 8 px
`CARD_SPACING` in `timer_card.rs` is removed in favor of the shared constant. No
custom colors, icons, fixed card widths, card-specific theme, or button behavior
are introduced. If the 200-line limit requires the D-H-sanctioned
`card_layout.rs` split, rendering behavior and this order must remain identical.

## R3. Task 3 — single stable Running list, newest first (D-D)

### R3.1 AppState storage and contract

- Add an owned `active_timers_newest_first: Vec<StoredTimer>` field to `AppState`.
  Keep the existing running/paused/stopped vectors: running still drives
  `has_running_timers`, stopped still drives History, and existing tests/contracts
  remain valid. `StoredTimer` is already `Clone`, so building the merged view does
  not require persistence changes.
- `reload_from_db()` performs the same three repository reads, then builds the
  active vector by cloning/chaining the running and paused vectors and sorting the
  result by `StoredTimer::id()` **descending**. This is the only merge/sort site;
  it runs at boot and on the existing reloads, never in `update`, `tabs.rs`, or per
  frame.
- Add `pub fn active_timers_newest_first(&self) -> &[StoredTimer]`. Ordering depends
  only on persisted creation id, never on current state or timestamp. Therefore a
  pause/resume reload preserves every active card's relative position, a newly
  created timer appears first, and a stopped id disappears from this vector.
- History keeps its existing ascending-id persistence order; Task 3 does not
  introduce a History reorder.

### R3.2 Running tab renderer

- Replace both `render_cards(...running_timers())` and
  `render_cards(...paused_timers())` calls with one iteration over
  `active_timers_newest_first()`. There are no state groups, headings, or separate
  running/paused sections.
- `has_active_timers`/empty-state evaluation reads the merged slice. The exact
  empty text remains `"No active timers."`; selector, heading, New timer button,
  and vertical ScrollArea placement remain as baseline.
- Pause/Resume changes only the card's frozen/active readout and valid buttons.
  Stop keeps the existing deferred transition and reload; after the next rendered
  frame the stopped card is absent from Running and present in History. No action
  triggers a sort in the renderer.

Required egui-free unit coverage uses mixed running/paused ids and proves:
id-descending merge, unchanged id sequence after Pause, unchanged id sequence
after Resume, and an empty merged slice when no active timers exist.

## R4. Task 4 — History shows both ISO dates (D-E)

- Replace the state-exclusive timestamp renderer with an unconditional first line
  `Started: <format_iso_utc(timer.started_at())>` for every card state.
- For `TimerState::Stopped` only, render a second line immediately below it:
  `Stopped: <format_iso_utc(stopped_at)>`, preserving the existing `"-"` fallback
  when `stopped_at()` is `None`. The exact labels/capitalization remain `Started:`
  and `Stopped:`.
- Both lines use the 18 px Body style. History cards retain name, dominant final
  elapsed, read-only content and zero action buttons. No domain, event, SQLite, or
  timezone model changes are permitted.

## R5. Task 5 — fit-to-content window on every launch (D-F)

### R5.1 Preload boot before `run_native`

Final construction has one path; do not retain a parallel booting constructor:

- `main.rs` contains a small `boot_app_state() -> Result<AppState, BootError>`
  helper that performs, in order, `boot_data_dir()` → database path →
  `rusqlite::Connection::open` (mapped through `StorageError::from_rusqlite`) →
  `TimerRepository::new` → `iana_time_zone::get_timezone()` →
  `AppState::new(AppStateSources { .. })`. Its `?` conversions therefore preserve
  the existing `BootError::{DataDir, Storage, Timezone}` variants. `main` calls
  this helper and completes all boot work **before** computing `NativeOptions`
  and calling `eframe::run_native`.
- `main.rs` returns `Result<(), Box<dyn std::error::Error>>` so `BootError` and
  `eframe::Error` propagate with `?`; no new boot-error UI or logging dependency
  is added.
- Add `TempusDeckApp::with_state(cc, app_state) -> Self`. It applies R2 style once,
  creates the debounce clock, selects `Tab::Running`, and initializes
  `size_applied: false`. Remove `TempusDeckApp::new`; do not keep it as a test-only
  alternate production path. The `run_native` creator closure moves the preloaded
  state and returns `Ok(Box::new(TempusDeckApp::with_state(cc, app_state)))`.
- `app/mod.rs` publicly re-exports only the boot/sizing surface needed by the
  binary: `boot_data_dir`, `DATABASE_FILE_NAME`, and `content_size`, in addition to
  existing app/state exports. Repository and timezone behavior remain unchanged.

### R5.2 Pure content-size estimator and exact metrics

Create egui-free `src/app/window_sizing.rs` with this fixed D-F signature (the
three-argument signature is an explicit plan exception to the general max-args
rule):

```rust
pub fn content_size(
    timer_count: usize,
    stopped_count: usize,
    screen: Option<(f32, f32)>,
) -> (f32, f32)
```

`timer_count` is `active_timers_newest_first().len()` and `stopped_count` is
`stopped_timers().len()`. The estimate fits the larger of the Running and History
lists (`max(timer_count, stopped_count)`), so tab switching never needs a resize.
It does not sum both lists.

The following named constants live with the other visual metrics in `style.rs`;
`window_sizing.rs` imports their numeric values but exposes no egui types:

| Constant | Value | Meaning |
|---|---:|---|
| `CARD_WIDTH_TARGET` | `520.0` | fixed content/card width target |
| `WINDOW_HORIZONTAL_CHROME` | `40.0` | panel/frame horizontal allowance |
| `CARD_HEIGHT_ESTIMATE` | `176.0` | conservative hierarchy card height, including History dates |
| `CARD_SPACING` | `12.0` | gap between cards (same value as R2) |
| `WINDOW_FIXED_HEIGHT` | `144.0` | selector, heading/action, panel and padding allowance |
| `EMPTY_LIST_HEIGHT` | `48.0` | empty-state list allowance |
| `MIN_WINDOW_WIDTH` | `480.0` | launch width floor |
| `MIN_WINDOW_HEIGHT` | `320.0` | launch height floor |

The pure formula is normative:

1. `content_width = CARD_WIDTH_TARGET + WINDOW_HORIZONTAL_CHROME` = **560.0**.
2. For `count = max(timer_count, stopped_count)`, a nonzero list estimate is
   `count * CARD_HEIGHT_ESTIMATE + (count - 1) * CARD_SPACING`; zero uses
   `EMPTY_LIST_HEIGHT`.
3. Add `WINDOW_FIXED_HEIGHT` to the list estimate.
4. Floor independently at `(MIN_WINDOW_WIDTH, MIN_WINDOW_HEIGHT)`.
5. If `screen = Some((screen_width, screen_height))`, cap the floored result with
   `(min(width, screen_width), min(height, screen_height))`. The screen cap is
   last and wins even on a screen smaller than the floor, preserving “never
   larger than the screen.” `None` applies no cap.

Width is independent of timer counts. No text measurement, database access,
`egui::Context`, wall clock, or persistent setting enters this function.

### R5.3 Native builder and one-time first-frame clamp

- Before `run_native`, main evaluates `content_size(active_count, stopped_count,
  None)` and supplies the returned tuple to the existing
  `ViewportBuilder::with_inner_size([width, height])`. Keep
  `.with_title("TempusDeck")` and `.with_resizable(true)`; remove the fixed
  `[600.0, 400.0]`. No manual-size persistence is read.
- `TempusDeckApp` owns `size_applied: bool`. At the start of its first `update`,
  before panel rendering, call a dedicated `apply_initial_window_size_once`
  helper. When the flag is false, it sets the flag true and calls a separate
  reusable `fit_window_to_content(&self, ctx)` helper exactly once. Later frames,
  tab switches, creation, pause/resume and stop do not auto-resize in this wave.
- `fit_window_to_content` reads monitor resolution with the exact 0.31.1 API:

  ```rust
  let monitor_size = ctx.input(|input| input.viewport().monitor_size);
  ```

  `InputState::viewport()` returns `&ViewportInfo` and
  `ViewportInfo::monitor_size` is `Option<Vec2>` in egui logical points. Convert
  `Some(size)` to `Some((size.x, size.y))`; do not substitute `screen_rect()` or
  `inner_rect`, which describe the current viewport rather than the monitor.
- Recompute `content_size` with the current active/stopped counts and that screen
  option, then issue exactly one command per helper invocation:

  ```rust
  ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(
      egui::Vec2::new(width, height),
  ));
  ```

  `ViewportCommand::InnerSize` takes `Vec2`, not `(w, h)` or two scalar arguments.
  Both builder and command sizes use logical points. If monitor information is
  `None`, send the uncapped estimate once and do not retry or poll; Windows is
  expected to provide monitor information for the operator cap check.
- The `update` sequence after this initial sizing remains baseline: render → drain
  actions → running-only repaint decision. Do not move the drain, add a blanket
  repaint, or alter Q1 semantics.

**Wave 5 hook only:** the unguarded `fit_window_to_content` helper is the reusable
entry point a future vertical ↔ horizontal switch will call after changing
layout. The launch-only guard stays separate. No layout switch or size-retention
setting is implemented now.

## R6. Follow-up out-of-scope and documentation boundary

The following are explicitly forbidden in Tasks 1–5 implementations:

- Wave 5 manual window-size retention/“keep my size” setting and any settings
  persistence changes.
- Actual vertical ↔ horizontal layout switching or alternate tab renderers.
- Wave 3 info window, info buttons, name/comment editing, and backdating input.
- Hourly-rate controls, rate/cost labels, or totals.
- Custom fonts, new color/theme system, history search/filter/delete, or changes
  to checkpoint/exit behavior.

Task 6 later updates `docs/egui-ui-conventions.md` (font policy, hierarchy, stable
ordering, sizing rule), `.agent/project-structure.md`, and
`.agent/project-info/architecture.md`, and produces the consolidated 4.5a report.
Those edits and the report are not part of this spec-revision step.

## R7. Revised verification and operator checklist (V20+)

Each item is acceptance evidence for 4.5a. “Operator” requires the real Windows
GUI; container/static/unit evidence does not replace that visual check.

20. **V20 Release/debug launch (static + operator):** the exact D-A attribute is
    at the top of `main.rs`; release `tempusdeck.exe` opens the GUI with no
    console/cmd window, while debug configuration retains console capability.
    Windows release cross-linking succeeds.
21. **V21 App-wide style (static + operator):** `src/app/style.rs` exists as a
    private-by-default `app` module (`mod style;` in `src/app/mod.rs`; internal
    consumers use `super::style`, with no same-name re-export). It owns the exact R2
    constants and `apply` mutates Body=18, Heading=24, Button=16, Small=14 and
    Monospace=18 through `ctx.style_mut`/`text_styles`; it runs once per app
    lifetime. Ordinary UI is visibly larger, with default egui fonts/colors/theme.
22. **V22 Name separation (operator):** every card's name is strong Heading text
    and a separator appears immediately below it, including History cards.
23. **V23 Dominant elapsed (operator):** every HH:MM:SS readout is 32 px
    monospaced and clearly more prominent than name and ISO text; running values
    still tick, paused/stopped values stay frozen, and the error fallback remains
    `"--:--:--"`.
24. **V24 Secondary/tertiary hierarchy (operator):** Started/Stopped lines are
    Body text, action buttons remain smaller tertiary controls with full labels,
    section spacing is 8 px and inter-card spacing is 12 px. Running shows exactly
    Pause+Stop, Paused exactly Resume+Stop, Stopped none; debounce still works.
25. **V25 Single newest-first list (unit + operator):** mixed running/paused unit
    data returns strictly descending ids, and the Running tab has one ungrouped
    list. Creating several timers puts the last created at the top, including
    after close/reopen.
26. **V26 Pause/resume positional stability (unit + operator):** id sequences are
    identical before/after Pause and before/after Resume in unit tests. In the
    GUI, pausing and resuming any card changes only its readout/buttons and never
    its position or another card's position.
27. **V27 Stop membership (unit + operator):** stopping removes that id from the
    active vector/list and adds it to History without reordering the remaining
    active ids. Verification allows the existing next-repaint behavior; Q1 is
    reported separately and no new repaint semantics are introduced.
28. **V28 History dates (operator):** each History card shows `Started:` first
    and `Stopped:` second, both full ISO UTC values (or the existing `-` stop
    fallback), plus final elapsed and no buttons. Running/Paused show Started
    only.
29. **V29 Preloaded boot and initial builder (static):** `boot_app_state` preserves
    the three `BootError` variants and completes before `run_native`; initial
    `content_size(..., None)` also executes before `run_native`. Builder size is
    the computed value, title/resizable remain explicit, and sole construction is
    `with_state` (no booting `new`, including no cfg-test alternate).
30. **V30 Minimum sizing (unit):** `content_size(0, 0, None)` returns exactly
    `(560.0, 320.0)`; small content is floored at width 560 by the content target
    and height 320 by the minimum. No list can produce a negative/card-underflow
    height.
31. **V31 Larger-tab estimate and width stability (unit):**
    `content_size(1, 3, None)` returns exactly `(560.0, 696.0)` (History drives
    the height), and changing either/both counts never changes an uncapped width.
32. **V32 Screen cap and cap precedence (unit + operator):**
    `content_size(100, 0, Some((800.0, 900.0)))` returns `(560.0, 900.0)`;
    `content_size(0, 0, Some((400.0, 300.0)))` returns `(400.0, 300.0)`. On
    Windows, a long list opens no taller than the monitor and remains usable via
    the existing vertical ScrollArea.
33. **V33 First-frame API and once guard (static):** monitor data comes from
    `ctx.input(|input| input.viewport().monitor_size)`, not `screen_rect`; the
    command is `ViewportCommand::InnerSize(Vec2::new(width, height))`. The launch
    command is issued once with `size_applied` guarding repeats, including the
    documented `None` fallback.
34. **V34 Fit every launch, not every action (operator):** manually resize, close
    and reopen with unchanged data: launch fit runs again and the manual size is
    not retained. Empty/small data opens at the floor, long content is capped and
    scrolls, and create/pause/resume/stop/tab switching within one session do not
    resize the window. The reusable Wave 5 fit hook exists without a switch UI.
35. **V35 Regression/scope guard (static + operator):** selector/headings/actions
    stay outside list ScrollAreas, empty texts are unchanged, there are no
    per-frame DB reads/merges/sorts, action drain order and running-only 250 ms
    repaint gating are unchanged, and no R6 out-of-scope feature appears.

Operator execution set: V20–V28, V32's visual cap check, V34, and V35's interactive
regressions. V29–V33 additionally require source/unit evidence in the 4.5a report.
