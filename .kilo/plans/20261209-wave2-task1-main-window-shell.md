# Task 1 Implementation Plan — Wave 2: Main Window Shell (4.1b)

> **Sources of authority (read before implementing):**
> - TODO: `.agent/todos/20261209/20261209-todo-4-wave2-app-shell-tabs.md` (Task 1)
> - Global plan (decisions D1–D12 are FIXED): `.kilo/plans/20261209-wave2-app-shell-tabs.md`
> - Front-end spec 4.1a (UI baseline): `.kilo/plans/20261209-wave2-app-shell-tabs-frontend-spec.md` (§1 window shell, §7 V1–V2/V3/V4/V17/V18)
> - Working notes: `.agent/project-info/architecture.md` §Working Notes, `.agent/project-structure.md`
>
> **Scope:** Task 1 ONLY (main window shell + `src/app/` module skeleton + boot wiring).
> This plan encodes every structural decision; the implementer (junior, ~50% autonomy)
> executes the steps verbatim. If any step is ambiguous or blocked, STOP and report
> to the caller instead of improvising.

---

## 1. Scope

### 1.1 In scope (exactly these changes)

| # | Change | Path |
|---|--------|------|
| 1 | Add dependency `iana-time-zone = "0.1"` + regenerate/commit `Cargo.lock` | `Cargo.toml`, `Cargo.lock` |
| 2 | New `app` module with 6 files | `src/app/{mod,tempus_deck_app,app_state,tabs,clock,data_dir}.rs` |
| 3 | Declare `pub mod app;` in lib root | `src/lib.rs` (1-line edit + doc line fix) |
| 4 | Replace Wave 0 placeholder with thin bootstrap | `src/main.rs` (full rewrite) |
| 5 | Container gate green (`ALL CHECKS PASSED`) via alpine-vm MCP | — |
| 6 | Two commits on `feat/wave2-egui-app-shell-tabs` | git |

### 1.2 Explicitly OUT of scope (do NOT do)

- `src/app/timer_card.rs`, `src/app/debounce.rs` — **Task 3**. Do not create them.
- Real tab contents (timer lists/cards), tab **selector row** UI, `create_timer` /
  `apply` on `AppState` — **Task 2 / Task 3**. (This step delivers the `Tab` enum +
  dispatch + stub bodies only; Task 2 owns selection UI.)
- Repaint-on-tick (`request_repaint_after`) — **Task 4** (D5). Not called here.
- Docs updates (`.agent/project-structure.md`, `architecture.md`,
  `docs/egui-ui-conventions.md`) — **Task 5 / 4.4**. Do not touch.
- Version bump — none; version stays `0.1.0` (D10). Do not edit `[package] version`.
- CHANGELOG entries — none until Wave 6.
- Windows cross-build (`scripts/build-windows.sh`) — Wave 6.
- New TODO files — forbidden (overwrite-todo rule; report instead).
- Any egui styling/theme overrides — default styling only (spec §6).

---

## 2. Preconditions (STOP conditions — check first)

1. **Branch**: on the host, run `git branch --show-current`.
   It MUST be `feat/wave2-egui-app-shell-tabs` (created by Step 2 of the global
   plan). If it is not → **STOP and report to the caller**. Branch creation is
   NOT allowed inside Task 1 implementation.
2. **Tree**: run `git status`. It must be clean (or only `logs/` untracked junk,
   which is gitignored). Uncommitted source work → STOP and report.
3. **VM**: call `alpine-vm_vm_status`. It must report the VM running/SSH-reachable.
   If not → STOP and report (the gate cannot run locally; host has no Cargo).
4. Baseline state to confirm: `src/main.rs` is the Wave 0 placeholder (33 lines,
   inline `TempusDeckApp`, text "Placeholder - full app shell arrives in Wave 2.");
   `Cargo.toml` has `eframe = "0.31.1"`, `egui = "0.31.1"`,
   `rusqlite = { version = "0.37.0", features = ["bundled"] }` and NOTHING else.

