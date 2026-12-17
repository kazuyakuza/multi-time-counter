# Task 1 4.1b — Implementation Plan: Settings Tab UI with Dual (File + SQLite) Persistence

- **Workflow step:** Task 1, 4.1b (implementation plan; the next step, 4.2, executes it)
- **Date:** 2026-12-17
- **Executor:** implementer (junior, under 50% restriction — every structural, architectural and scope decision is already encoded here; if a choice appears open, this plan pins it; if something cannot be built exactly as pinned, STOP and return to the planner, never decide locally)
- **Authority (read normatively, in order):**
  - `.agent/todos/20261209/20261209-todo-7-wave5-settings-hourly-rate.md` — Task 1 only
  - `.kilo/plans/20261217-wave5-task1-settings-tab-frontend-spec.md` (4.1a spec: R1–R24, V1–V32, OP-T1-1..10)
  - `.kilo/plans/20261217-wave5-settings-hourly-rate-global.md` (Task 1 pre-analysis)
  - `.agent/WORKFLOWS.md`, `.kilo/rules/*`, `docs/egui-ui-conventions.md`
- **Branch/version:** `feat/wave5-settings-hourly-rate`, Cargo package **0.4.0** (bumped at `a6971eb`; no further version change in this task)
- **PLAN-ONLY step boundary:** this document creates no `src/` files, runs no gate, and commits nothing. It is AUTO-APPROVED by the user. The implementer executes §12 (ordered work items) in step 4.2.

---

## 1. Verified baseline (state of the world at planning time)

Current near-cap line counts (re-verified in this planning session; the implementer MUST re-check with `wc -l` before coding — spec R22):

| File | Lines now | Planned delta |
|---|---|---|
| `src/app/tabs.rs` | 195 | TabAction enum (~30 lines) moves out; settings renderer call-in added → net lower |
| `src/app/debounce.rs` | 193 | + ~6 (child mod decl, one field, two constructor inits) |
| `src/app/action_drain.rs` | 189 | + ~6 (child mod decl, two param fields, one match arm) |
| `src/app/app_state.rs` | 197 | field/import renames only, + 1 child mod decl |
| `src/app/timer_card.rs` | 189 | + ~2 (one param field, one format call change) |
| `src/app/tempus_deck_app.rs` | 175 | + ~10 (session field, drain fields, drain construction) |
| `src/app/style.rs` | 127 | + 4 (one constant) |
| `src/app/mod.rs` | 57 | + 5 new `mod` lines, − 1 re-export |
| `src/main.rs` | 103 | boot-chain rewrite, stays ≤ 200 |
| `src/app/boot_error.rs` | 46 | + 1 variant, + 2 match arms, + 1 From impl |
| `src/app/app_state_test_helpers.rs` | 61 | exit-store fixture replaced by settings-store fixture |
| `src/app/exit_behavior.rs` (app) | 103 | store deleted; file slims to directive matrix + re-export |
| `src/app/exit_behavior_tests.rs` (app) | 111 | trimmed to directive-matrix tests only |

Other verified facts:
- Version bump 0.3.0 → 0.4.0 already committed (`a6971eb`). Working tree has one modified file (`.agent/project-info/context.md`, NOT part of this task) and one untracked file (the 4.1a spec, committed at 4.6). Neither may be staged by Task 1's commits.
- `SegmentVisibility` (`src/time/segment_visibility.rs`) with `new/shows_hours/shows_seconds/all_visible` and `TimeError::BothSegmentsHidden` — unchanged, authoritative.
- `HourlyRate` (`src/domain/hourly_rate.rs`): `new(f64) -> Result<HourlyRate, DomainError>` rejects negative/NaN/infinite; `Copy`; accessor `amount()`. `Timer::hourly_rate() -> Option<HourlyRate>` exists (verified).
- `ExitBehavior`/`ExitBehaviorStore` (`src/app/exit_behavior.rs`): four variants, strict codec, default `Notify`, one boot get with eager `notify` materialization on missing/malformed. This file is restructured per §4.4 below (the eager write is REMOVED — see D3).
- `WindowOrientation` (`src/app/window_sizing.rs`): `pub enum` with `Vertical` (used) and `Horizontal` (`#[allow(dead_code)]`). Becomes a re-export alias of `LayoutOrientation` (§5.3).
- `TimerCard` param object has fields `stored_timer/now/debounce/actions`; elapsed rendering uses `SegmentVisibility::all_visible()` today (replaced by the cached value).
- `SettingsRepository`: `get(key) -> Result<Option<String>, StorageError>`, `set(key, value) -> Result<(), StorageError>`; no schema change allowed or needed.
- Existing drain tests construct `ActionDrain` inline (history/exit/pause_all/repaint modules) and share fixtures via `action_drain_pause_all_test_helpers.rs`; `app_state_test_helpers.rs` is the other shared fixture root.
- Gate: `scripts/dev-checks.sh` runs `cargo fmt --check`, `check --locked`, `test --locked`, `clippy --locked -- -D warnings` (lib target, no `--all-targets` — known gap, do not fix here).

---

## 2. Open architect decisions D1–D4 — PINNED (mandatory 4.1b outputs)

These four decisions close the 4.1a spec §2.2 table. They are final for Task 1; the implementer has zero latitude on them.

### D1 — Portable file name and container format

**Decision: `tempusdeck-settings.txt`, UTF-8 plain text, versioned `key=value` format.** std-only; no serde, no TOML/JSON dependency, no lockfile change.

Exact format contract (constants pinned in `src/settings/portable_settings.rs`):

- `PORTABLE_SETTINGS_FILE_NAME: &str = "tempusdeck-settings.txt"`
- The FIRST line of the file must be exactly `version=1` (`PORTABLE_FORMAT_VERSION: &str = "1"`). Any other first line, or a first line whose value is not exactly `1` (e.g. `version=2`), rejects the WHOLE file: it contributes zero fields (see D3). A file whose first line is missing (empty file) is likewise rejected wholesale.
- After the version line, zero or more `key=value` lines. The six logical keys are written by us in EXACTLY this fixed order (canonical write order, matching the R11 table):

```text
version=1
time.segment_visibility=hh:mm:ss        (or mm:ss / hh:mm)
layout.orientation=vertical             (or horizontal)
exit.behavior=notify                    (close | notify | pause_all | stop_all)
hourly_rate.mode=false                  (or true)
hourly_rate.default_symbol=¤            (validated trimmed UTF-8 text)
hourly_rate.default_rate=0              (HourlyRate::amount().to_string())
```

- **`=` splitting rule:** a line is split at its FIRST `=`; the key is everything before, the value everything after, verbatim (no trimming of the value at parse level). Keys never contain `=` (they are constants), so a symbol value such as `=` or `a=b` survives unescaped. This is the complete escaping story: there is no escape mechanism.
- **Malformed lines** (no `=`, or empty line) are skipped, never fatal, and never poison other fields.
- **Duplicate keys:** the LAST occurrence wins (lookup scans the parsed list from the end; no dedup pass is needed).
- **Unknown keys:** ignored (forward compatibility).
- **Line endings:** reading accepts LF and CRLF (split on `\n`, trim one trailing `\r` per line). Writing emits LF only (canonical).
- **Scalar codecs** for the enumerated fields are strict with no case folding and no value trimming (spec R11): segment `hh:mm:ss`/`mm:ss`/`hh:mm` (built through `SegmentVisibility::new`, so a persisted both-hidden/MM-only representation cannot decode); orientation `vertical`/`horizontal`; exit `close`/`notify`/`pause_all`/`stop_all` (the existing codec, moved unchanged to `settings::ExitBehavior`); mode exactly `true`/`false`. The rate value parses via `f64::from_str` then `HourlyRate::new` (rejects negative/NaN/infinite). The symbol value is validated by `HourlyRateDefaults::new` (trims surrounding whitespace; rejects empty and any Unicode control character). Note the canonical default-rate storage text is `"0"`, not `"0.0"` — `0.0f64.to_string()` is `"0"`; pin this so tests assert `"0"`.
- **Atomic replacement:** every write first writes the COMPLETE snapshot text to a sibling temp file `tempusdeck-settings.txt.tmp` (helper `temp_path_for(path)` builds `<file_name>.tmp` via `path.with_file_name(format!("{}.tmp", file_name))`), then `std::fs::rename(temp, path)` (std rename replaces an existing target on Windows). On any failure the temp file is best-effort removed (`let _ = std::fs::remove_file(&temp);`) and the error propagates. A partial old file is never left mixed with new content; if the rename fails the old file stays intact.

Justification: matches the recommended candidate in spec D1; std-only file IO needs no dependency or lockfile change; `key=value` with first-`=` splitting makes symbol escaping unnecessary because the symbol validator already rejects control characters and newlines are impossible (single-line validators); the version header gives forward compatibility without a parser rewrite.

### D2 — Path resolution and fallback

**Decision: exe-directory first (`std::env::current_exe()?.parent()`), `%APPDATA%\TempusDeck` fallback mirroring `data_dir.rs`; resolution-time only; no third location, no current-directory third copy, no silent write-time re-fallback.**

Pinned resolver (pure, testable — production callers inject the two inputs; the resolver itself reads no environment):

```rust
// src/settings/portable_settings.rs
pub const APPDATA_ENV_NAME: &str = "APPDATA";
const APP_DIR_NAME: &str = "TempusDeck"; // mirrors data_dir.rs

pub fn resolve_settings_file(
    exe_directory: Option<&Path>,
    appdata_env: Option<&str>,
) -> PathBuf {
    // 1. exe_directory = Some(non-empty) -> <exe_directory>\tempusdeck-settings.txt
    // 2. else appdata_env = Some(non-blank after trim) -> <appdata>\TempusDeck\tempusdeck-settings.txt
    // 3. else -> PathBuf::from(".").join(PORTABLE_SETTINGS_FILE_NAME)   (mirrors data_dir.rs's "." fallback)
}
```

Pinned policies:

- **Missing parent:** `current_exe()` failing, or the exe path having no parent, selects the data-dir fallback (case 2/3 above).
- **Non-Windows development runs:** `APPDATA` is absent → the `./tempusdeck-settings.txt` current-directory fallback (same fallback policy as the database's `data_dir.rs`). This is a defined fallback location, not an accident; no other fallback exists.
- **Unwritable exe directory:** NOT re-resolved. A write failure there is reported as `SettingsError::PortableWrite` (inline settings error); the save makes no second attempt at another location and never silently switches the file home. The data-dir fallback happens only at RESOLUTION time (when the exe directory is unavailable as a location), never on WRITE failure.
- **Fallback directory creation:** before writing, the portable writer runs `std::fs::create_dir_all(path.parent())` (a no-op when the directory exists, needed for the data-dir fallback). Failure → `PortableWrite`.
- **Boot read of a missing file:** not an error; the file contributes nothing.
- **Boot read I/O error on an existing file:** NON-FATAL, logged to stderr with the exact text `Failed to read portable settings: {error}`, file contributes nothing; SQLite + defaults then apply. Rationale: the portable file must never block boot; the database remains the authoritative backup. There is no `SettingsError` variant for read failures.
- **Production wiring (in `main.rs`, exact):**

```rust
fn current_exe_directory() -> Option<PathBuf> {
    std::env::current_exe()
        .ok()
        .and_then(|path| path.parent().map(std::path::Path::to_path_buf))
}
// boot chain:
let portable_settings_path = resolve_settings_file(
    current_exe_directory().as_deref(),
    std::env::var(APPDATA_ENV_NAME).ok().as_deref(),
);
let settings_store = AppSettingsStore::boot(app_settings_repository, portable_settings_path)?;
```

### D3 — Read precedence and source merge

**Decision: per-field precedence — a valid portable-file field wins, SQLite supplies fields the file does not provide validly, `AppSettings::default()` supplies the rest. NO boot write of any kind (no default materialization, no canonical repair).**

Pinned rules:

1. The file is parsed once at boot (D1 format). A valid decoded value for key K is the resolution winner for field K, regardless of the DB row.
2. If the file lacks key K, or the file was rejected wholesale (bad/missing version header), or K's value fails its strict decode, the DB row for K is decoded and used.
3. If neither source yields a valid value for K, `AppSettings::default()` supplies it (all segments visible, Vertical, Notify, mode off, `¤`, rate `0.0`).
4. **No eager writes at boot.** The Wave 4 `ExitBehaviorStore` behavior "missing/malformed row selects `Notify` and writes one canonical `notify` row" is REMOVED, not migrated. Boot performs zero `set` calls and zero file writes. Rationale: with per-field file-wins precedence, a materialization write could overwrite a higher-precedence portable value (exactly the hazard spec D3 flags for a portable non-`notify` exit value); a defaults row also serves no purpose because resolution re-derives defaults every boot. The first UI-initiated save writes both backends completely.
5. A valid portable exit value therefore can never be overwritten by any default write — there is no write to overwrite it (test R19.4 case pinned in §11).
6. `window.geometry` is NOT part of `AppSettings`; it stays solely owned by `WindowGeometryStore` (its own first settings connection, untouched).

### D4 — Dual-write order, partial failure, recovery

**Decision: on every accepted settings save the portable FILE is written FIRST, then SQLite; the in-memory cache commits only after BOTH writes succeed; there is no transaction/batching, no retry loop, no boot repair, and no claimed cross-backend atomicity.**

Pinned rules:

1. **Write order: file → DB.** Justification: the file is the higher-precedence source on the next read (D3). If the DB write then fails, the surviving backend (file) is the one that would win resolution anyway, so the system converges: next boot resolves the new value from the file, and the next successful save rewrites the stale DB rows. If DB were written first and the file write failed, the DB would hold a value that the older file would override at boot — a divergence that never self-heals.
2. **SQLite side:** six sequential `SettingsRepository::set` calls (one per key, in the D1 canonical key order). No repository batch/transaction is added (the repository has no batch API; adding one is out of scope). If a middle `set` fails, the DB is partially updated; the file (already written, full snapshot) wins at the next boot, so a partial DB write is not a corruption.
3. **File side:** complete-snapshot temp+rename replacement (D1 atomic strategy).
4. **Cache commit point:** `self.settings = candidate` runs ONLY after the file write AND all six DB writes returned `Ok`. On any failure the cached snapshot is untouched.
5. **Partial-failure reconciliation:** none is performed at failure time — no rollback of the file, no compensating DB write, no retry. The typed error is surfaced through `SettingsSession` (one inline row). Recovery = the NEXT successful save (rewrites both) or a restart (file wins over the possibly-stale DB). This is the complete recovery story; nothing else is added.
6. **Error text sources (exact `Display` strings for `SettingsError`):**
   - `SettingsError::PortableWrite(io::Error)` → `portable settings write failure: {error}`
   - `SettingsError::DatabaseWrite(StorageError)` → `database settings write failure: {error}`
   - `SettingsError::DatabaseRead(StorageError)` → `database settings read failure: {error}` (boot-fatal only; the UI error row shows it if a drained update ever hits it)
   - The session row renders `Settings save error: {error}` where `{error}` is `SettingsError::to_string()`.
7. **Boot-fatal policy:** a DB READ failure during `boot` (any of the six `get`s) is fatal (`SettingsError::DatabaseRead` → `BootError::Settings`, non-zero exit, no window — existing boot failure policy). Portable read failures are non-fatal (D2). A write failure can only happen after the window opened, so it is always the inline UI error, never boot-fatal.

---

## 3. Architecture: new top-level egui-free `settings/` module

`src/lib.rs` gains `pub mod settings;` (file grows 6 → 7 lines). The module imports no `eframe`/`egui` type, owns no timer repository, and contains no UI.

### 3.1 `src/settings/mod.rs` (~25 lines)

```rust
mod app_settings;
mod app_settings_store;
mod exit_behavior;
mod hourly_rate_defaults;
mod layout_orientation;
mod portable_settings;
mod settings_codec;

pub use app_settings_store::{AppSettingsStore, SettingsError};
pub use exit_behavior::ExitBehavior;
pub use hourly_rate_defaults::HourlyRateDefaults;
pub use layout_orientation::LayoutOrientation;
pub use portable_settings::{resolve_settings_file, APPDATA_ENV_NAME};

pub(crate) use app_settings::{AppSettings, AppSettingsParts, SettingsUpdate};
```

Visibility summary (encode exactly; members private by default):
- `AppSettingsStore`, `SettingsError`, `LayoutOrientation`, `resolve_settings_file`, `APPDATA_ENV_NAME` — `pub` (needed by `main.rs`, `AppStateSources` public field, and the `window_sizing` pub re-export).
- `ExitBehavior`, `HourlyRateDefaults`, `AppSettings`, `AppSettingsParts`, `SettingsUpdate` — `pub(crate)` (crate-visible to `app/`, never public API).
- Every struct field private with read-only accessors; no public mutable state; no public repository/file-path/backend exposure.
- All `#[path]` test modules are declared from their production owners (existing convention).

### 3.2 `src/settings/layout_orientation.rs` (~35 lines)

```rust
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum LayoutOrientation {
    #[default]
    Vertical,
    Horizontal,
}
impl LayoutOrientation {
    pub fn parse(text: &str) -> Option<Self> {  // strict: "vertical" | "horizontal" only
    pub fn as_str(self) -> &'static str {
}
#[cfg(test)] #[path = "layout_orientation_tests.rs"] mod tests;
```

### 3.3 `src/settings/exit_behavior.rs` (~40 lines) — moved unchanged from `app/`

Contains ONLY the canonical enum + codec (spec §3.1: no directive, no repository, no UI):

```rust
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum ExitBehavior { Close, #[default] Notify, PauseAll, StopAll }
impl ExitBehavior {
    pub(crate) fn parse(text: &str) -> Option<Self>   // "close"|"notify"|"pause_all"|"stop_all", strict
    pub(crate) fn as_str(self) -> &'static str
}
#[cfg(test)] #[path = "exit_behavior_tests.rs"] mod tests;
```

### 3.4 `src/settings/hourly_rate_defaults.rs` (~85 lines)

```rust
pub(crate) const DEFAULT_MONEY_SYMBOL: &str = "¤";
// default rate is 0.0 via HourlyRate::new(0.0); canonical storage text "0"

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct HourlyRateDefaults { symbol: String, rate: HourlyRate }

impl HourlyRateDefaults {
    /// Trims surrounding whitespace on the symbol; rejects empty text and any
    /// character with `char::is_control()`; validates the rate through
    /// `HourlyRate::new` (negative/NaN/infinite rejected). Canonical saved text
    /// is the trimmed single-line symbol and `rate.amount().to_string()`.
    pub(crate) fn new(symbol_text: &str, amount: f64) -> Result<Self, ()>
    pub(crate) fn default() -> Self            // manual impl: "¤" + HourlyRate::new(0.0).unwrap()
    pub(crate) fn symbol(&self) -> &str
    pub(crate) fn rate(&self) -> HourlyRate    // Copy accessor (dirty comparison uses .amount())
}
#[cfg(test)] #[path = "hourly_rate_defaults_tests.rs"] mod tests;
```

Notes: `new` returns `Result<Self, ()>` — the renderer/session only needs a validity predicate; no error detail is required (the widget already rejects invalid input; the Save button is disabled for invalid drafts). The error type stays `()` deliberately; do not invent an error enum. `Err` is used by the store's strict decoders and the session's validity predicate.

### 3.5 `src/settings/app_settings.rs` (~110 lines)

```rust
#[derive(Clone, Debug)]
pub(crate) struct AppSettings {
    segment_visibility: SegmentVisibility,
    layout_orientation: LayoutOrientation,
    exit_behavior: ExitBehavior,
    hourly_rate_mode_enabled: bool,
    hourly_rate_defaults: HourlyRateDefaults,
}

/// Parameter object for multi-field construction (max-args rule).
pub(crate) struct AppSettingsParts {
    pub segment_visibility: SegmentVisibility,
    pub layout_orientation: LayoutOrientation,
    pub exit_behavior: ExitBehavior,
    pub hourly_rate_mode_enabled: bool,
    pub hourly_rate_defaults: HourlyRateDefaults,
}

impl Default for AppSettings { /* all_visible, Vertical, Notify, false, HourlyRateDefaults::default() */ }

impl AppSettings {
    pub(crate) fn from_parts(parts: AppSettingsParts) -> Self
    pub(crate) fn apply_update(&mut self, update: &SettingsUpdate)  // granular: each variant sets exactly its own field
    pub(crate) fn segment_visibility(&self) -> SegmentVisibility   // Copy accessor
    pub(crate) fn layout_orientation(&self) -> LayoutOrientation
    pub(crate) fn exit_behavior(&self) -> ExitBehavior
    pub(crate) fn hourly_rate_mode_enabled(&self) -> bool
    pub(crate) fn hourly_rate_defaults(&self) -> &HourlyRateDefaults
}

#[derive(Clone, Debug)]
pub(crate) enum SettingsUpdate {
    SegmentVisibility(SegmentVisibility),
    LayoutOrientation(LayoutOrientation),
    ExitBehavior(ExitBehavior),
    HourlyRateMode(bool),
    HourlyRateDefaults(HourlyRateDefaults),
}
#[cfg(test)] #[path = "app_settings_tests.rs"] mod tests;
```

`AppSettings` is `Clone` (owned symbol text); not `Copy`, not `Eq` (f64 rate inside). `SettingsUpdate` carries copied values captured at click time.

### 3.6 `src/settings/settings_codec.rs` (~110 lines)

Strict scalar codecs + the logical key constants shared by the DB read/write path and the portable file path (single source; both backends use the same constants so they can never drift):

```rust
pub(crate) const TIME_SEGMENT_VISIBILITY_KEY: &str = "time.segment_visibility";
pub(crate) const LAYOUT_ORIENTATION_KEY: &str = "layout.orientation";
pub(crate) const EXIT_BEHAVIOR_KEY: &str = "exit.behavior";
pub(crate) const HOURLY_RATE_MODE_KEY: &str = "hourly_rate.mode";
pub(crate) const HOURLY_RATE_DEFAULT_SYMBOL_KEY: &str = "hourly_rate.default_symbol";
pub(crate) const HOURLY_RATE_DEFAULT_RATE_KEY: &str = "hourly_rate.default_rate";

pub(crate) fn encode_segment_visibility(v: SegmentVisibility) -> String  // hh:mm:ss | mm:ss | hh:mm
pub(crate) fn decode_segment_visibility(text: &str) -> Option<SegmentVisibility>  // via SegmentVisibility::new
pub(crate) fn encode_rate_mode(enabled: bool) -> String                  // "true" | "false"
pub(crate) fn decode_rate_mode(text: &str) -> Option<bool>               // strict, no trimming/case folding
pub(crate) fn encode_rate_amount(rate: HourlyRate) -> String             // rate.amount().to_string()
pub(crate) fn decode_rate_amount(text: &str) -> Option<HourlyRate>       // f64 parse + HourlyRate::new
// orientation: delegates to LayoutOrientation::parse/as_str
// exit: delegates to ExitBehavior::parse/as_str (codec lives on the enum, moved unchanged)
// symbol: encode = to_string(); decode = validate via HourlyRateDefaults::new(text, 0.0).map(|d| d.symbol().to_string())
```

### 3.7 `src/settings/portable_settings.rs` (~130 lines) — owns D1/D2

Public surface: `PORTABLE_SETTINGS_FILE_NAME`, `APPDATA_ENV_NAME`, `resolve_settings_file` (all `pub`, used by `main.rs`). Private surface: `PORTABLE_FORMAT_VERSION = "1"`, `APP_DIR_NAME = "TempusDeck"`, temp-path helper, parse/encode/read/write.

```rust
pub fn resolve_settings_file(exe_directory: Option<&Path>, appdata_env: Option<&str>) -> PathBuf

pub(crate) fn read_portable_fields(path: &Path) -> Vec<(String, String)>
// NotFound -> empty (silent); other io error -> eprintln!("Failed to read portable settings: {error}") + empty;
// then parse_portable_text; None (bad version) -> empty.

pub(crate) fn parse_portable_text(text: &str) -> Option<Vec<(String, String)>>
// FIRST line must be exactly "version=1"; else None. Then split each line at the FIRST '=';
// lines without '=' and blank lines are skipped; value taken verbatim; \r trimmed at line end.

pub(crate) fn write_portable_snapshot(path: &Path, settings: &AppSettings) -> Result<(), std::io::Error>
// create_dir_all(parent) -> write full canonical text to temp_path_for(path) -> rename(temp, path);
// on failure: best-effort remove_file(temp), propagate error.

fn temp_path_for(path: &Path) -> PathBuf   // <file_name>.tmp sibling
fn encode_portable_text(settings: &AppSettings) -> String
// "version=1\n" + the six keys in the pinned D1 order, LF-separated, trailing newline after the last line.
```

### 3.8 `src/settings/app_settings_store.rs` (~140 lines)

```rust
#[derive(Debug)]
pub enum SettingsError {
    PortableRead?  — NO (per D2/D3, portable reads are non-fatal; do NOT add this variant)
    PortableWrite(std::io::Error),
    DatabaseRead(StorageError),
    DatabaseWrite(StorageError),
}
impl Display for SettingsError {  /* exact texts in D4.6 */ }
impl std::error::Error for SettingsError { /* source() delegates */ }

pub struct AppSettingsStore {
    repository: SettingsRepository,   // private
    portable_path: PathBuf,           // private
    settings: AppSettings,            // private
}

impl AppSettingsStore {
    /// The ONLY production settings load. Order: portable read (non-fatal) →
    /// six DB gets (fatal on error) → per-field resolution (file > DB > default)
    /// → cached snapshot. ZERO writes at boot (D3.4).
    pub fn boot(repository: SettingsRepository, portable_path: PathBuf) -> Result<Self, SettingsError>

    /// Cached frame accessor; never touches SQLite or the file.
    pub(crate) fn settings(&self) -> &AppSettings

    /// The single save mutation (D4): clone cache → apply granular update →
    /// write file (fail = PortableWrite, cache untouched) → six DB sets
    /// (fail = DatabaseWrite, cache untouched) → commit cache.
    pub(crate) fn update(&mut self, update: SettingsUpdate) -> Result<(), SettingsError>
}
// private helpers: read_db_values(&repository) -> Result<DatabaseSettingsValues, StorageError>
//   (a private six-Option struct), resolve_parts(&file_fields, &db_values) -> AppSettingsParts
//   (uses a generic `first_valid(file, db, default)` pick helper), field_value(&fields, key) (LAST duplicate wins)
#[cfg(test)] #[path = "app_settings_store_tests.rs"] mod tests;
```

The `#[path]` test module is a child of this file, so it may destructure the private fields (`let AppSettingsStore { repository, portable_path, settings } = store;`) exactly like `exit_behavior_tests.rs` does today — this is how cached-read isolation and the `PRAGMA query_only` write-failure injection (§11) are tested without widening visibility.

---

## 4. `app/` integration

### 4.1 `src/app/tab_action.rs` (NEW, ~70 lines) — mandatory extraction (spec R15)

Receive the existing `TabAction` enum from `tabs.rs` verbatim (all seven existing variants unchanged) and add exactly one variant:

```rust
pub enum TabAction {
    CreateTimer { initial_segments: OffsetSegments },
    Apply { timer_id: i64, action: TimerAction },
    OpenInfo { timer_id: i64 },
    SaveTimerDetails { update: TimerDetailsUpdate },
    RemoveHistoryTimer { timer_id: i64 },
    OpenHistoryRestoreDialog,
    RestoreRemovedHistoryTimers,
    /// One granular settings change; the payload is a copy captured at click
    /// time (spec R10). Persisted by the drain through AppState, never inline.
    UpdateSettings { update: SettingsUpdate },
}
```

`src/app/tabs.rs` then declares `pub(crate) use tab_action::TabAction;` so every existing `super::tabs::TabAction` path (`action_drain.rs`, `timer_card.rs`, shell) keeps resolving. `src/app/mod.rs` adds `mod tab_action;` (private module). `app/mod.rs` must NOT publicly re-export renderers/session/debounce internals.

### 4.2 `src/app/settings_session.rs` (NEW, ~110 lines) — egui-free shell-session state

Owned by `TempusDeckApp` (NOT `AppState`, NOT egui memory), created once in `with_state` from the booted canonical hourly defaults; survives tab switches and mode hide/show for the process (spec R9).

```rust
pub(crate) struct SettingsSession {
    symbol_draft: String,   // raw editor text; may be invalid/dirty
    rate_draft: f64,        // always a valid amount (widget parser rejects invalid input; drag range clamps ≥ 0)
    save_error: Option<String>,
}

impl SettingsSession {
    pub(crate) fn new(defaults: &HourlyRateDefaults) -> Self
    pub(crate) fn symbol_draft(&self) -> &str
    pub(crate) fn rate_draft(&self) -> f64
    pub(crate) fn set_symbol_draft(&mut self, text: String)
    pub(crate) fn set_rate_draft(&mut self, value: f64)
    /// Ok(canonical candidate) when both drafts validate; None otherwise.
    pub(crate) fn defaults_candidate(&self) -> Option<HourlyRateDefaults>
    pub(crate) fn defaults_are_valid(&self) -> bool   // defaults_candidate().is_some()
    pub(crate) fn error(&self) -> Option<&str>
    pub(crate) fn record_error(&mut self, text: String)
    pub(crate) fn clear_error(&mut self)
    /// Only a successful HourlyRateDefaults save reaches this: both drafts
    /// adopt the canonical saved values (spec R9).
    pub(crate) fn reconcile_defaults(&mut self, canonical: &HourlyRateDefaults)
}
#[cfg(test)] #[path = "settings_session_tests.rs"] mod tests;
```

Dirty comparison: the renderer compares `session.defaults_candidate()` against the cached `app_state.settings().hourly_rate_defaults()` via derived `PartialEq` on `HourlyRateDefaults` (trimmed symbol + rate amount). Unsaved drafts never alter `AppSettings`, the close flow, timer cards, SQLite or the file.

### 4.3 `src/app/app_state/settings.rs` (NEW private child, ~20 lines)

```rust
use crate::settings::{AppSettings, SettingsError, SettingsUpdate};
use super::AppState;

impl AppState {
    /// Cached boot read; never queries SQLite or the file after boot (R12).
    pub(crate) fn settings(&self) -> &AppSettings { self.settings_store.settings() }
    /// Delegates the dual save to the unified store; no timer reload.
    pub(crate) fn update_settings(&mut self, update: SettingsUpdate) -> Result<(), SettingsError> {
        self.settings_store.update(update)
    }
}
```

`src/app/app_state.rs` changes (keeps ≤ 200 lines — only renames + one decl):
- Field rename: `exit_behavior_store: ExitBehaviorStore` → `settings_store: AppSettingsStore`.
- Import change: `use super::exit_behavior::ExitBehaviorStore;` → `use crate::settings::AppSettingsStore;`.
- `AppState::new` mapping: `settings_store: sources.settings_store`.
- Add `mod settings;` beside the other child decls.

### 4.4 `src/app/exit_behavior.rs` (restructured, ~40 lines)

The `ExitBehavior` enum, its codec and `ExitBehaviorStore` MOVE OUT (to `settings/` and deletion respectively). The file keeps ONLY the pure close-directive matrix plus a re-export so shell children keep their existing import paths:

```rust
use crate::settings::ExitBehavior;   // (moved type)

/// Re-export so `super::exit_behavior::ExitBehavior` paths in the shell children
/// keep working unchanged (tempus_deck_app.rs, exit.rs, app_state/exit_behavior.rs).
pub(crate) use crate::settings::ExitBehavior;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ExitDirective { CloseDirectly, ShowConfirmation, PauseRunningAndClose, StopRunningAndClose }

impl ExitBehavior {
    /// The only option/running decision table used by the shell (unchanged).
    pub(crate) fn close_directive(self, has_running_timers: bool) -> ExitDirective { /* unchanged */ }
}
#[cfg(test)] #[path = "exit_behavior_tests.rs"] mod tests;
```

`src/app/exit_behavior_tests.rs` is trimmed to the directive-matrix test only (`close_directive_covers_running_and_no_running_matrix`, keeping the full 4×2 matrix per spec R18.3). The codec/store tests move to `src/settings/exit_behavior_tests.rs` (codec) and `app_settings_store_tests.rs` (boot/save semantics).

`src/app/app_state/exit_behavior.rs` child: the accessor delegates to the unified store:

```rust
pub(crate) fn exit_behavior(&self) -> ExitBehavior {
    self.settings_store.settings().exit_behavior()
}
```

`src/app/mod.rs`: REMOVE `pub use exit_behavior::ExitBehaviorStore;` (the only re-export deletion); `mod exit_behavior;` stays (the directive matrix is still needed by the shell's exit child).

### 4.5 `src/app/window_sizing.rs` — shared orientation (spec decision 3)

Replace the enum definition with the alias; every existing sizing formula, test and shell call site keeps using `WindowOrientation` unchanged:

```rust
pub use crate::settings::LayoutOrientation as WindowOrientation;
```

Delete the local `pub enum WindowOrientation` and its `#[allow(dead_code)]` on `Horizontal` (both variants are now genuinely used through the codec + sizing formulas, so no dead code remains). Nothing else in the file changes.

### 4.6 `src/app/debounce/settings.rs` (NEW private child, ~90 lines) — five independent gates (R16)

`src/app/debounce.rs` gains ONLY (keeping ≤ 200): `mod settings;`, `use self::settings::SettingsGates;`, one field `settings_gates: SettingsGates,` in the struct, and `settings_gates: SettingsGates::new(),` in BOTH `new()` and `#[cfg(test)] with_now_fn()`.

The child defines the gates struct and the ten `impl DebounceClock` methods (child modules can access the parent's private `now_fn`/`gate_open`):

```rust
use std::time::Instant;
use super::DebounceClock;

pub(super) struct SettingsGates {          // all fields private, all None at construction
    segment_visibility_last_used: Option<Instant>,
    layout_orientation_last_used: Option<Instant>,
    exit_behavior_setting_last_used: Option<Instant>,
    hourly_rate_mode_last_used: Option<Instant>,
    hourly_rate_defaults_last_used: Option<Instant>,
}
impl SettingsGates { pub(super) fn new() -> Self { /* five None fields */ } }

impl DebounceClock {
    pub fn allow_segment_visibility(&self) -> bool          //  ...same optional-Instant pattern as allow_pause_all
    pub fn mark_segment_visibility_used(&mut self)
    pub fn allow_layout_orientation(&self) -> bool
    pub fn mark_layout_orientation_used(&mut self)
    pub fn allow_exit_behavior_setting(&self) -> bool       // DISTINCT from allow_exit_close / allow_exit_cancel
    pub fn mark_exit_behavior_setting_used(&mut self)
    pub fn allow_hourly_rate_mode(&self) -> bool
    pub fn mark_hourly_rate_mode_used(&mut self)
    pub fn allow_hourly_rate_defaults(&self) -> bool
    pub fn mark_hourly_rate_defaults_used(&mut self)
}
#[cfg(test)] #[path = "settings_tests.rs"] mod settings_tests;   // -> src/app/debounce/settings_tests.rs
```

All five reuse the parent's private 300 ms `DEBOUNCE_WINDOW`/`gate_open`; no sentinel timer id, no new `DebounceAction` key; gate expiry animation is forbidden (no periodic repaint added).

### 4.7 `src/app/action_drain/settings.rs` (NEW private child, ~45 lines) — the settings drain arm (R10)

`src/app/action_drain.rs` gains ONLY: `mod settings;`, two param fields, one match arm `TabAction::UpdateSettings { update } => self.drain_settings_update(update),`. The param object becomes:

```rust
pub struct ActionDrain<'a> {
    pub app_state: &'a mut AppState,
    pub initial_time_draft: &'a mut InitialTimeDraft,
    pub info_windows: &'a mut InfoWindows,
    pub history_restore_dialog: &'a mut HistoryRestoreDialogState,
    pub settings_session: &'a mut SettingsSession,   // NEW
    pub exit_behavior: &'a mut ExitBehavior,         // NEW — the shell's cached copy, refreshed on success
}
```

The child implements (no clock read, no timer-list/repository access, no defensive reload, no retry):

```rust
impl ActionDrain<'_> {
    /// R10: success AND failure both contribute true (R17): success changes
    /// resolved state, failure changes the inline error. Queue order is
    /// preserved by the existing drain loop; granular candidates apply in order.
    fn drain_settings_update(&mut self, update: SettingsUpdate) -> bool {
        let updates_defaults = matches!(update, SettingsUpdate::HourlyRateDefaults(_));
        let outcome = self.app_state.update_settings(update);
        match outcome {
            Ok(()) => self.handle_settings_success(updates_defaults),
            Err(error) => self.handle_settings_failure(error),
        }
        true
    }
    fn handle_settings_success(&mut self, updates_defaults: bool) {
        *self.exit_behavior = self.app_state.exit_behavior();   // R4: refresh the shell copy, no close-time DB read
        self.settings_session.clear_error();
        if updates_defaults {
            self.settings_session
                .reconcile_defaults(self.app_state.settings().hourly_rate_defaults()); // ONLY defaults reconcile drafts
        }
    }
    fn handle_settings_failure(&mut self, error: SettingsError) {
        self.settings_session.record_error(error.to_string());  // full typed error text; cache/drafts/exit copy untouched
    }
}
```

Declares `#[cfg(test)] #[path = "settings_tests.rs"] mod settings_tests;` → `src/app/action_drain/settings_tests.rs`. Its fixtures reuse the parent's private `pause_all_test_helpers` module via `use super::pause_all_test_helpers;` (child modules reach ancestor-private items).

### 4.8 `src/app/settings_tab.rs` (NEW, ~110 lines) — section host (R1)

```rust
pub struct SettingsTabView<'a> {
    pub app_state: &'a AppState,
    pub session: &'a mut SettingsSession,
    pub debounce: &'a mut DebounceClock,
    pub actions: &'a mut Vec<TabAction>,
}
```

`show` renders ONE vertical `egui::ScrollArea` (selector row stays outside — it is `tabs.rs`'s job) with the fixed R1 order:

```rust
egui::ScrollArea::vertical().show(ui, |scroll| {
    self.render_time_display_section(scroll);      // delegates to SettingsChoiceControls
    scroll.add_space(style::SETTINGS_SECTION_SPACING);
    self.render_layout_section(scroll);
    scroll.add_space(style::SETTINGS_SECTION_SPACING);
    self.render_exit_behavior_section(scroll);
    scroll.add_space(style::SETTINGS_SECTION_SPACING);
    self.render_hourly_rate_section(scroll);       // delegates to SettingsHourlyRate
    self.render_error_row_if_present(scroll);      // spacing BEFORE it only when present
    scroll.add_space(style::SETTINGS_SECTION_SPACING);
    self.render_about_section(scroll);             // ALWAYS last
});
```

- Section label style (exact, all four sections): `ui.add(egui::Label::new(egui::RichText::new("<label>").strong()))` — strong default-Body (18pt). Labels: `Time display`, `Layout`, `Exit behavior`, `Hourly rate`, `About`. No inner `Settings` heading, no other heading anywhere.
- Error row (exact): when `session.error()` is `Some(text)` → `scroll.add_space(style::SETTINGS_SECTION_SPACING);` then `scroll.colored_label(scroll.visuals().error_fg_color, format!("Settings save error: {text}"))`. Never steals focus, no modal, no retry.
- About section (exact, R6):

```rust
fn render_about_section(&self, ui: &mut egui::Ui) {
    ui.add(egui::Label::new(egui::RichText::new("About").strong()));
    let version_text = format!("TempusDeck v{}", env!("CARGO_PKG_VERSION"));
    ui.add(egui::Label::new(version_text).wrap_mode(egui::TextWrapMode::Extend));
}
```

No hard-coded version, no second About line, no editor/button/link. Untested renderer by design (§8 convention).

### 4.9 `src/app/settings_choice_controls.rs` (NEW, ~150 lines) — time display / layout / exit rows (R2–R4)

```rust
pub struct SettingsChoiceControls<'a> {
    pub settings: &'a AppSettings,                 // cached snapshot read per frame
    pub session: &'a mut SettingsSession,
    pub debounce: &'a mut DebounceClock,
    pub actions: &'a mut Vec<TabAction>,
}
```

**Time display row** — one `horizontal_wrapped` row, exact order: checkbox `Show HH (hours)`, read-only Body text `MM (minutes) is always shown`, checkbox `Show SS (seconds)`.
- Invariant enabled matrix (§3.2 of the spec) behind named helpers (single-section conditions rule — the composition lives in a return expression, never in an `if`):

```rust
fn hours_control_enabled(visibility: SegmentVisibility) -> bool { visibility.shows_seconds() }
fn seconds_control_enabled(visibility: SegmentVisibility) -> bool { visibility.shows_hours() }
// per control (self + 1 arg each):
fn hours_toggle_enabled(&self, visibility: SegmentVisibility) -> bool {
    self.debounce.allow_segment_visibility() && hours_control_enabled(visibility)
}   // seconds_toggle_enabled mirrors with allow_segment_visibility() && seconds_control_enabled(...)
```

- Checkbox rendering: read `let mut show_hours = visibility.shows_hours();` → `ui.add_enabled(self.hours_toggle_enabled(visibility), egui::Checkbox::new(&mut show_hours, "Show HH (hours)"))`. A disabled sole-visible checkbox is visibly checked and unavailable; the hidden one stays enabled (default `add_enabled` visuals).
- Accepted-change flow (exact order per R16: gate → `add_enabled` → validation → mark → clear error → queue):

```rust
if response.clicked() {
    let candidate = SegmentVisibility::new(show_hours, visibility.shows_seconds());
    if let Ok(new_visibility) = candidate {          // UI prevents Err; domain type is the second guard (R2)
        self.debounce.mark_segment_visibility_used();
        self.session.clear_error();
        self.actions.push(TabAction::UpdateSettings {
            update: SettingsUpdate::SegmentVisibility(new_visibility),
        });
    }
}
```

**Layout row** — one `horizontal_wrapped` radio row: `Vertical list` then `Horizontal list`, mapped to `LayoutOrientation::Vertical`/`Horizontal`. Pattern for each radio (two radio buttons; the same helper renders both):

```rust
let selected = cached == candidate_orientation;
let response = ui.add_enabled(
    self.debounce.allow_layout_orientation(),
    egui::RadioButton::new(selected, "Vertical list"),
);
let changes_orientation = response.clicked() && !selected;   // && in an assignment, single-section if
if changes_orientation {
    self.debounce.mark_layout_orientation_used();
    self.session.clear_error();
    self.actions.push(TabAction::UpdateSettings {
        update: SettingsUpdate::LayoutOrientation(candidate_orientation),
    });
}
```

Clicking the already-selected value queues nothing. Task 1 does NOT assign the shell's private `orientation`, does not call `fit_window_to_content`, changes no scroll direction/minimum/viewport command, and rearranges no tab (R3).

**Exit behavior row** — one `horizontal_wrapped` radio row in the exact R1 order with the exact labels: `Close directly` (→ `Close`), `Notify before close` (→ `Notify`, default), `Pause all running timers` (→ `PauseAll`), `Stop all running timers` (→ `StopAll`). Gate: `allow_exit_behavior_setting` (independent from the exit-modal Close/Cancel gates). Same accepted-change pattern as the orientation radios (`SettingsUpdate::ExitBehavior(...)`). The close flow itself is untouched; the drain refreshes the shell's cached copy on success (R4).

### 4.10 `src/app/settings_hourly_rate.rs` (NEW, ~140 lines) — mode + defaults (R5)

```rust
pub struct SettingsHourlyRateView<'a> {
    pub settings: &'a AppSettings,
    pub session: &'a mut SettingsSession,
    pub debounce: &'a mut DebounceClock,
    pub actions: &'a mut Vec<TabAction>,
}
```

Behavior constants live HERE (not in `style.rs` — they are behavior, not visual tokens):

```rust
const HOURLY_RATE_DECIMALS: usize = 2;
const HOURLY_RATE_DRAG_SPEED: f64 = 0.25;
```

- **Mode checkbox** `Enable hourly rate mode`: enabled by `allow_hourly_rate_mode` only; on accepted click → `mark_hourly_rate_mode_used()` → `session.clear_error()` → queue `SettingsUpdate::HourlyRateMode(new_enabled)`. While disabled, hide symbol editor, rate editor and Save button entirely; their stored values and drafts are retained; no timer field changes.
- **Symbol editor** (shown only while enabled): `let label = ui.label("Default money symbol");` then

```rust
ui.add(
    egui::TextEdit::singleline(self.session.set_symbol_draft_slot())  // see note below
        .desired_width(ui.available_width())
        .labelled_by(label.id),
);
```

  Draft access during rendering: renderers mutate the draft through `session.set_symbol_draft(text)` — pin the concrete pattern: the renderer keeps a local `let mut draft = self.session.symbol_draft().to_string();`, renders `TextEdit::singleline(&mut draft)`, and afterwards calls `self.session.set_symbol_draft(draft);`. (This avoids a `&mut` aliasing problem inside the closure and keeps the session API at simple setters. Use the same pattern for the rate.)
- **Rate editor** (shown only while enabled): `let label = ui.label("Default hourly rate");` then a `DragValue` over a local `let mut rate = self.session.rate_draft();`:

```rust
ui.add(
    egui::DragValue::new(&mut rate)
        .fixed_decimals(HOURLY_RATE_DECIMALS)
        .speed(HOURLY_RATE_DRAG_SPEED)
        .range(0.0..=f64::MAX)
        .update_while_editing(false)
        .custom_parser(parse_rate_text)
        .labelled_by(label.id),
);
// then: self.session.set_rate_draft(rate);
```

  with the module-private parser:

```rust
fn parse_rate_text(text: &str) -> Option<f64> {
    text.parse::<f64>().ok().filter(|value| HourlyRate::new(*value).is_ok())
}
```

  so negative/NaN/infinite/empty/malformed text can never enter the draft. [Tripwire: spec R5 mandates `labelled_by` on BOTH editors. `TextEdit::labelled_by` exists in egui 0.31.1; if `DragValue::labelled_by` does NOT exist in the pinned 0.31.1 API, STOP and return to the planner — do not silently substitute another association mechanism.]
- **Save button** (shown only while enabled), exact label `Save hourly rate defaults`, enabled predicate behind a named method (self + 1 arg):

```rust
fn save_defaults_enabled(&self, cached: &HourlyRateDefaults) -> bool {
    self.debounce.allow_hourly_rate_defaults()
        && self.session.defaults_are_valid()
        && self
            .session
            .defaults_candidate()
            .is_some_and(|candidate| candidate != *cached)
}
```

  On accepted click: `mark_hourly_rate_defaults_used()` → `session.clear_error()` → queue `SettingsUpdate::HourlyRateDefaults(candidate)` where `candidate` is the cloned validated `HourlyRateDefaults` taken from `self.session.defaults_candidate().unwrap()` (guarded by the enabled predicate, so the unwrap is unreachable-in-practice; if this reads badly, restructure as `if let Some(candidate) = self.session.defaults_candidate() { ... queue ... }` with the whole body behind `if response.clicked() && self.save_defaults_enabled(cached)` assigned to a local boolean first — single-section `if` preserved).
- Editing, dragging, Enter, focus loss, mode toggling and tab switching queue NOTHING; only Save is gated; editors never mark a gate (R5/R16).

### 4.11 `src/app/tabs.rs` edits

- Delete the `TabAction` enum (moved to `tab_action.rs`), add `pub(crate) use tab_action::TabAction;`.
- `TabView` gains `pub settings_session: &'a mut SettingsSession,`.
- `render_settings_tab` becomes `&mut self` and delegates:

```rust
fn render_settings_tab(&mut self, ui: &mut egui::Ui) {
    let mut view = SettingsTabView {
        app_state: self.app_state,
        session: self.settings_session,
        debounce: self.debounce,
        actions: self.actions,
    };
    view.show(ui);
}
```

- `render_cards` passes the cached visibility into every card (Running AND History — both go through this one renderer):

```rust
let mut card = TimerCard {
    stored_timer,
    now: self.now,
    segment_visibility: self.app_state.settings().segment_visibility(),
    debounce: &mut *self.debounce,
    actions: &mut *self.actions,
};
```

- The placeholder `ui.label("Settings (implemented in Wave 5).");` is deleted.

### 4.12 `src/app/timer_card.rs` edits

- Param object gains `pub segment_visibility: SegmentVisibility,`.
- The elapsed formatting call switches from `SegmentVisibility::all_visible()` to `self.segment_visibility` (the `format_hhmmss(seconds, visibility)` call site in the elapsed renderer). Buttons, dates, ordering and all style metrics unchanged. The `--:--:--` error placeholder stays unchanged in every visibility state.

### 4.13 `src/app/tempus_deck_app.rs` edits (keeps ≤ 200)

- Field: `settings_session: SettingsSession,` (after `exit_behavior`).
- `with_state` (signature stays `(creation_context, app_state)` — exactly two arguments):

```rust
let exit_behavior = app_state.exit_behavior();
let settings_session = SettingsSession::new(app_state.settings().hourly_rate_defaults());
// ... orientation stays WindowOrientation::Vertical in Task 1 REGARDLESS of the stored value (R3/R14)
```

- `drain_actions` constructs the extended `ActionDrain` (disjoint field borrows):

```rust
let mut drain = ActionDrain {
    app_state: &mut self.app_state,
    initial_time_draft: &mut self.initial_time_draft,
    info_windows: &mut self.info_windows,
    history_restore_dialog: &mut self.history_restore_dialog,
    settings_session: &mut self.settings_session,
    exit_behavior: &mut self.exit_behavior,
};
```

- Import: `use super::settings_session::SettingsSession;`.
- Frame order, the two post-drain repaint sites, `on_exit`, and all existing modal/drain logic unchanged. The settings success/failure repaint classification arrives purely through `drain`'s return value — the shell code does not change for it.

### 4.14 `src/app/style.rs` — exactly one new token (R7)

```rust
/// Vertical gap between the Settings tab's fixed sections (error and About blocks
/// included). Pinned by R7 of the 20261217 Task 1 frontend spec.
pub const SETTINGS_SECTION_SPACING: f32 = 12.0;
```

No other style change; no per-control style override; error color comes from `ui.visuals().error_fg_color` (the established error foreground).

### 4.15 `src/app/boot_error.rs` — typed extension (R14)

```rust
#[derive(Debug)]
pub enum BootError { DataDir(std::io::Error), Storage(StorageError), Timezone(GetTimezoneError), Settings(SettingsError) }
// Display arm: BootError::Settings(error) => write!(formatter, "settings failure: {error}")
// source arm: Some(error)
impl From<SettingsError> for BootError { BootError::Settings(error) }
```

Import `use crate::settings::SettingsError;`.

### 4.16 `src/app/mod.rs`

- ADD (private): `mod settings_choice_controls;`, `mod settings_hourly_rate;`, `mod settings_session;`, `mod settings_tab;`, `mod tab_action;`.
- REMOVE: `pub use exit_behavior::ExitBehaviorStore;`.
- Keep every existing private `mod`/re-export; update the module-map doc comment to mention the settings modules. Nothing else becomes public.

---

## 5. Boot wiring in `src/main.rs` (R14 — exact slot)

`main.rs` import changes:

```rust
use tempusdeck::app::{
    boot_data_dir, launch_size, now_unix, AppState, AppStateSources, BootError, CheckpointStore,
    LaunchInput, TempusDeckApp, TimerCounts, WindowGeometryStore, DATABASE_FILE_NAME,
};   // ExitBehaviorStore import REMOVED
use tempusdeck::settings::{resolve_settings_file, AppSettingsStore, APPDATA_ENV_NAME};
```

`boot_app_state` chain (the third settings connection takes the SAME slot/pattern the old exit connection used — between geometry and checkpoint):

```text
data dir → database path → timer connection/repository
→ settings connection/repository (1st) → WindowGeometryStore::new            [unchanged]
→ app-settings connection/repository (2nd, independent connection)
→ portable path resolution (current_exe parent + APPDATA, per D2)
→ AppSettingsStore::boot(app_settings_repository, portable_settings_path)     [replaces ExitBehaviorStore::new — removed, not duplicated later]
→ checkpoint connection/repository → CheckpointStore::new(repo, now_unix())   [unchanged]
→ machine timezone → AppStateSources { repository, window_geometry_store, settings_store, checkpoint_store, machine_timezone, database_path } → AppState::new
→ eframe::run_native → TempusDeckApp::with_state(creation_context, app_state)
```

`src/app/app_state_sources.rs`: rename field `exit_behavior_store: ExitBehaviorStore` → `settings_store: AppSettingsStore` (import `use crate::settings::AppSettingsStore;`). DTO stays logic-free.

All portable path resolution and reads complete before `AppState::new`/`run_native`; no lazy post-window load, no per-frame recovery read (R14/R12). The former standalone `ExitBehaviorStore` boot site is REMOVED, not duplicated.

---

## 6. Test plan (egui-free, `#[path]` modules, in-memory SQLite, no wall clock)

All new test modules follow the established conventions: declared via `#[cfg(test)] #[path = "..."]` from their production owner; real in-memory SQLite via `Connection::open_in_memory()`; injected `Instant` fake clock for gates; injected `UnixSeconds` where time matters; every touched test file ≤ 200 lines, every test body ≤ 50 lines, depth ≤ 2.

### 6.1 Settings-module tests (`src/settings/`)

1. **`app_settings_tests.rs`** (declared from `app_settings.rs`):
   - `default_settings_are_exact` — all visible, Vertical, Notify, mode false, symbol `¤`, rate amount `0.0` (R18.1).
   - `settings_update_application_is_granular` — each of the five variants changes ONLY its own field on a `default()` + `apply_update` candidate (R18.7).
   - `cloned_snapshot_is_independent` — mutating a clone never changes the source (Clone semantics guard for the drain's candidate flow).
2. **`layout_orientation_tests.rs`** — `default_orientation_is_vertical`; `orientation_codec_is_strict` (both values round trip; `""`, `Vertical`, `VERTICAL`, ` vertical`, `vertical\n`, `horizontal `, `other` all `None`).
3. **`exit_behavior_tests.rs`** (settings copy; the moved codec tests) — `default_and_codec_are_exact` (all four values + `as_str`), `parse_rejects_noncanonical_values` (the exact rejection list from the old app test: `""`, `"unknown"`, `"Notify"`, `"NOTIFY"`, `"notify "`, `" notify"`, `"notify\n"`, `"pause-all"`). (The directive-matrix test STAYS in `src/app/exit_behavior_tests.rs`.)
4. **`hourly_rate_defaults_tests.rs`** — `default_symbol_and_rate_are_exact` (`¤`, `0.0`); `symbol_is_trimmed_and_canonical` (`" ¤ " → "¤"`); `empty_symbol_rejected`; `control_character_symbols_rejected` (`"a\u{7}b"`, `"a\nb"`, `"a\tb"`); `unicode_generic_symbols_accepted` (`"¤"`, `"€"`, `"¥"`); `zero_and_decimal_rates_accepted` (0.0, 25.5); `negative_nan_infinite_rates_rejected` (through `HourlyRate`); `derived_equality_is_trimmed_symbol_and_amount` (dirty-comparison basis: `" ¤ "`+0.0 equals `¤`+0.0; differs on amount).
5. **`settings_codec_tests.rs`** — `segment_codec_round_trips_every_valid_state_and_rejects_both_hidden` (`hh:mm:ss`/`mm:ss`/`hh:mm` round trip; `""`, `"mm"`, `"MM:SS"`, `" mm:ss "`, `"hh:mm:ss:ff"`, `unknown` rejected; `SegmentVisibility::new(false, false)` asserted `Err(TimeError::BothSegmentsHidden)`); `rate_mode_codec_is_strict` (`"true"`/`"false"` round trip; `"True"`, `"1"`, `" true"`, `""` rejected); `rate_amount_codec_canonicalizes` (`25.5 → "25.5"`, `0.0 → "0"`; `"−1"`, `"NaN"`, `"inf"`, `""` rejected); `logical_keys_are_exact` (the six constants match the R11 table verbatim).
6. **`portable_settings_tests.rs`** (declared from `portable_settings.rs`) — real file IO in unique `target/settings-tests/` subdirs (R19.8), each test creating its own directory (see the uniqueness helper below) and calling `std::fs::remove_dir_all` on it at the end:
   - `resolve_prefers_exe_directory` (Some(exe_dir) → exe path);
   - `resolve_falls_back_to_appdata_tempusdeck` (exe `None`, appdata `Some("C:\\fake")` → `C:\fake\TempusDeck\tempusdeck-settings.txt`);
   - `resolve_blank_appdata_falls_back_to_current_directory` (both ways: `None` and `Some("   ")` → `./tempusdeck-settings.txt`);
   - `parse_accepts_canonical_file_and_crlf` (LF and CRLF variants yield identical fields);
   - `parse_rejects_missing_or_unknown_version_header` (first line `layout.orientation=...` → `None`; `version=2` → `None`; empty file → `None`);
   - `parse_ignores_unknown_keys_and_malformed_lines`;
   - `parse_duplicate_keys_last_wins`;
   - `parse_value_may_contain_equals_sign` (symbol `=` and `a=b` survive);
   - `write_read_round_trip_full_snapshot` (write a non-default `AppSettings`, read back, all six fields match);
   - `write_replaces_previous_snapshot_completely` (write default then a fully different snapshot; the file contains no stale line).

   Uniqueness helper pinned for every real-file test in the crate (no external temp crate, no system temp dir):

```rust
fn unique_settings_directory() -> PathBuf {
    static NEXT_ID: AtomicUsize = AtomicUsize::new(0);
    let id = NEXT_ID.fetch_add(1, Ordering::SeqCst);
    let directory = PathBuf::from("target/settings-tests")
        .join(format!("test-{}-{}", std::process::id(), id));
    std::fs::create_dir_all(&directory).unwrap();
    directory
}
```

7. **`app_settings_store_tests.rs`** (child of `app_settings_store.rs`; may destructure private fields) — real in-memory SQLite + portable files under `target/settings-tests/`:
   - `empty_sources_boot_yields_exact_defaults_and_writes_nothing` — boot with an empty DB and a path to a nonexistent file: `settings()` equals defaults; assert `repository.get(TIME_SEGMENT_VISIBILITY_KEY)` (and the other five) are `None` and no file exists → proves D3.4's no-materialization rule.
   - `every_granular_update_round_trips_and_writes_both_backends` — for each of the five updates: boot, `update(...)`, assert cache changed; destructure the store, assert all six DB rows hold the full resolved snapshot; read the portable file and assert all six keys present with the new value; boot a second store over the same repository + file and assert reconstruction.
   - `cached_read_is_isolated_after_boot` — boot, then (via the destructured private `repository`) `set` a raw row directly, assert `settings()` unchanged until reconstruction (R19.3).
   - `portable_file_wins_per_field_over_db` — seed DB with one value and the file with a DIFFERENT value for the same field; boot; the file value wins (R19.4/D3).
   - `db_supplies_fields_the_file_lacks_and_defaults_fill_the_rest` — file with only `exit.behavior=stop_all`, DB with only `layout.orientation=horizontal`; resolved = file-exit + DB-orientation + defaults elsewhere; in particular the DB `exit.behavior` is absent and NO `notify` row is written (the no-premature-overwrite proof).
   - `malformed_file_falls_back_to_db` (wholesale-rejected file → DB/defaults).
   - `db_read_failure_at_boot_is_fatal` — prepare an in-memory `Connection`, run `PRAGMA query_only=ON` BEFORE `SettingsRepository::new`, boot → `Err(SettingsError::DatabaseRead)`.
   - `portable_write_failure_preserves_cache` — portable path pointing at an existing DIRECTORY (reliable IO failure even as root): `update` → `Err(SettingsError::PortableWrite)`, cache unchanged, DB rows unchanged.
   - `db_write_failure_preserves_cache_but_file_is_newer` — connection with `PRAGMA query_only=ON` wrapped in the repository, real portable path: `update` → `Err(SettingsError::DatabaseWrite)`; cache unchanged; the FILE contains the new snapshot; a fresh boot over the same file (fresh repository) resolves the new value → proves D4's file-first convergence.
   - `second_success_after_failure_rewrites_both_backends` — after the previous failure, a retry with a healthy repository writes DB rows too (recovery = next successful save).
   - `duplicate_keys_and_unknown_keys_survive_boot` (store-level D1 integration).

### 6.2 `app/` tests

8. **`src/app/settings_session_tests.rs`** (declared from `settings_session.rs`) — R18.6: `session_initializes_from_booted_defaults`; `dirty_candidate_matches_cached_defaults`; `invalid_drafts_are_not_a_candidate` (empty symbol → `defaults_are_valid() == false`); `reconcile_adopts_canonical_values` (trimmed symbol); `error_lifecycle_record_and_clear`; `drafts_survive_unrelated_operations` (a segment/orientation/exit/mode-shaped flow only touches error clearing — the drafts stay).
9. **`src/app/debounce/settings_tests.rs`** (declared from `debounce/settings.rs`) — R20, local fake-`Instant` fixture copied from the existing crash/exit test pattern (`DebounceClock::with_now_fn`):
   - one boundary test per gate: initially open, closed at 299 ms after its own mark, open at 300 ms (five tests or one parametrized-over-array test — pin the array form to stay within file caps);
   - `five_settings_gates_are_mutually_independent` (each of the 5×4 mark→allow pairs);
   - `settings_gates_are_independent_of_all_preexisting_gates` — closure array of the eight pre-existing global marks (`mark_creation_used`, both Restore marks, `mark_pause_all_used`, both crash marks, both exit-modal marks), asserted in BOTH directions;
   - `settings_marks_never_close_per_timer_transition_gates` — after all five settings marks, `allow(42, DebounceAction::Transition(TimerAction::Pause))` is still true; after `mark_used(42, Transition(Pause))` all five settings gates are still open.
10. **`src/app/action_drain/settings_tests.rs`** (declared from `action_drain/settings.rs`; fixtures via `use super::pause_all_test_helpers;` plus new local helpers) — R21.1–7:
    - `accepted_settings_updates_persist_and_require_repaint` — each update type drains `true`, changes only its cached field (`state.settings()` asserted via `AppState::settings()`), and leaves timer lists/event lists untouched;
    - `exit_behavior_success_refreshes_shell_copy_and_failure_preserves_it` — queue `ExitBehavior(StopAll)`, drain, assert the shell copy variable (held by the test) equals `StopAll` without any close-time DB read; then a store with `PRAGMA query_only` DB-failure leaves the copied value unchanged;
    - `settings_failure_records_error_and_requires_followup` — cache/drafts old, full `SettingsError::to_string()` recorded, no reload/retry (event lists and lists-by-state counts unchanged), drain returns `true`, a following empty drain returns `false` (no-self-loop witness);
    - `hourly_defaults_success_reconciles_only_defaults_drafts` — dirty drafts canonicalize on defaults success; a prior segment success does NOT touch drafts;
    - `hourly_mode_toggle_preserves_existing_timer_rates` — pre-seeded rated RUNNING and STOPPED timers (see the seeding helper below), enable then disable mode; assert ids, states, `timer().hourly_rate()` values, timestamps and COMPLETE event lists unchanged (V27);
    - `settings_actions_are_granular_in_queue_order` — two updates (e.g. `SegmentVisibility(hh:mm)` then `ExitBehavior(Close)`) drained together retain BOTH fields.

    **Rated-timer seeding helper** (rate cannot be set through `AppState::create_timer` — Task 1 must not change creation — so seed through the repository/domain directly, mirroring the reopen-recompute fixture style):

```rust
// in settings_tests.rs:
fn rated_state(amount: f64) -> (AppState, TimerRepository) — NO: sources() consumes the repository.
// Pinned pattern:
fn rated_state_with(amount: f64) -> AppState {
    let mut repository = test_helpers::in_memory_repository();
    let request = TimerStartRequest {
        name: None,
        comment: None,
        timezone: "Europe/Lisbon".to_string(),
        hourly_rate: Some(amount),
        initial_offset: InitialOffset::from_segments(test_helpers::zero_segments()).unwrap(),
    };
    let timer = Timer::start(request, UnixSeconds::new(1_000)).unwrap();
    repository.save(&timer).unwrap();
    AppState::new(test_helpers::sources(repository)).unwrap()
}
// For a stopped rated timer: save the running one, then state.apply(TimerTransition { ..., action: Stop, at }).
```

    **Drain struct literals in EXISTING test modules** (`action_drain_history_tests.rs`, `action_drain_exit_tests.rs`, `action_drain_pause_all_tests.rs`, `action_drain_repaint_tests.rs`): each constructs `ActionDrain { .. }` and MUST gain the two new fields. Pin the pattern per site: before the drain borrow, add

```rust
let mut settings_session = SettingsSession::new(state.settings().hourly_rate_defaults());
let mut exit_behavior_copy = state.exit_behavior();
// then in the struct literal:
settings_session: &mut settings_session,
exit_behavior: &mut exit_behavior_copy,
```

    (`SettingsSession` must be imported in each file: `use super::settings_session::SettingsSession;` — or via the re-export path used in `tempus_deck_app.rs`.) If the four-field `ActionDrain` is constructed inside a shared fixture helper, only that helper changes. The implementer greps `ActionDrain {` and fixes every construction site; no test assertion is weakened (R21.7).
11. **`src/app/app_state_test_helpers.rs` update** (fixture root): `in_memory_exit_behavior_store()` is REPLACED by:

```rust
pub(super) fn in_memory_settings_store() -> AppSettingsStore {
    let settings = SettingsRepository::new(Connection::open_in_memory()).unwrap();
    AppSettingsStore::boot(settings, fixture_portable_path()).unwrap()
}

pub(super) fn fixture_portable_path() -> PathBuf {
    unique_settings_directory().join("tempusdeck-settings.txt")   // shared helper per §6.1.6
}

pub(super) fn in_memory_settings_store_at(portable_path: PathBuf) -> AppSettingsStore { ... }
```

    and `sources(repository)` swaps `exit_behavior_store: in_memory_exit_behavior_store()` → `settings_store: in_memory_settings_store()`. Unique-per-call directories keep tests contamination-free (each store starts with a nonexistent file in its own directory; no cross-test file precedence leakage). Directories accumulate under the gitignored `target/settings-tests/` — acceptable (like build artifacts); tests that WRITE clean up their own directory.
12. **`src/app/exit_behavior_tests.rs` trim**: keep only `close_directive_covers_running_and_no_running_matrix` (full 4×2 matrix); delete the store/codec tests that moved to `src/settings/`.

---

## 7. Repaint classification (R17) — no shell change

The two existing post-drain call sites stay exactly two, in the same order. The drain's matrix gains exactly two rows: `UpdateSettings` success → `true`, `UpdateSettings` failure → `true` (success changes resolved state; failure changes the inline error). A following empty drain returns `false` (cannot busy-loop). Accepted segment updates therefore get their immediate follow-up for Running/History formatting; orientation updates do NOT rearrange anything in Task 1; mode/defaults updates render no timer cost anywhere in Task 1. No renderer/store/session requests repaint; no repaint is added for gate expiry, About, tab switching or ordinary frames.

---

## 8. Ordered work items (executed in 4.2)

Constraints that apply to EVERY item: ≤ 200 lines/file, ≤ 50 lines/method body, ≤ 2 args (param objects otherwise), ≤ 2 nesting depth, private members by default, no commented-out code, self-documenting names, single-section boolean conditions in statements (compositions live in named helpers or return expressions), style tokens only for visuals, no per-frame DB/file reads, no new dependency, no clock read in any new path, no Task 2/3 behavior.

0. **Baseline verification (no code):** `git status` (confirm branch `feat/wave5-settings-hourly-rate`, clean except `.agent/project-info/context.md` and the untracked 4.1a spec); re-run `wc -l` on the near-cap files in §1; if any count differs materially from the table, STOP and report.
1. **Create `src/settings/` module skeleton + values** (items 1a–1f below). Do NOT touch `app/` yet.
   - 1a. `src/lib.rs`: add `pub mod settings;`.
   - 1b. `src/settings/mod.rs` exactly as §3.1 (with `pub(crate) use` lines commented-in only when the referenced items exist — write all files of the module first, then the mod.rs, to keep the tree compiling at the end of item 2 rather than mid-way; intermediate non-compiling states are fine because the single gate runs after item 10).
   - 1c. `layout_orientation.rs` + tests; `exit_behavior.rs` (moved enum/codec) + tests; `hourly_rate_defaults.rs` + tests; `app_settings.rs` + tests; `settings_codec.rs` + tests.
   - 1d. `portable_settings.rs` + tests (real-file tests use the `unique_settings_directory` helper and clean up).
   - 1e. `app_settings_store.rs` + tests (uses `PRAGMA query_only` failure injection and the directory-as-path write-failure trick; destructures private fields).
   - 1f. `src/app/boot_error.rs`: add `Settings(SettingsError)` variant, Display/source arms, `From<SettingsError>` (needed by `main.rs` in item 9).
2. **`app/` egui-free state layer:**
   - 2a. `src/app/tab_action.rs` (move the enum + add `UpdateSettings`); `tabs.rs` re-export + delete the local enum; `app/mod.rs` `mod tab_action;`.
   - 2b. `src/app/settings_session.rs` + `settings_session_tests.rs`; `app/mod.rs` `mod settings_session;`.
   - 2c. `src/app/window_sizing.rs`: enum → `pub use crate::settings::LayoutOrientation as WindowOrientation;` (delete the local enum + `#[allow(dead_code)]`).
   - 2d. `src/app/exit_behavior.rs` restructure (§4.4) + trim `exit_behavior_tests.rs` to the matrix test; `src/app/app_state/exit_behavior.rs` delegate to the settings store.
   - 2e. `src/app/app_state/settings.rs` child; `app_state.rs` field/import renames + `mod settings;`; `app_state_sources.rs` field rename.
   - 2f. `src/app/debounce/settings.rs` child + `debounce.rs` field/init additions; `src/app/action_drain/settings.rs` child + `action_drain.rs` param fields/arm additions.
   - 2g. `src/app/app_state_test_helpers.rs`: settings-store fixture swap (+ `in_memory_settings_store_at`, `fixture_portable_path`); update every `ActionDrain { .. }` construction site in the four existing drain-test modules per §6.2.10.
3. **Renderers:** 3a. `style.rs` token. 3b. `src/app/settings_choice_controls.rs`. 3c. `src/app/settings_hourly_rate.rs`. 3d. `src/app/settings_tab.rs`. 3e. `tabs.rs` (TabView field + `render_settings_tab` + `render_cards` visibility). 3f. `timer_card.rs` (param field + format call). 3g. `tempus_deck_app.rs` (session field, `with_state` init, drain construction). 3h. `app/mod.rs` final module declarations/re-export removal/doc-comment refresh.
4. **`src/main.rs`:** boot chain per §5 (imports, third-slot app-settings connection, portable resolution, `AppSettingsStore::boot`, `AppStateSources` field rename, `current_exe_directory()` helper). Nothing else in `main.rs` changes.
5. **New app tests:** `settings_session_tests.rs`, `debounce/settings_tests.rs`, `action_drain/settings_tests.rs` (§6.2 items 8–10).
6. **Self-review pass (before the gate):** walk the R1–R24 checklist of the 4.1a spec (§13 below); grep for hard-coded visual numbers in the new renderers (only `SETTINGS_SECTION_SPACING`, `HOURLY_RATE_DECIMALS`, `HOURLY_RATE_DRAG_SPEED`, and widget ranges may appear); grep `egui` inside `src/settings/` (must be zero hits); grep `use crate::app` inside `src/settings/` (must be zero hits — settings never depends on app); confirm `ExitBehaviorStore` has zero remaining references (`grep -r ExitBehaviorStore src/` → zero); confirm `env!("CARGO_PKG_VERSION")` appears exactly once (in `settings_tab.rs`).
7. **Container gate (the ONLY gate):** call `alpine-vm_vm_status` first, then run exactly:

   ```text
   docker compose -f /multi-time-counter/docker-compose.yml run --rm rust sh scripts/dev-checks.sh
   ```

   Exit code 0 + `ALL CHECKS PASSED` required (fmt-check, locked check, all tests, clippy `-D warnings`). Iterate on failures ONLY within this plan's pinned decisions; a failure that requires an unpinned design change (e.g. `DragValue::labelled_by` missing in 0.31.1, a cap that cannot be met even with the mandated extractions) → STOP and return to the planner. Host Cargo is prohibited. Do NOT run the gate between commits (dead-code caveat: the settings store API is fully consumed only after item 4, so a mid-way gate would fail on not-yet-wired `pub(crate)` items — the Wave 4 Task 2 precedent; wire everything first, gate once).
8. **Commits (A then B; `origin` push forbidden — Step 5 only):** before each commit read `.gitignore`, run `git status`, and stage ONLY the listed files (never `.agent/project-info/context.md`, never the untracked 4.1a spec, never `target/`/`logs/`):
   - **Commit A** — `feat(settings): add egui-free settings module with portable file persistence`
     Files: `src/lib.rs`, `src/settings/*` (all 8 production files + all 7 test files).
     Not gated individually; compiles standalone (app untouched at this point; `BootError` change deliberately deferred to B so commit A stays purely additive).
   - **Commit B** — `feat(settings): implement Settings tab UI with dual file+SQLite persistence`
     Files: `src/app/*` (all edits + new files), `src/main.rs`, `src/app/boot_error.rs`.
   - No push, no TODO edit, no changelog entry, no roadmap/brief/product change.
9. **Explicit non-goals (repeated for the implementer):** no Task 2 orientation application (shell `orientation` stays `Vertical`, `fit_window_to_content` untouched); no Task 3 per-timer rate behavior (`create_timer` untouched); no schema/`SCHEMA_VERSION` change; no `window.geometry` ownership change; no reset/import/export settings; no dialogs/toasts; no new native viewport; no dependency or lockfile change; no version bump (already 0.4.0).

---

## 9. Documentation updates (executed later in 4.4 by docs-specialist; listed here as exact edit inputs)

1. **`docs/egui-ui-conventions.md`:**
   - §2 contents: add `16. Settings tab (dual persistence)` entry.
   - §3: replace the "Settings placeholder (Wave 5)" wording; add a Settings-tab-structure bullet (selector outside the single vertical ScrollArea; fixed section order Time display → Layout → Exit behavior → Hourly rate → [error] → About; no inner heading; `horizontal_wrapped` rows; About always last).
   - §5: add the five settings gates to the gate list and the mandatory pattern; state their independence from each other and from all pre-existing gates; editors are never gated, only Save is.
   - §6: add the two `UpdateSettings` rows (success/failure both `true`) to the per-action matrix; note the following-empty-drain witness.
   - §7: add a settings data-flow bullet: boot-only reads (portable + six DB gets, zero boot writes), drain-only dual writes (file first, then DB), granular `SettingsUpdate` payloads, shell-owned drafts, no per-frame DB/file IO.
   - §8: list every new test module path (all of §6).
   - §11: add `SETTINGS_SECTION_SPACING` 12.0 (pinned by R7 of the 20261217 Task 1 spec).
   - §15: AMEND the store contract — `ExitBehaviorStore` removed; `ExitBehavior` moved to `settings::ExitBehavior` (re-exported through `app::exit_behavior`); the unified `AppSettingsStore` owns boot resolution (file > DB > default, NO eager `notify` upsert — the old materialization behavior is deliberately gone); the shell's cached copy refreshes after a successful drained update; the close matrix and interception unchanged.
   - NEW §16 `Settings tab (dual persistence)`: the full D1–D4 mechanism (file name `tempusdeck-settings.txt`, `version=1` header, first-`=` splitting, last-duplicate-wins, CRLF-tolerant read, LF canonical write, temp+rename atomic replacement), exe-directory-first/data-dir-fallback resolution, per-field precedence, file→DB write order, cache-commits-after-both, recovery-by-next-save-or-restart, exact error texts, and the segment invariant matrix.
2. **`.agent/project-info/architecture.md`:**
   - Module Map: rewrite the `settings/` bullet from "planned" to implemented (files, store, portable backend, precedence); update the `app/` bullet (settings renderers, session, `tab_action` extraction, drain/debounce children, unified store ownership, `ExitBehaviorStore` removal); update the `main.rs` boot-chain paragraph in the intro.
   - Data Flow: add item 9 (settings dual persistence: boot resolution per D3, dual save per D4, cache commit point, failure recovery, shell exit-copy synchronization).
   - Boundary Rules: unchanged (settings already respects them).
   - Working Notes: boot-chain amendment; debounce gate list (+5); the no-boot-write amendment to the exit-behavior rule; style-token addition; module/test placement.
3. **`.agent/project-structure.md`:**
   - List every new file: `src/settings/{mod,app_settings,app_settings_store,exit_behavior,hourly_rate_defaults,layout_orientation,portable_settings,settings_codec}.rs` + the 7 `*_tests.rs`; `src/app/{tab_action,settings_session,settings_tab,settings_choice_controls,settings_hourly_rate}.rs`; `src/app/app_state/settings.rs`; `src/app/debounce/settings.rs` + `settings_tests.rs`; `src/app/action_drain/settings.rs` + `settings_tests.rs`.
   - Update: `lib.rs` line (`pub mod settings`), `main.rs` boot chain, `app/mod.rs` re-exports (`ExitBehaviorStore` gone), `exit_behavior.rs` slimmed role, `window_sizing.rs` alias, `timer_card.rs` visibility param, `Cargo.toml` line 0.3.0 → **0.4.0** (still stale in the doc today).
   - Remove the trailing "planned (not yet present): settings/" line.
4. **`.agent/project-info/context.md`:** updated at 4.6/Step 6 by the planner (not in 4.4).

---

## 10. Operator checks stay PENDING (no GUI runtime proof)

OP-T1-1 through OP-T1-10 (4.1a spec §6) are carried into the 4.5a report with initial **PENDING** results. The container gate proves compilation/formatting/lint/tests ONLY; it is never Windows GUI, keyboard, filesystem-fallback, or dual-persistence runtime evidence. No GUI success may be claimed anywhere in Task 1's artifacts. OP-T1-7/8 become concrete ONLY against the pinned D1–D3 mechanism: file `tempusdeck-settings.txt`, beside the exe (data-dir fallback), per-field file-wins precedence, file-first dual write.

---

## 11. Constraint compliance checklist (final self-audit for the implementer)

- [ ] Every touched/new `src/` file ≤ 200 lines; every method/test body ≤ 50 lines; depth ≤ 2; ≤ 2 args (param objects: `TabView`, `TimerCard`, `SettingsTabView`, `SettingsChoiceControls`, `SettingsHourlyRateView`, `ActionDrain`, `AppSettingsParts`, `DatabaseSettingsValues`).
- [ ] Members private by default; only the §3.1 visibility summary items have widened visibility; `pub(crate)` never leaks into `pub` signatures except `AppSettingsStore`/`SettingsError`/`LayoutOrientation`/`resolve_settings_file`/`APPDATA_ENV_NAME`.
- [ ] No commented-out code anywhere; comments only where they explain non-obvious policy (e.g. the D2/D4 decisions' one-line rationale).
- [ ] Single-section boolean conditions in `if`/`while` statements; compositions live in named helpers (`hours_toggle_enabled`, `save_defaults_enabled`, `changes_orientation` assignments).
- [ ] No magic visual numbers: only `SETTINGS_SECTION_SPACING` (style.rs), the two behavior constants in `settings_hourly_rate.rs`, the `0.0..=f64::MAX` range, and `HOURLY_RATE_DECIMALS`/`HOURLY_RATE_DRAG_SPEED` usage.
- [ ] `src/settings/` contains zero `egui`/`eframe` imports and zero `crate::app` imports.
- [ ] No per-frame DB/file IO; settings reads boot-only; writes drain-only; no clock read in any settings path (debounce `Instant` is the sanctioned exception).
- [ ] No new dependency; `Cargo.lock` untouched; no global install.
- [ ] Both backends written on every accepted save; cache commits only after both succeed; no claimed cross-backend atomicity beyond the D4 text.
- [ ] `grep -r ExitBehaviorStore src/` → zero hits after item 6.
- [ ] Commits staged files match §8 exactly; `git status` clean of `.gitignore`-matching files before each commit; no push.

---

## 12. Verification of this plan against the task

- TODO Task 1 bullets → HH/SS toggles with never-both-hidden enforced in UI (§4.9 matrix) AND via `SegmentVisibility`/`TimeError::BothSegmentsHidden` (§3.5–3.7, tests §6.1.5/6.2.10); layout orientation value-only selector (§4.9, R3 boundary); exit-behavior four-option selector default Notify made effective through the existing close flow (§4.9 + §4.7); hourly-rate mode toggle + symbol + rate with explicit Save (§4.10); About last, single read-only line via `env!("CARGO_PKG_VERSION")` (§4.8); settings saved in a portable FILE beside the exe in ADDITION to SQLite (D1–D4 + §3.7/3.8). ✔
- 4.1a spec R1–R24 → mapped in §3–§8 (R-numbered references throughout). V1–V32 are verifiable from the resulting code + tests. OP-T1-1..10 remain PENDING (§10). ✔
- Four open decisions D1–D4 pinned with exact constants, error texts, ordering, fallback and recovery (§2). ✔
- Junior-implementer executable: every file, name, signature, constant, test name and command is pinned; all choice points resolved; STOP tripwires defined (§8.7, §4.10 note). ✔