---

## 3. Fixed design (do not deviate)

### 3.1 Final file map after this step

```
src/app/
  mod.rs               module declarations + public re-exports (TempusDeckApp, AppState, AppStateSources, BootError, now_unix)
  tempus_deck_app.rs   TempusDeckApp: eframe::App impl; boot (data dir → Connection → TimerRepository → tz → AppState); update() renders tab stubs
  app_state.rs         AppState + AppStateSources + BootError (egui-free; inline tests)
  tabs.rs              Tab enum + TabView dispatch + per-tab stub bodies (title-only readouts)
  clock.rs             now_unix(): SystemTime → UnixSeconds (sole system-clock call site)
  data_dir.rs          resolve_data_dir(appdata_env) pure fn + boot_data_dir() env wrapper
```

`timer_card.rs` and `debounce.rs` do NOT exist after Task 1 (Task 3 adds them;
spec §1.2's 8-file map is the Wave-2-final state, verified at wave close — spec
check V2 "exactly 8 files" is NOT expected green after Task 1).

### 3.2 Exact public surface (signatures)

```rust
// tempus_deck_app.rs
pub struct TempusDeckApp { /* private fields */ }
impl TempusDeckApp {
    pub fn new(_creation_context: &eframe::CreationContext<'_>) -> Result<Self, BootError>
}
impl eframe::App for TempusDeckApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame)
}

// app_state.rs
pub struct AppState { /* private fields */ }
pub struct AppStateSources {
    pub repository: TimerRepository,
    pub machine_timezone: String,
    pub database_path: PathBuf,
}
impl AppState {
    pub fn new(sources: AppStateSources) -> Result<Self, StorageError>   // loads lists at construction
    pub(crate) fn reload_from_db(&mut self) -> Result<(), StorageError>
    pub fn running_timers(&self) -> &[StoredTimer]
    pub fn paused_timers(&self) -> &[StoredTimer]
    pub fn stopped_timers(&self) -> &[StoredTimer]
    pub fn machine_timezone(&self) -> &str
    pub fn database_path(&self) -> &Path
}
pub enum BootError { DataDir(std::io::Error), Storage(StorageError), Timezone(GetTimezoneError) }

// tabs.rs
pub enum Tab { Running, History, Settings }        // derives: Debug, Clone, Copy, PartialEq, Eq
pub struct TabView<'a> { pub app_state: &'a AppState, pub selected: Tab }
impl TabView<'_> { pub fn render(&self, ui: &mut egui::Ui) }

// clock.rs
pub fn now_unix() -> UnixSeconds

// data_dir.rs
pub const DATABASE_FILE_NAME: &str = "tempusdeck.sqlite3";
pub fn resolve_data_dir(appdata_env: Option<&str>) -> PathBuf      // pure, injected env
pub fn boot_data_dir() -> Result<PathBuf, BootError>               // reads real env + create_dir_all
```

### 3.3 Rationale locked by the global plan (for review, not re-decided)

- **D1/D2**: `app/` split; `TempusDeckApp` owns `AppState`; egui files are thin
  renderers; `app_state.rs` is egui-free (V17).
- **D3**: data dir = `%APPDATA%\TempusDeck\tempusdeck.sqlite3` on Windows; env
  value injected into the pure resolver (testable on the Linux container, which
  has no `APPDATA` and therefore falls back to the current directory).
  `boot_data_dir()` creates the directory with `std::fs::create_dir_all` before
  `Connection::open`.
- **D4**: machine IANA timezone read once at boot via
  `iana_time_zone::get_timezone()` (confirmed API on docs.rs 0.1.x:
  `pub fn get_timezone() -> Result<String, GetTimezoneError>`;
  `GetTimezoneError: std::error::Error + Send + Sync`). Stored in `AppState`;
  Task 3 passes it to every `TimerStartRequest`.
- **Schema**: `TimerRepository::new(connection)` internally runs
  `prepare_connection` = `enable_foreign_keys` + `apply_schema` (idempotent via
  `PRAGMA user_version`). Boot does NOT call `apply_schema` separately.
- **Max-args rule**: `AppStateSources` is a DTO exception exactly like domain's
  `TimerStartRequest` (3 constructor inputs); `TabView` is the DTO for
  (state + selection) so render keeps ≤2 params.
- **Dead-code gate**: `clock.rs::now_unix` has no caller yet (Task 3/4 use it),
  so `app/mod.rs` re-exports it publicly (`pub use clock::now_unix;`) — public
  lib API items are exempt from the dead-code lint (this is why `lib.rs` exists).
- **Boundary (V14 clarification)**: `rusqlite` appears in `tempus_deck_app.rs`
  ONLY inside `TempusDeckApp::new` (`Connection::open` at boot, as spec §1.2
  prescribes). The rendering path (`update`, `tabs`) contains no
  `Connection`/SQL; `AppState` is the single owner of repositories.

---

## 4. Ordered implementation steps

### Step 0 — Preconditions

Execute §2 (branch, clean tree, `alpine-vm_vm_status`). All four must pass.

### Step 1 — Dependency + lockfile (commit after verification)

1. Edit `Cargo.toml`: insert `iana-time-zone = "0.1"` alphabetically between
   `egui` and `rusqlite`:

```toml
[dependencies]
eframe = "0.31.1"
egui = "0.31.1"
iana-time-zone = "0.1"
rusqlite = { version = "0.37.0", features = ["bundled"] }
```

2. On the VM (via `alpine-vm_vm_run_command`; call `alpine-vm_vm_status` first):

```
docker compose -f /multi-time-counter/docker-compose.yml run --rm rust cargo check
```

(no `--locked` — this regenerates `Cargo.lock` with the new dep; exit code is
authoritative; stderr may be missing).

3. Verify the lockfile picked it up (container, prefix `docker` is allowlisted):

```
docker compose -f /multi-time-counter/docker-compose.yml run --rm rust grep -n "iana-time-zone" Cargo.lock
```

Expected: `Cargo.lock` contains `name = "iana-time-zone"` (a `0.1.x` version).

4. Host: `git status` — only `Cargo.toml` and `Cargo.lock` modified.
5. **Commit 1** (stage exactly these two files):

```
git add Cargo.toml Cargo.lock
git commit -m "build(deps): add iana-time-zone for machine timezone at boot"
```

Do NOT run the full gate yet (no src change); the lockfile change is verified by
`cargo check` in step 2 of this section.

### Step 2 — Create `src/app/` (6 new files, in this order)

Create files with real newlines, no trailing whitespace, `cargo fmt`-style
formatting (4-space indent). Keep every file ≤ 200 lines. Minimal doc comments
only (self-documenting code rule); NO commented-out code anywhere.

#### 2a. `src/app/app_state.rs` (egui-free — no egui imports allowed)

```rust
//! egui-free application state: repositories, loaded timers and boot error type.

use std::fmt::{Display, Formatter};
use std::path::{Path, PathBuf};

use iana_time_zone::GetTimezoneError;

use crate::domain::TimerState;
use crate::persistence::{StoredTimer, StorageError, TimerRepository};

pub struct AppState {
    repository: TimerRepository,
    machine_timezone: String,
    database_path: PathBuf,
    running_timers: Vec<StoredTimer>,
    paused_timers: Vec<StoredTimer>,
    stopped_timers: Vec<StoredTimer>,
}

/// DTO exception to the max-args rule (same precedent as `TimerStartRequest`).
pub struct AppStateSources {
    pub repository: TimerRepository,
    pub machine_timezone: String,
    pub database_path: PathBuf,
}

impl AppState {
    pub fn new(sources: AppStateSources) -> Result<Self, StorageError> {
        let mut state = Self {
            repository: sources.repository,
            machine_timezone: sources.machine_timezone,
            database_path: sources.database_path,
            running_timers: Vec::new(),
            paused_timers: Vec::new(),
            stopped_timers: Vec::new(),
        };
        state.reload_from_db()?;
        Ok(state)
    }

    pub(crate) fn reload_from_db(&mut self) -> Result<(), StorageError> {
        self.running_timers = self.repository.list_by_state(TimerState::Running)?;
        self.paused_timers = self.repository.list_by_state(TimerState::Paused)?;
        self.stopped_timers = self.repository.list_by_state(TimerState::Stopped)?;
        Ok(())
    }

    pub fn running_timers(&self) -> &[StoredTimer] { &self.running_timers }
    pub fn paused_timers(&self) -> &[StoredTimer] { &self.paused_timers }
    pub fn stopped_timers(&self) -> &[StoredTimer] { &self.stopped_timers }
    pub fn machine_timezone(&self) -> &str { &self.machine_timezone }
    pub fn database_path(&self) -> &Path { &self.database_path }
}
```

Then `BootError` + impls in the same file (Display, Error with `source()`,
`From<StorageError>`, `From<GetTimezoneError>`):

```rust
#[derive(Debug)]
pub enum BootError {
    DataDir(std::io::Error),
    Storage(StorageError),
    Timezone(GetTimezoneError),
}

impl Display for BootError {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            BootError::DataDir(error) => write!(formatter, "data dir failure: {error}"),
            BootError::Storage(error) => write!(formatter, "storage failure: {error}"),
            BootError::Timezone(error) => write!(formatter, "timezone failure: {error}"),
        }
    }
}

impl std::error::Error for BootError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            BootError::DataDir(error) => Some(error),
            BootError::Storage(error) => Some(error),
            BootError::Timezone(error) => Some(error),
        }
    }
}

impl From<StorageError> for BootError {
    fn from(error: StorageError) -> Self {
        BootError::Storage(error)
    }
}

impl From<GetTimezoneError> for BootError {
    fn from(error: GetTimezoneError) -> Self {
        BootError::Timezone(error)
    }
}
```

Then the inline test module (`#[cfg(test)] mod tests`) — mirrors
`src/persistence/tests/fixtures.rs` style (those fixture helpers are
`pub(super)` inside `persistence`, so recreate the two tiny helpers locally;
do NOT import them):

```rust
#[cfg(test)]
mod tests {
    use std::path::Path;

    use rusqlite::Connection;

    use super::*;
    use crate::domain::{InitialOffset, Timer, TimerAction, TimerStartRequest, UnixSeconds};
    use crate::persistence::TimerTransition;

    fn start_request() -> TimerStartRequest {
        TimerStartRequest {
            name: None,
            comment: None,
            timezone: "Europe/Lisbon".to_string(),
            hourly_rate: None,
            initial_offset: InitialOffset::zero(),
        }
    }

    fn in_memory_repository() -> TimerRepository {
        TimerRepository::new(Connection::open_in_memory().unwrap()).unwrap()
    }

    fn sources(repository: TimerRepository) -> AppStateSources {
        AppStateSources {
            repository,
            machine_timezone: "Europe/Lisbon".to_string(),
            database_path: PathBuf::from("unused.sqlite3"),
        }
    }

    #[test]
    fn new_loads_running_timers_into_their_list() {
        let mut repository = in_memory_repository();
        let running = Timer::start(start_request(), UnixSeconds::new(1_700_000_000)).unwrap();
        repository.save(&running).unwrap();
        let state = AppState::new(sources(repository)).unwrap();
        assert_eq!(state.running_timers().len(), 1);
        assert_eq!(state.paused_timers().len(), 0);
        assert_eq!(state.stopped_timers().len(), 0);
    }

    #[test]
    fn paused_and_stopped_timers_land_in_their_lists() {
        let mut repository = in_memory_repository();
        let paused_timer = Timer::start(start_request(), UnixSeconds::new(1_700_000_000)).unwrap();
        let paused_id = repository.save(&paused_timer).unwrap();
        let stopped_timer = Timer::start(start_request(), UnixSeconds::new(1_700_000_100)).unwrap();
        let stopped_id = repository.save(&stopped_timer).unwrap();
        repository
            .apply_transition(TimerTransition {
                timer_id: paused_id,
                action: TimerAction::Pause,
                at: UnixSeconds::new(1_700_000_200),
            })
            .unwrap();
        repository
            .apply_transition(TimerTransition {
                timer_id: stopped_id,
                action: TimerAction::Stop,
                at: UnixSeconds::new(1_700_000_300),
            })
            .unwrap();
        let state = AppState::new(sources(repository)).unwrap();
        assert_eq!(state.paused_timers().len(), 1);
        assert_eq!(state.stopped_timers().len(), 1);
        assert_eq!(state.running_timers().len(), 0);
    }

    #[test]
    fn machine_timezone_and_database_path_are_exposed() {
        let state = AppState::new(sources(in_memory_repository())).unwrap();
        assert_eq!(state.machine_timezone(), "Europe/Lisbon");
        assert_eq!(state.database_path(), Path::new("unused.sqlite3"));
    }
}
```

**Contingency (only if the 200-line check would fail):** move `BootError` and
its impls into a new `src/app/boot_error.rs`, change `app/mod.rs` to
`mod boot_error;` + `pub use boot_error::BootError;` and
`pub use app_state::{AppState, AppStateSources};`. This is the ONLY permitted
7th file. Report if used.

#### 2b. `src/app/data_dir.rs`

```rust
//! Data-directory resolution for the SQLite database file.

use std::path::PathBuf;

use super::app_state::BootError;

pub const DATABASE_FILE_NAME: &str = "tempusdeck.sqlite3";
const APP_DIR_NAME: &str = "TempusDeck";
const APPDATA_ENV: &str = "APPDATA";

/// Pure resolver: the `APPDATA` env value is injected by the caller so the
/// mapping is testable on any platform. A present, non-blank value selects
/// `<APPDATA>\TempusDeck`; anything else falls back to the current directory.
pub fn resolve_data_dir(appdata_env: Option<&str>) -> PathBuf {
    appdata_env
        .filter(|base| !base.trim().is_empty())
        .map(|base| PathBuf::from(base).join(APP_DIR_NAME))
        .unwrap_or_else(|| PathBuf::from("."))
}

/// Boot resolver: reads the real environment and creates the directory if missing.
pub fn boot_data_dir() -> Result<PathBuf, BootError> {
    let directory = resolve_data_dir(std::env::var(APPDATA_ENV).ok().as_deref());
    std::fs::create_dir_all(&directory).map_err(BootError::DataDir)?;
    Ok(directory)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn appdata_base_yields_tempusdeck_subdirectory() {
        let directory = resolve_data_dir(Some("/tmp/fake-appdata"));
        assert_eq!(directory, PathBuf::from("/tmp/fake-appdata").join("TempusDeck"));
    }

    #[test]
    fn missing_env_falls_back_to_current_directory() {
        assert_eq!(resolve_data_dir(None), PathBuf::from("."));
    }

    #[test]
    fn blank_env_falls_back_to_current_directory() {
        assert_eq!(resolve_data_dir(Some("   ")), PathBuf::from("."));
    }
}
```

(Note: tests use a Unix-style fake base on purpose — they run on the Linux
container where `\` is not a path separator.)

#### 2c. `src/app/clock.rs`

```rust
//! The single system-clock call site: `SystemTime::now()` mapped to `UnixSeconds`.

use std::time::{SystemTime, UNIX_EPOCH};

use crate::domain::UnixSeconds;

pub fn now_unix() -> UnixSeconds {
    unix_seconds_of(SystemTime::now())
}

fn unix_seconds_of(system_time: SystemTime) -> UnixSeconds {
    let seconds_since_epoch = system_time
        .duration_since(UNIX_EPOCH)
        .map_or(0, |duration| duration.as_secs() as i64);
    UnixSeconds::new(seconds_since_epoch)
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::*;

    #[test]
    fn epoch_maps_to_zero() {
        assert_eq!(unix_seconds_of(UNIX_EPOCH), UnixSeconds::new(0));
    }

    #[test]
    fn duration_after_epoch_maps_to_whole_seconds() {
        let one_minute_after_epoch = UNIX_EPOCH + Duration::from_secs(61);
        assert_eq!(unix_seconds_of(one_minute_after_epoch), UnixSeconds::new(61));
    }

    #[test]
    fn clock_before_epoch_is_clamped_to_zero() {
        let before_epoch = UNIX_EPOCH.checked_sub(Duration::from_secs(1)).unwrap();
        assert_eq!(unix_seconds_of(before_epoch), UnixSeconds::new(0));
    }
}
```

#### 2d. `src/app/tabs.rs` (dispatch stub — Task 2 owns the real contents)

```rust
//! Tab dispatch stub: the selector row and real tab contents arrive in Task 2.

use eframe::egui;

use super::app_state::AppState;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tab {
    Running,
    History,
    Settings,
}

/// Param-object exception to the max-args rule: carries state + selection together.
pub struct TabView<'a> {
    pub app_state: &'a AppState,
    pub selected: Tab,
}

impl TabView<'_> {
    pub fn render(&self, ui: &mut egui::Ui) {
        match self.selected {
            Tab::Running => self.running(ui),
            Tab::History => self.history(ui),
            Tab::Settings => self.settings(ui),
        }
    }

    fn running(&self, ui: &mut egui::Ui) {
        ui.heading("Running");
        let active_count =
            self.app_state.running_timers().len() + self.app_state.paused_timers().len();
        ui.label(format!("{active_count} active timer(s)"));
    }

    fn history(&self, ui: &mut egui::Ui) {
        ui.heading("History");
        ui.label(format!("{} stopped timer(s)", self.app_state.stopped_timers().len()));
    }

    fn settings(&self, ui: &mut egui::Ui) {
        ui.heading("Settings");
    }
}
```

The stub bodies are intentionally "title + count" placeholders: they keep the
`clippy -D warnings` gate green (no unused params), prove the boot →
`reload_from_db` wiring end-to-end, and are fully replaced by Task 2.

#### 2e. `src/app/tempus_deck_app.rs`

```rust
//! The eframe application shell: owns the app state and renders the selected tab.

use eframe::egui;

use super::app_state::{AppState, AppStateSources, BootError};
use super::data_dir;
use super::tabs::{Tab, TabView};
use crate::persistence::{StorageError, TimerRepository};

pub struct TempusDeckApp {
    app_state: AppState,
    selected_tab: Tab,
}

impl TempusDeckApp {
    pub fn new(_creation_context: &eframe::CreationContext<'_>) -> Result<Self, BootError> {
        let data_directory = data_dir::boot_data_dir()?;
        let database_path = data_directory.join(data_dir::DATABASE_FILE_NAME);
        let connection = rusqlite::Connection::open(&database_path)
            .map_err(StorageError::from_rusqlite)?;
        let repository = TimerRepository::new(connection)?;
        let machine_timezone = iana_time_zone::get_timezone()?;
        let app_state = AppState::new(AppStateSources {
            repository,
            machine_timezone,
            database_path,
        })?;
        Ok(Self {
            app_state,
            selected_tab: Tab::Running,
        })
    }
}

impl eframe::App for TempusDeckApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ctx, |ui| {
            TabView {
                app_state: &self.app_state,
                selected: self.selected_tab,
            }
            .render(ui);
        });
    }
}
```

Notes:
- `TimerRepository::new` already runs `prepare_connection` (foreign keys +
  idempotent `apply_schema`) — do NOT call `apply_schema` in boot.
- `?` on `get_timezone()` works because `From<GetTimezoneError> for BootError`
  exists; `GetTimezoneError` is `Error + Send + Sync` (verified on docs.rs).
- The closure in `update` uses edition-2021 disjoint field capture
  (`&self.app_state` + copy of `self.selected_tab`) — no borrow conflict.

#### 2f. `src/app/mod.rs`

```rust
//! egui application shell: window app, app state, tab dispatch and boot helpers.

mod app_state;
mod clock;
mod data_dir;
mod tabs;
mod tempus_deck_app;

pub use app_state::{AppState, AppStateSources, BootError};
pub use clock::now_unix;
pub use tempus_deck_app::TempusDeckApp;
```

(`pub use clock::now_unix;` keeps the not-yet-called clock alive for the
dead-code gate; Tasks 3–4 consume it via `super::clock`.)

### Step 3 — Edit `src/lib.rs` (2-line change)

Final content (doc line updated for accuracy; add `pub mod app;` first, alphabetical):

```rust
//! Library target exposing `app`, `domain`, `persistence` and `time`; the binary
//! uses `tempusdeck::app`, so public items unused by `main.rs` stay gate-clean.
pub mod app;
pub mod domain;
pub mod persistence;
pub mod time;
```

### Step 4 — Rewrite `src/main.rs` (full replacement)

```rust
use eframe::egui;

use tempusdeck::app::TempusDeckApp;

fn main() -> eframe::Result {
    let native_options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("TempusDeck")
            .with_resizable(true)
            .with_inner_size([600.0, 400.0]),
        ..eframe::NativeOptions::default()
    };
    eframe::run_native(
        "TempusDeck",
        native_options,
        Box::new(|creation_context| {
            let application = TempusDeckApp::new(creation_context)?;
            Ok(Box::new(application))
        }),
    )
}
```

- `.with_resizable(true)` must be EXPLICIT (spec §1.1, even though it is egui's
  default) so Wave 5 resize behavior is guaranteed.
- The Wave 0 inline `TempusDeckApp` and the "Placeholder - full app shell
  arrives in Wave 2." text are gone. `?` converts `BootError` into the
  creator's `Box<dyn std::error::Error + Send + Sync>` automatically.

### Step 5 — Gate (mandatory before any commit of src changes)

1. `alpine-vm_vm_status` (always first).
2. Run the gate:

```
docker compose -f /multi-time-counter/docker-compose.yml run --rm rust sh scripts/dev-checks.sh
```

with a generous timeout (`timeoutMs: 1200000`). Exit code is authoritative
(stderr may be missing); the script tees PASS/FAIL lines into the combined
output and writes a log under `logs/checks/` (gitignored).

3. Expected: `PASS fmt-check`, `PASS check`, `PASS test`, `PASS clippy` and the
   final line `ALL CHECKS PASSED`, exit code 0.
4. If any check FAILs: fix the specific issue (fmt → run
   `docker compose -f /multi-time-counter/docker-compose.yml run --rm rust cargo fmt`
   once, only with caller approval, then re-check the diff; test/clippy failures
   → fix the named item) and rerun the full gate. Do not commit until
   `ALL CHECKS PASSED` with exit 0.
5. If the implementer has NO alpine-vm MCP tools: do NOT fake the gate — write
   the code, return "gate run requested" and let the caller run it (global-plan
   rule). The commits in Step 6 then happen only after a green gate report.

### Step 6 — Commits (after a green gate)

1. `git status` — staged/modified files must be EXACTLY: `src/lib.rs`,
   `src/main.rs`, `src/app/mod.rs`, `src/app/app_state.rs`,
   `src/app/data_dir.rs`, `src/app/clock.rs`, `src/app/tabs.rs`,
   `src/app/tempus_deck_app.rs`. `logs/` and `target/` must NOT appear (they are
   gitignored — if they do, stop and report; do not force-add).
2. Stage and commit:

```
git add src/lib.rs src/main.rs src/app
git commit -m "feat(app): add egui app shell with boot wiring and tabs stub"
```

(`git add src/app` stages only the six new files; verify with `git status` first.)

3. Sanity: `git log --oneline -3` shows this commit above
   `build(deps): add iana-time-zone for machine timezone at boot`.

---

## 5. Self-verification checklist (run before reporting back)

| Check | How to verify |
|---|---|
| Window title / resizable | `src/main.rs`: `.with_title("TempusDeck")` + `.with_resizable(true)`; run_native id `"TempusDeck"` (V1) |
| Placeholder gone | no "Placeholder" string anywhere in `src/` (host grep) |
| Files | exactly the 6 `src/app/*.rs` files exist; no `timer_card.rs`/`debounce.rs` (V2 partial — 8-file state is wave-final, not Task-1-final) |
| File sizes | every new/edited src file ≤ 200 lines (`wc -l` via container `cat`-free check or host read) |
| Data dir | `resolve_data_dir` is pure (no `env::var` inside it); boot wrapper creates the dir; DB filename constant = `tempusdeck.sqlite3` (V3) |
| Timezone | `Cargo.toml` has `iana-time-zone`; `get_timezone()` called once in `TempusDeckApp::new`; value stored in `AppState` (V4) |
| egui-free logic | `app_state.rs` has no egui imports; its tests use in-memory SQLite (V17) |
| Schema | no direct `apply_schema` call at boot — `TimerRepository::new` handles it |
| Tests | new tests: 3 (data_dir) + 3 (clock) + 3 (app_state) = 9; gate reports them passing |
| Gate | last dev-checks run: exit 0, `ALL CHECKS PASSED` (V18) |
| Git | two commits present, `Cargo.lock` committed, no gitignored files staged |
| Version | `Cargo.toml` still `0.1.0` (D10) |

## 6. Rules compliance summary (what the code reviewer will check in 4.3)

- Max 200 lines/file; max 2 nesting levels; methods ≤ 2 params
  (`AppStateSources`/`TabView` are the sanctioned DTO exceptions); no
  commented-out code; no magic strings beyond the spec-mandated `"TempusDeck"`
  title (twice, as in spec §1.1 and Wave 0); private members everywhere except
  the listed public API; self-documenting names; minimal doc comments.

## 7. Handoff after this step (do NOT execute — separate sub-agent invocations)

- 4.3 Code Review & Simplification (code-reviewer + code-simplifier) → fixes by implementer.
- 4.4 Documentation (rustdoc polish) → docs-specialist.
- 4.5a Front-end verification (diffs against spec §7 checklist V1–V4/V17/V18
  partials) → frontend-specialist; 4.5b plan adherence → architector.
- 4.6 Task completion: mark Task 1 `[DONE]` in the TODO file (without touching
  other content) + completion commit, then Task 2 starts.

## 8. Risk notes

- `iana-time-zone` version: `"0.1"` resolves to the latest 0.1.x in the
  container; `Cargo.lock` MUST be regenerated inside the container and
  committed, or the `--locked` gate (`cargo check --locked`) fails.
- If `docker`/VM is unreachable at any point → stop; there is no host fallback.
- If the eframe creator closure's `?` conversion fails to compile (unexpected
  eframe 0.31 error type), report the exact compiler error to the caller; do
  not switch to `unwrap`/`expect` on boot.
- On Linux, `boot_data_dir()` falls back to `.` — never run the binary inside
  the container against the shared repo root; only tests run in the container.
