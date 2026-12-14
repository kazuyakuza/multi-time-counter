# Task 1 Implementation Plan — Window sizing: keep user resize, fit only on orientation switch

Date: 2026-12-14
Workflow step: **4.1b — Implementation Plan** for Task 1 of `.agent/todos/20261214/20261214-todo-1.md` (Critical Workflow, `20261214-operator-feedback-batch.md`).
Binding front-end input: `.kilo/plans/20261214-feedback-task1-window-sizing-frontend-spec.md` — **every requirement R1–R16 and verification V1–V25 must be satisfied exactly as written there.** This plan encodes the concrete file-by-file work for the implementer; where this plan and the spec appear to differ, **the spec wins** — stop and report the conflict to the caller.

Executor: JUNIOR developer under 50% restriction. Execute steps in order. Do not skip, reorder, or expand scope.

---

## 1. Scope

### 1.1 In scope (Task 1 only)

1. Persist the main-window geometry (inner size + outer top-left) in the existing SQLite `settings` table under key `window.geometry`, value `v1,<w>,<h>,<x>,<y>` (logical points).
2. Restore a valid persisted geometry on launch (size + position); content estimation becomes the launch **fallback only**.
3. Implement both mode sizing formulas (vertical / horizontal) and both mode minima (resize guards) as egui-free helpers — the Wave 5 orientation-switch hook consumes them later; **Task 1 does NOT add the switch or any UI control**.
4. One-shot first-frame clamp stays (monitor cap last, wins over floor). One `set` write on clean exit only. Zero per-frame DB access.
5. Container gate must pass; one commit on the current branch.

### 1.2 Out of scope (do NOT touch)

- Horizontal/vertical UI switch, orientation settings persistence, horizontal list rendering (Wave 5).
- Tasks 2–6 of the TODO file (card restyle, double titles, Remove/Restore, Pause all, version/docs/roadmap).
- Schema changes, new dependencies, eframe `persistence` feature, portable settings file, About section.
- Off-screen position recovery; minimized/maximized/fullscreen flags.
- Doc files (`docs/`, `.agent/`, `.kilo/`) — documentation is step 4.4 (docs-specialist), not this step. Exception: none. Do not edit any `.md` file except none.
- `Cargo.toml` / `Cargo.lock` (no version bump — step 3 is done; no dependency change).
- Git branch create/switch (already on `feat/operator-feedback-batch`) and any `git push` (restricted to step 5).

### 1.3 Files touched (complete list — nothing else)

| File | Action |
| --- | --- |
| `src/app/style.rs` | Edit: add exactly 4 derived constants (§3). |
| `src/app/window_sizing.rs` | Rewrite: orientation + DTOs + formulas (§4). |
| `src/app/window_sizing_tests.rs` | Rewrite: vertical regressions + horizontal + launch/restore + minima tests (§5). |
| `src/app/window_geometry.rs` | **New**: egui-free geometry codec + store (§6). |
| `src/app/window_geometry_tests.rs` | **New**: V1–V4 tests (§7). |
| `src/app/app_state.rs` | Edit: store field + 2 accessors (§8). |
| `src/app/app_state_test_helpers.rs` | Edit: fixture gains the store (§8.3). |
| `src/app/mod.rs` | Edit: module decl + re-exports (§9). |
| `src/app/tempus_deck_app.rs` | Edit: launch restore path, capture, on_exit (§10). |
| `src/main.rs` | Edit: second connection, store boot read, viewport builder (§11). |

---

## 2. High-level approach and step order

1. **Pre-flight** (§2.1): verify branch, read `.gitignore`, `git status`, VM status.
2. **Code writing**, in dependency order: style constants → `window_sizing` (+tests) → `window_geometry` (+tests) → `app_state` (+helpers) → `mod.rs` → shell → `main.rs`.
3. **Compile loop** inside the container: `cargo check --locked` until clean (fast iteration; not the authoritative gate).
4. **Full gate**: `scripts/dev-checks.sh` (fmt-check, check, test, clippy). Exit code 0 + `ALL CHECKS PASSED` is mandatory.
5. **Self-review** (§13): static spec checks (V16–V19 greps/inspection), line limits, rule compliance.
6. **Git commit** (§14): single commit, explicit `git add` of the 10 files only, gitignore compliance.
7. **NOT in this step**: docs updates (4.4), front-end verification report (4.5a), plan adherence (4.5b), TODO `[DONE]` + completion commit (4.6), Windows GUI operator validation.

### 2.1 Pre-flight steps (exact commands)

All git commands run on the **host** (git only on host). All cargo/docker commands run via the `alpine-vm` MCP.

1. `git rev-parse --abbrev-ref HEAD` → MUST print `feat/operator-feedback-batch`. If not: **STOP** and report to caller (never switch branches — restricted to step 2).
2. Read `.gitignore` (project root). Note `logs/` (check logs) and `dist/` are ignored — never stage them.
3. `git status --short` → confirm a clean-enough tree; report unexpected files to caller if unclear.
4. Via `alpine-vm` MCP: call `alpine-vm_vm_status` FIRST (mandatory), then commands are issued as `docker compose -f /multi-time-counter/docker-compose.yml run --rm rust ...`. The MCP allowlist accepts `docker`-prefixed commands; issue ONE command per call, never chained.

---

## 3. `src/app/style.rs` — derived constants (spec R15, V19)

Add **exactly** these four constants, placed directly after `MIN_WINDOW_HEIGHT` (line 55), each with a one-line doc comment. Do NOT retune any existing value; do NOT add any other numeric value (the constants are aliases/compositions of existing ones):

```rust
/// Shared fixed non-list vertical allowance for the fit estimates
/// (refactors the existing vertical sum; the value is unchanged).
pub const WINDOW_VERTICAL_CHROME: f32 =
    WINDOW_FIXED_HEIGHT + INITIAL_TIME_INPUT_HEIGHT_ESTIMATE + INITIAL_TIME_ACTION_SPACING;
/// Horizontal empty-state row allowance (reuses the card width target).
pub const EMPTY_LIST_WIDTH: f32 = CARD_WIDTH_TARGET;
/// Vertical-mode resize guard: inner width is never below one card width.
pub const VERTICAL_MIN_WINDOW_WIDTH: f32 = CARD_WIDTH_TARGET;
/// Horizontal-mode resize guard: inner height is never below one card height.
pub const HORIZONTAL_MIN_WINDOW_HEIGHT: f32 = CARD_HEIGHT_ESTIMATE;
```

Effective values (must match): `184.0`, `520.0`, `520.0`, `208.0`.

Also update the module doc comment (top of file) with one added sentence: the four derived constants are pinned by `.kilo/plans/20261214-feedback-task1-window-sizing-frontend-spec.md` R15.

---

## 4. `src/app/window_sizing.rs` — full rewrite (spec R5, R9–R13)

Keep the module **egui-free** (imports: only `use super::style;` and `#[cfg(test)] #[path = "window_sizing_tests.rs"] mod tests;`). Replace the whole current content with the structure below (bodies are specified; keep the given signatures verbatim — all functions have ≤ 2 parameters).

### 4.1 Module doc (top of file)

```rust
//! egui-free window sizing: the vertical/horizontal content-fit formulas,
//! the orientation minima (resize guards), the floor/monitor-cap pipeline
//! and the launch-size selection (restored geometry first, content estimate
//! as fallback). Constants live in `style.rs`. The shell applies the fit
//! once on the first frame; the reusable path is the Wave 5
//! orientation-switch hook. No eframe/egui imports here (spec V16).
```

### 4.2 Types

```rust
/// Window list orientation. The app currently starts in `Vertical`; Wave 5
/// will update the shell's orientation before a layout switch.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WindowOrientation {
    Vertical,
    Horizontal,
}

/// Active (running ∪ paused) and stopped timer counts for a fit estimate.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TimerCounts {
    pub active: usize,
    pub stopped: usize,
}

/// Input for the launch size: an optional restored inner size (from the
/// persisted geometry) plus the current timer counts.
#[derive(Clone, Copy, Debug)]
pub struct LaunchInput {
    pub restored_inner_size: Option<(f32, f32)>,
    pub counts: TimerCounts,
}

/// Orientation plus the known monitor size driving the floor/cap pipeline.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SizeConstraints {
    pub orientation: WindowOrientation,
    pub screen: Option<(f32, f32)>,
}
```

### 4.3 Public functions (signatures verbatim)

```rust
/// Raw vertical fit before floor/cap: card width plus chrome, and the fixed
/// chrome allowance plus the larger list's stack height (spec R11).
pub fn vertical_content_size(counts: TimerCounts) -> (f32, f32) {
    let count = larger_count(counts);
    (
        style::CARD_WIDTH_TARGET + style::WINDOW_HORIZONTAL_CHROME,
        style::WINDOW_VERTICAL_CHROME + stack_height(count),
    )
}

/// Raw horizontal fit before floor/cap: chrome plus the larger list's row
/// width, and the fixed card height plus chrome (spec R12).
pub fn horizontal_content_size(counts: TimerCounts) -> (f32, f32) {
    let count = larger_count(counts);
    (
        style::WINDOW_HORIZONTAL_CHROME + row_width(count),
        style::CARD_HEIGHT_ESTIMATE + style::WINDOW_VERTICAL_CHROME,
    )
}

/// Content fit dispatched by orientation (raw, before floor/cap).
pub fn content_size(orientation: WindowOrientation, counts: TimerCounts) -> (f32, f32) {
    match orientation {
        WindowOrientation::Vertical => vertical_content_size(counts),
        WindowOrientation::Horizontal => horizontal_content_size(counts),
    }
}

/// Effective native minimum for the orientation: base minimum capped by the
/// monitor when known, so the cap can never be defeated by the minimum (R9).
pub fn minimum_size(constraints: SizeConstraints) -> (f32, f32) {
    let (min_width, min_height) = base_minimum(constraints.orientation);
    match constraints.screen {
        Some((screen_width, screen_height)) => {
            (min_width.min(screen_width), min_height.min(screen_height))
        }
        None => (min_width, min_height),
    }
}

/// Floor at the orientation minimum, then cap by the monitor LAST (the cap
/// wins over the floor, spec R9). `None` applies no cap and never retries.
pub fn constrain_size(size: (f32, f32), constraints: SizeConstraints) -> (f32, f32) {
    let (min_width, min_height) = base_minimum(constraints.orientation);
    let floored = (size.0.max(min_width), size.1.max(min_height));
    clamp_to_screen(floored, constraints.screen)
}

/// Launch inner size: the restored size when valid, otherwise the vertical
/// content fallback; floored at the vertical minimum, uncapped (`screen`
/// is not known before the window exists; the first frame clamps, spec R8).
pub fn launch_size(input: LaunchInput) -> (f32, f32) {
    let chosen = input
        .restored_inner_size
        .unwrap_or_else(|| vertical_content_size(input.counts));
    constrain_size(
        chosen,
        SizeConstraints {
            orientation: WindowOrientation::Vertical,
            screen: None,
        },
    )
}
```

### 4.4 Private helpers

```rust
fn larger_count(counts: TimerCounts) -> usize {
    counts.active.max(counts.stopped)
}

/// Orientation base minimum (spec R13): the general floors combined with the
/// mode card guard. The literal card guard adds no chrome.
fn base_minimum(orientation: WindowOrientation) -> (f32, f32) {
    match orientation {
        WindowOrientation::Vertical => (
            style::MIN_WINDOW_WIDTH.max(style::VERTICAL_MIN_WINDOW_WIDTH),
            style::MIN_WINDOW_HEIGHT,
        ),
        WindowOrientation::Horizontal => (
            style::MIN_WINDOW_WIDTH,
            style::MIN_WINDOW_HEIGHT.max(style::HORIZONTAL_MIN_WINDOW_HEIGHT),
        ),
    }
}

/// Height of `count` stacked cards, or the empty-state allowance for zero.
fn stack_height(count: usize) -> f32 {
    if count == 0 {
        style::EMPTY_LIST_HEIGHT
    } else {
        count as f32 * style::CARD_HEIGHT_ESTIMATE + (count - 1) as f32 * style::CARD_SPACING
    }
}

/// Width of `count` cards in one horizontal row, or the empty-state
/// allowance for zero.
fn row_width(count: usize) -> f32 {
    if count == 0 {
        style::EMPTY_LIST_WIDTH
    } else {
        count as f32 * style::CARD_WIDTH_TARGET + (count - 1) as f32 * style::CARD_SPACING
    }
}

/// The screen cap is last and wins even on a screen smaller than the floor.
fn clamp_to_screen(size: (f32, f32), screen: Option<(f32, f32)>) -> (f32, f32) {
    match screen {
        Some((screen_width, screen_height)) => {
            (size.0.min(screen_width), size.1.min(screen_height))
        }
        None => size,
    }
}
```

File bottom (unchanged pattern):

```rust
#[cfg(test)]
#[path = "window_sizing_tests.rs"]
mod tests;
```

Expected file size ≈ 130 lines (limit 200 ✓). Nesting depth ≤ 2 everywhere ✓.

---

## 5. `src/app/window_sizing_tests.rs` — rewrite (spec V5–V15)

Header: `use super::*;` (brings the module items and `style`). Encode EXACTLY these tests (values are acceptance criteria; do not approximate). Group related asserts inside one `#[test]` to keep the file ≤ 200 lines.

| Test fn name | Assertions (expected values) | Spec |
| --- | --- | --- |
| `vertical_fit_matches_frozen_regressions` | `constrain_size(vertical_content_size(TimerCounts { active: 0, stopped: 0 }), V(None))` == `(560.0, 320.0)`; same for 1 card `(560.0, 392.0)`, 2 `(560.0, 612.0)`, 5 `(560.0, 1272.0)` (counts `{active:5, stopped:0}`) | V11 |
| `vertical_100_cards_uncapped_without_monitor` | counts `{100,0}`, `V(None)` == `(560.0, 22172.0)` | V10, V11 |
| `vertical_long_list_capped_by_screen` | counts `{100,0}`, `V(Some((800.0,900.0)))` == `(560.0, 900.0)`; empty on `(400.0,300.0)` == `(400.0,300.0)` | V11 |
| `horizontal_fit_matches_frozen_regressions` | `constrain_size(horizontal_content_size(counts), H(None))`: counts `{0,0}` and `{1,0}` == `(560.0, 392.0)`; `{2,0}` == `(1092.0, 392.0)`; `{3,0}` == `(1624.0, 392.0)`; `{100,0}` == `(53228.0, 392.0)` | V12 |
| `horizontal_row_capped_by_screen` | counts `{100,0}` on `(800.0,900.0)` == `(800.0, 392.0)`; empty on `(400.0,300.0)` == `(400.0,300.0)` | V12 |
| `larger_list_drives_both_orientations` | `vertical_content_size({1,3})` == `vertical_content_size({3,1})`; `vertical_content_size({5,2})` == `vertical_content_size({2,5})`; same equality pair for `horizontal_content_size`; and for counts `{1,0}`..`{3,0}` every `horizontal_content_size(...).1` == `392.0` | V13 |
| `launch_prefers_restored_size_over_content` | `launch_size(LaunchInput { restored_inner_size: Some((700.0, 500.0)), counts: TimerCounts { active: 10, stopped: 10 } })` == `(700.0, 500.0)` | V5 |
| `launch_without_restored_size_uses_vertical_fallback` | `launch_size(LaunchInput { restored_inner_size: None, counts: TimerCounts { active: 0, stopped: 0 } })` == `(560.0, 320.0)` | V6 |
| `launch_floors_the_restored_size` | restored `Some((500.0, 300.0))` → `(520.0, 320.0)` | V7 |
| `restore_and_fallback_are_capped_by_monitor` | `constrain_size((2000.0, 1200.0), V(Some((1920.0, 1080.0))))` == `(1920.0, 1080.0)`; vertical counts `{100,0}` on `(1920.0, 1080.0)` == `(560.0, 1080.0)` | V8 |
| `cap_wins_over_floor_and_over_minimum` | `constrain_size((500.0, 300.0), V(Some((400.0, 300.0))))` == `(400.0, 300.0)`; `minimum_size(V(Some((400.0, 300.0))))` == `(400.0, 300.0)` | V9 |
| `restored_size_without_monitor_is_not_capped` | `constrain_size((2000.0, 1200.0), V(None))` == `(2000.0, 1200.0)` | V10 |
| `vertical_minimum_combines_guard_and_floor` | `minimum_size(V(None))` == `(520.0, 320.0)`; `constrain_size((300.0, 300.0), V(None))` == `(520.0, 320.0)` | V14 |
| `horizontal_minimum_keeps_general_floor` | `minimum_size(H(None))` == `(480.0, 320.0)`; `assert_eq!(style::HORIZONTAL_MIN_WINDOW_HEIGHT, style::CARD_HEIGHT_ESTIMATE);` | V15 |

Where `V(screen)` / `H(screen)` are tiny local test helpers defined at the top of the test file to avoid repetition:

```rust
fn vertical(screen: Option<(f32, f32)>) -> SizeConstraints {
    SizeConstraints { orientation: WindowOrientation::Vertical, screen }
}

fn horizontal(screen: Option<(f32, f32)>) -> SizeConstraints {
    SizeConstraints { orientation: WindowOrientation::Horizontal, screen }
}
```

---

## 6. `src/app/window_geometry.rs` — NEW (spec R1, R5, R6; V16)

Egui-free persistence adapter module. Imports: `use crate::persistence::{SettingsRepository, StorageError};` plus the `#[path]` test module. No eframe/egui import anywhere.

### 6.1 Module doc

```rust
//! egui-free persisted window geometry: a validated `WindowGeometry` value
//! (inner size + outer top-left, logical points) with a versioned text codec,
//! and a `WindowGeometryStore` that owns the `SettingsRepository`, reads the
//! record once during construction and saves it through a single `set` call
//! on clean exit. Canonical value: `v1,<inner_width>,<inner_height>,<outer_x>,<outer_y>`
//! (spec R6). No eframe/egui imports (spec V16).
```

### 6.2 Constants

```rust
const GEOMETRY_KEY: &str = "window.geometry";
const GEOMETRY_FORMAT_VERSION: &str = "v1";
const GEOMETRY_FIELD_COUNT: usize = 5;
```

### 6.3 `WindowGeometry`

```rust
/// Validated main-window geometry: inner size and outer top-left, in logical
/// points. Copy so boot can inspect position and size without cloning.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WindowGeometry {
    inner_size: (f32, f32),
    outer_position: (f32, f32),
}

impl WindowGeometry {
    /// Validates the complete record: the inner size must be finite and
    /// strictly positive on both axes; the outer position must be finite
    /// (zero and negative values are valid for multi-monitor layouts).
    pub fn new(inner_size: (f32, f32), outer_position: (f32, f32)) -> Option<Self> {
        if rejects_geometry(inner_size, outer_position) {
            return None;
        }
        Some(Self {
            inner_size,
            outer_position,
        })
    }

    pub fn inner_size(&self) -> (f32, f32) {
        self.inner_size
    }

    pub fn outer_position(&self) -> (f32, f32) {
        self.outer_position
    }

    /// Canonical versioned text: `v1,<w>,<h>,<x>,<y>` (Rust f32 Display is
    /// finite and locale-independent; negative positions are preserved).
    fn encode(&self) -> String {
        format!(
            "{},{},{},{},{}",
            GEOMETRY_FORMAT_VERSION,
            self.inner_size.0,
            self.inner_size.1,
            self.outer_position.0,
            self.outer_position.1
        )
    }

    /// Decodes the complete record or nothing: wrong version, wrong field
    /// count, non-numeric/non-finite field, or non-positive inner size
    /// reject the WHOLE record (spec R6).
    fn decode(value: &str) -> Option<Self> {
        let fields: Vec<&str> = value.split(',').collect();
        if fields.len() != GEOMETRY_FIELD_COUNT {
            return None;
        }
        if fields[0] != GEOMETRY_FORMAT_VERSION {
            return None;
        }
        let inner_width = parse_finite(fields[1])?;
        let inner_height = parse_finite(fields[2])?;
        let outer_x = parse_finite(fields[3])?;
        let outer_y = parse_finite(fields[4])?;
        Self::new((inner_width, inner_height), (outer_x, outer_y))
    }
}

fn rejects_geometry(inner_size: (f32, f32), outer_position: (f32, f32)) -> bool {
    !has_positive_inner_size(inner_size) || !has_finite_outer_position(outer_position)
}

fn has_positive_inner_size(inner_size: (f32, f32)) -> bool {
    inner_size.0.is_finite() && inner_size.0 > 0.0 && inner_size.1.is_finite() && inner_size.1 > 0.0
}

fn has_finite_outer_position(outer_position: (f32, f32)) -> bool {
    outer_position.0.is_finite() && outer_position.1.is_finite()
}

fn parse_finite(text: &str) -> Option<f32> {
    text.parse::<f32>().ok().filter(|value| value.is_finite())
}
```

Notes: `decode`/`encode` are private on purpose (private-by-default rule; the store and the child test module can reach them). `parse::<f32>` parses `"NaN"`/`"inf"` successfully — the `is_finite` filter rejects them.

### 6.4 `WindowGeometryStore`

```rust
/// Owns the settings repository; reads the geometry record ONCE during
/// construction and caches the decoded result. Later reads are cached-memory
/// only; a valid save is one `set` call (spec R7).
pub struct WindowGeometryStore {
    repository: SettingsRepository,
    restored: Option<WindowGeometry>,
}

impl WindowGeometryStore {
    /// Boot read: a storage error fails boot (`BootError::Storage` through
    /// the caller's `?`); a malformed/missing record silently falls back to
    /// `None` (spec R2/R6).
    pub fn new(mut repository: SettingsRepository) -> Result<Self, StorageError> {
        let restored = repository
            .get(GEOMETRY_KEY)?
            .and_then(|value| WindowGeometry::decode(&value));
        Ok(Self {
            repository,
            restored,
        })
    }

    /// Cached restore value; no DB access after construction (spec R7).
    pub fn restored(&self) -> Option<WindowGeometry> {
        self.restored
    }

    /// Encodes and saves the geometry with a single upsert `set` call.
    pub fn save(&mut self, geometry: WindowGeometry) -> Result<(), StorageError> {
        self.repository.set(GEOMETRY_KEY, &geometry.encode())
    }
}
```

File bottom:

```rust
#[cfg(test)]
#[path = "window_geometry_tests.rs"]
mod tests;
```

Expected file size ≈ 120 lines ✓.

---

## 7. `src/app/window_geometry_tests.rs` — NEW (spec V1–V4)

Header imports:

```rust
use super::*;
use crate::persistence::SettingsRepository;
use rusqlite::Connection;

fn in_memory_settings() -> SettingsRepository {
    SettingsRepository::new(Connection::open_in_memory().unwrap()).unwrap()
}
```

(The test module is a child of `window_geometry`, so it may use the private `encode`/`decode` and access the store's private `repository` field — the spec explicitly permits reconstructing the store from the parent module's private repository. No production test-only accessor is added.)

Tests to encode:

| Test fn | Assertions | Spec |
| --- | --- | --- |
| `codec_round_trip_preserves_fields_and_canonical_layout` | `WindowGeometry::new((640.5, 480.25), (-120.0, 80.0)).unwrap()` → `.encode()` == `"v1,640.5,480.25,-120,80"`; `WindowGeometry::decode("v1,640.5,480.25,-120,80")` == the same geometry (PartialEq); accessors return `(640.5, 480.25)` and `(-120.0, 80.0)` | V1 |
| `decode_rejects_invalid_records_completely` | every `WindowGeometry::decode(...)` is `None` for: `"v2,640,480,-120,80"` (wrong version); `"v1,640,480,-120"` (too few); `"v1,640,480,-120,80,0"` (too many); `"v1,x,480,-120,80"`, `"v1,640,y,-120,80"`, `"v1,640,480,*,80"`, `"v1,640,480,-120,*"` (non-numeric per field); `"v1,NaN,480,-120,80"`, `"v1,640,NaN,-120,80"`; `"v1,inf,480,-120,80"`, `"v1,640,-inf,-120,80"`; `"v1,0,480,-120,80"`, `"v1,-640,480,-120,80"`; `"v1,640,0,-120,80"`, `"v1,640,-480,-120,80"`; and `WindowGeometry::new((0.0, 100.0), (0.0, 0.0))` is `None` | V2 |
| `decode_accepts_negative_positions` | `WindowGeometry::decode("v1,100,100,-120,-80")` is `Some`, with `.outer_position()` == `(-120.0, -80.0)` | V2 |
| `store_round_trip_save_reconstruct_restore` | store built from `in_memory_settings()` starts with `restored().is_none()`; save a valid geometry; `store.repository.get(GEOMETRY_KEY)` returns exactly its encoding; a second store constructed from `store.repository` (move the field out) restores exactly the same geometry | V3 |
| `second_save_replaces_the_single_setting` | save geometry A, then geometry B on the same store; `store.repository.get(GEOMETRY_KEY)` returns B's encoding only; a reconstructed store restores B (no duplicate rows / stale value) | V3 |
| `store_reads_are_cached_after_construction` | save a valid geometry, build the store; then `store.repository.set(GEOMETRY_KEY, "v1,10,10,0,0")` directly; `store.restored()` still equals the originally saved geometry (construction is the sole read) | V4 |

---

## 8. `src/app/app_state.rs` + `src/app/app_state_test_helpers.rs` (spec §2 row, V4 wiring)

### 8.1 `app_state.rs` edits

1. Extend the `use` block: after the `crate::persistence::{...}` use, add:
   ```rust
   use super::window_geometry::{WindowGeometry, WindowGeometryStore};
   ```
2. `AppState` struct: add the private field directly after `repository: TimerRepository,`:
   ```rust
   window_geometry_store: WindowGeometryStore,
   ```
3. `AppStateSources` (the DTO): add the public field directly after `pub repository: TimerRepository,`:
   ```rust
   pub window_geometry_store: WindowGeometryStore,
   ```
4. `AppState::new`: add `window_geometry_store: sources.window_geometry_store,` in the `Self { ... }` initializer directly after `repository: sources.repository,`.
5. Add the two accessors directly after `database_path` (keep doc comments to ONE line each — the file is near its line limit):
   ```rust
   /// Cached restored geometry from the boot read; by-value copy, never a DB read.
   pub fn restored_window_geometry(&self) -> Option<WindowGeometry> {
       self.window_geometry_store.restored()
   }

   /// Crate-visible save for the shell's clean-exit write (one `set` call).
   pub(crate) fn save_window_geometry(
       &mut self,
       geometry: WindowGeometry,
   ) -> Result<(), StorageError> {
       self.window_geometry_store.save(geometry)
   }
   ```

**Line budget:** the file is currently 178 lines; the edits above add ≈ 14 → ≈ 192. The file MUST stay ≤ 200 lines: add nothing beyond the edits listed here, and if your edit would exceed 200 lines, STOP and report to the caller.

Timer state operations (`create_timer`, `apply`, `update_details`, reload) remain UNCHANGED.

### 8.2 Why this wiring is safe

- `WindowGeometryStore` is constructed once by `main.rs` (its `new` performs the single boot `get`) and then never queries again; `restored()` reads the cache (V4: "construction is the sole boot `get`").
- `save_window_geometry` is `pub(crate)`: only the shell's `on_exit` calls it; `main.rs` never saves.

### 8.3 `app_state_test_helpers.rs` edit

Add a second in-memory fixture (a SEPARATE connection from the timer repository — spec requirement) and extend `sources`:

```rust
pub(super) fn in_memory_geometry_store() -> WindowGeometryStore {
    let settings = SettingsRepository::new(Connection::open_in_memory().unwrap()).unwrap();
    WindowGeometryStore::new(settings).unwrap()
}
```

and inside `sources(repository)` add the field:

```rust
window_geometry_store: in_memory_geometry_store(),
```

`WindowGeometryStore` and `SettingsRepository` resolve through the existing `use super::*;` (they arrive via `app_state.rs`'s new `use` lines). All existing `#[path]` AppState test modules keep compiling unchanged.

---

## 9. `src/app/mod.rs` (spec §2 row)

1. Doc comment (lines 1–11): insert "the persisted window geometry store (`window_geometry`)" into the module list sentence.
2. Module declarations (alphabetical): insert `mod window_geometry;` between `mod timer_card;` and `mod window_sizing;`.
3. Re-exports — replace line 35 (`pub use window_sizing::content_size;`) with:

```rust
pub use window_geometry::{WindowGeometry, WindowGeometryStore};
pub use window_sizing::{launch_size, LaunchInput, TimerCounts};
```

Rationale (do not deviate): `WindowGeometry`/`WindowGeometryStore` are needed by the binary entry point and by the `AppState` public contract (public-field/public-return-type rules); `launch_size`/`LaunchInput`/`TimerCounts` are needed by `main.rs`. The rest of `window_sizing` stays module-private (siblings reach it via `super::window_sizing::…`). Do NOT re-export `WindowOrientation`, `SizeConstraints`, `content_size`, `constrain_size` or `minimum_size`.

---

## 10. `src/app/tempus_deck_app.rs` — shell changes (spec R3, R8, R13, R14; V17, V18)

### 10.1 Imports

Replace `use super::window_sizing;` with:

```rust
use super::window_geometry::WindowGeometry;
use super::window_sizing::{self, constrain_size, content_size, minimum_size, SizeConstraints, TimerCounts, WindowOrientation};
```

### 10.2 Struct fields + constructor

Add two private fields after `size_applied: bool,`:

```rust
orientation: WindowOrientation,
latest_geometry: Option<WindowGeometry>,
```

In `with_state`, initialize (after `size_applied: false,`):

```rust
orientation: WindowOrientation::Vertical,
latest_geometry: None,
```

The app starts in `Vertical` (spec R13); `orientation` has no setter and no runtime switch in Task 1 (Wave 5 will set it before calling the fit hook).

### 10.3 Launch one-shot (rewrite of `apply_initial_window_size_once`)

Replace the existing method body so the restore path never calls content fit (V17):

```rust
/// Launch-only one-shot guard: exactly one sizing pass on the first
/// `update` — the restored geometry when valid, otherwise the content
/// fallback. Later frames, tab switches and actions never auto-resize.
fn apply_initial_window_size_once(&mut self, ctx: &egui::Context) {
    if self.size_applied {
        return;
    }
    self.size_applied = true;
    if let Some(geometry) = self.app_state.restored_window_geometry() {
        self.apply_restored_size_once(ctx, geometry);
    } else {
        self.fit_window_to_content(ctx);
    }
}

/// Restore path (spec R8): constrain the restored inner size with the
/// current orientation and monitor, then send the effective native minimum
/// followed by the target inner size.
fn apply_restored_size_once(&self, ctx: &egui::Context, geometry: WindowGeometry) {
    let constraints = SizeConstraints {
        orientation: self.orientation,
        screen: monitor_screen(ctx),
    };
    let target = constrain_size(geometry.inner_size(), constraints);
    self.send_constrained_size(ctx, target);
}
```

### 10.4 Reusable fit hook (rewrite of `fit_window_to_content`)

```rust
/// Reusable fit (the Wave 5 orientation-switch hook): dispatches by the
/// current orientation and sends both the effective native minimum and the
/// fitted inner size. A missing monitor sends the uncapped estimate once;
/// it is never polled or retried (recorded risk, spec R4).
fn fit_window_to_content(&self, ctx: &egui::Context) {
    let constraints = SizeConstraints {
        orientation: self.orientation,
        screen: monitor_screen(ctx),
    };
    let target = constrain_size(content_size(self.orientation, self.timer_counts()), constraints);
    self.send_constrained_size(ctx, target);
}

/// Sends the effective native minimum FIRST, then the inner size (spec R8).
fn send_constrained_size(&self, ctx: &egui::Context, target: (f32, f32)) {
    let minimum = minimum_size(SizeConstraints {
        orientation: self.orientation,
        screen: monitor_screen(ctx),
    });
    ctx.send_viewport_cmd(egui::ViewportCommand::MinInnerSize(egui::Vec2::new(
        minimum.0, minimum.1,
    )));
    ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(egui::Vec2::new(target.0, target.1)));
}

/// In-memory timer counts for a fit estimate.
fn timer_counts(&self) -> TimerCounts {
    TimerCounts {
        active: self.app_state.active_timers_newest_first().len(),
        stopped: self.app_state.stopped_timers().len(),
    }
}
```

(`monitor_screen` is defined in §10.5; it is a module-level associated function without `self`.)

### 10.5 Geometry capture (spec R14)

New free (associated) helper and capture method:

```rust
/// Monitor size in logical points from the viewport input — never
/// `screen_rect`/`inner_rect` (spec R8).
fn monitor_screen(ctx: &egui::Context) -> Option<(f32, f32)> {
    ctx.input(|input| input.viewport().monitor_size)
        .map(|size| (size.x, size.y))
}

/// Caches the latest valid viewport geometry in memory (O(1) per frame, no
/// repaint request). The inner size is constrained by the current
/// orientation and monitor BEFORE caching so a close right after the first
/// frame cannot persist a pre-clamp oversize value (spec R14). When either
/// rectangle is absent/invalid the previous snapshot is retained.
fn capture_geometry_snapshot(&mut self, ctx: &egui::Context) {
    let (inner_rect, outer_rect, monitor_size) = ctx.input(|input| {
        (
            input.viewport().inner_rect,
            input.viewport().outer_rect,
            input.viewport().monitor_size,
        )
    });
    if let (Some(inner_rect), Some(outer_rect)) = (inner_rect, outer_rect) {
        let inner_size = (inner_rect.size().x, inner_rect.size().y);
        let outer_position = (outer_rect.min.x, outer_rect.min.y);
        let constraints = SizeConstraints {
            orientation: self.orientation,
            screen: monitor_size.map(|size| (size.x, size.y)),
        };
        let constrained_inner = constrain_size(inner_size, constraints);
        if let Some(geometry) = WindowGeometry::new(constrained_inner, outer_position) {
            self.latest_geometry = Some(geometry);
        }
    }
}
```

### 10.6 `update` order and `on_exit`

In `impl eframe::App for TempusDeckApp`:

1. `update`: keep the exact existing order, inserting the capture immediately after the one-shot launch — the frame flow becomes:
   `apply_initial_window_size_once(ctx)` → `capture_geometry_snapshot(ctx)` → one `now_unix()` → cards → info windows → drain → running-only repaint. Do NOT add any repaint request; the single existing `request_repaint_after` site stays unchanged (V19).
2. Append the exit hook inside the same `impl eframe::App` block:

```rust
/// Clean-exit persistence (spec R7/R14): at most one `set`, using only the
/// cached snapshot; write failure goes to stderr and shutdown continues.
fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
    if let Some(geometry) = self.latest_geometry {
        if let Err(error) = self.app_state.save_window_geometry(geometry) {
            eprintln!("Failed to save window geometry: {error}");
        }
    }
}
```

(Use the exact eframe 0.31.1 signature above — `Option<&eframe::glow::Context>`; it overrides the trait's default no-op.)

Expected file size ≈ 175–190 lines (limit 200 ✓). Rules check: every method ≤ 50 lines; nesting ≤ 2; all `if` conditions single-section; no commented-out code.

---

## 11. `src/main.rs` — boot wiring + viewport builder (spec §2 row, R8 steps 2–5; V6, V17)

### 11.1 Imports

Replace the current `use tempusdeck::app::{...}` and `use tempusdeck::persistence::{...}` blocks with:

```rust
use tempusdeck::app::{
    boot_data_dir, launch_size, AppState, AppStateSources, BootError, LaunchInput, TempusDeckApp,
    TimerCounts, WindowGeometryStore, DATABASE_FILE_NAME,
};
use tempusdeck::persistence::{SettingsRepository, StorageError, TimerRepository};
```

(`WindowGeometry` needs no import here — it flows through inference from `restored_window_geometry()`.)

### 11.2 `boot_app_state` (connection order per spec: data dir → db path → timer connection/repo → settings connection/repo → store boot read → timezone → AppState)

Replace the function with:

```rust
/// Boot chain: data dir → database path → timer connection/repository →
/// settings connection/repository → window-geometry store (its single boot
/// read) → timezone → state. Any connection/schema/get failure maps through
/// the existing `BootError::Storage` (spec §2).
fn boot_app_state() -> Result<AppState, BootError> {
    let data_directory = boot_data_dir()?;
    let database_path = data_directory.join(DATABASE_FILE_NAME);
    let timer_connection =
        rusqlite::Connection::open(&database_path).map_err(StorageError::from_rusqlite)?;
    let repository = TimerRepository::new(timer_connection)?;
    let settings_connection =
        rusqlite::Connection::open(&database_path).map_err(StorageError::from_rusqlite)?;
    let settings_repository = SettingsRepository::new(settings_connection)?;
    let window_geometry_store = WindowGeometryStore::new(settings_repository)?;
    let machine_timezone = iana_time_zone::get_timezone()?;
    Ok(AppState::new(AppStateSources {
        repository,
        window_geometry_store,
        machine_timezone,
        database_path,
    })?)
}
```

### 11.3 `main` viewport builder (spec R8 steps 3–5; no `min_inner_size` on the builder — R9)

Replace the `let native_options = ...` block with:

```rust
let mut viewport = egui::ViewportBuilder::default()
    .with_title(APP_NAME)
    .with_resizable(true)
    .with_inner_size(initial_window_size(&app_state))
    .with_clamp_size_to_monitor_size(true);
if let Some(geometry) = app_state.restored_window_geometry() {
    let (outer_x, outer_y) = geometry.outer_position();
    viewport = viewport.with_position(egui::pos2(outer_x, outer_y));
}
let native_options = eframe::NativeOptions {
    viewport,
    ..eframe::NativeOptions::default()
};
```

Rules: position is restored exactly as saved (negative coordinates allowed); with no valid record the position line is skipped entirely (platform default placement). Do NOT set `.with_min_inner_size(...)` on the builder (spec R9 — it could defeat the first-frame tiny-screen clamp).

### 11.4 `initial_window_size` (launch-size selection)

Replace the function with:

```rust
/// Initial inner size: the restored geometry when valid, otherwise the
/// vertical content fallback (no monitor is known before the window exists;
/// the first-frame clamp applies the screen cap, spec R8).
fn initial_window_size(app_state: &AppState) -> [f32; 2] {
    let (width, height) = launch_size(LaunchInput {
        restored_inner_size: app_state
            .restored_window_geometry()
            .map(|geometry| geometry.inner_size()),
        counts: TimerCounts {
            active: app_state.active_timers_newest_first().len(),
            stopped: app_state.stopped_timers().len(),
        },
    });
    [width, height]
}
```

Expected file size ≈ 85 lines ✓.

---

## 12. Container gate (spec V20 — authoritative)

1. Call `alpine-vm_vm_status` first (mandatory every time).
2. Fast compile loop while fixing errors (single command per MCP call, no chaining):
   ```sh
   docker compose -f /multi-time-counter/docker-compose.yml run --rm rust cargo check --locked
   ```
3. Formatting fix if `fmt-check` complains:
   ```sh
   docker compose -f /multi-time-counter/docker-compose.yml run --rm rust cargo fmt
   ```
4. Authoritative gate — run EXACTLY this and nothing else:
   ```sh
   docker compose -f /multi-time-counter/docker-compose.yml run --rm rust sh scripts/dev-checks.sh
   ```
   Use `timeoutMs: 1200000` on the MCP call. Acceptance: **exit code 0** AND `ALL CHECKS PASSED` covering fmt-check, check, test, clippy. Exit code is authoritative; cargo stderr may be missing from captured VM output. Host Cargo is NOT permitted. Repeat the gate after any fix until it passes.

---

## 13. Self-review checklist (before commit — implements V16–V19 static checks)

Run these and record the results in your completion summary. Each must hold:

1. **V16 (egui-free):** grep `src/app/window_geometry.rs` and `src/app/window_sizing.rs` for `eframe`/`egui` — zero matches (outside doc comments). All new public functions/methods have ≤ 2 parameters.
2. **V17 (launch wiring):** read the final `tempus_deck_app.rs` — commands are sent exactly once (guarded by `size_applied`); the restore path (`apply_restored_size_once`) does NOT call `fit_window_to_content`; the fallback path does; no other code sends `ViewportCommand::InnerSize`; no auto-fit after create/pause/resume/stop/tab switch.
3. **V18 (shutdown wiring):** `on_exit` performs at most one `save_window_geometry` call, uses only `latest_geometry`, does no read/fit/repaint, and reports write failure via `eprintln!` without panicking.
4. **V19 (style/dependency):** `git diff --stat` shows ONLY the 10 files in §1.3; `style.rs` gained exactly the 4 constants of §3 and no previous numeric value changed; `Cargo.toml`/`Cargo.lock` untouched; one `request_repaint_after` site.
5. **Line limits:** `window_sizing.rs`, `window_geometry.rs`, `window_sizing_tests.rs`, `window_geometry_tests.rs`, `app_state.rs`, `tempus_deck_app.rs`, `main.rs` each ≤ 200 lines.
6. **Rule compliance:** methods ≤ 50 lines; nesting ≤ 2; every `if`/`while` condition single-section (compound logic lives in named helpers); members private by default; no commented-out code; no magic numbers outside `style.rs`.
7. **No per-frame DB reads:** the only `SettingsRepository::get` call site is `WindowGeometryStore::new`; the only `set` call site is `WindowGeometryStore::save` (called once from `on_exit`).

---

## 14. Git commit handling (git on host; no push, no branch ops, no version bump)

1. `git status --short` and re-read `.gitignore` — verify nothing gitignored (e.g. `logs/`, `dist/`) is or would be staged.
2. Stage the 10 files EXPLICITLY (never `git add .`):
   ```sh
   git add src/app/style.rs src/app/window_sizing.rs src/app/window_sizing_tests.rs src/app/window_geometry.rs src/app/window_geometry_tests.rs src/app/app_state.rs src/app/app_state_test_helpers.rs src/app/mod.rs src/app/tempus_deck_app.rs src/main.rs
   ```
3. Verify the staged set: `git status --short` (only those 10 paths, all `A`/`M`).
4. Single commit with this message:
   ```
   feat(app): persist window geometry and restore it on launch (Task 1)
   ```
5. Confirm with `git log --oneline -3`. Do NOT push (restricted to step 5) and do NOT create/switch branches.

If the gate fails repeatedly after 3 fix attempts, STOP and report to the caller instead of improvising.

---

## 15. Documentation pointers (for step 4.4 — NOT executed in this step)

Hand these to docs-specialist (they will be stale after this step otherwise):

- `docs/egui-ui-conventions.md` §10 "Window sizing rule" — rewrite: restore-first launch, content estimate as fallback, one-shot clamp, geometry capture + clean-exit write, mode minima, Wave 5 hook = `fit_window_to_content` + orientation field.
- `.agent/project-info/architecture.md` — Module Map (`window_geometry.rs`, rewritten `window_sizing.rs`, store wiring, `on_exit` cadence) + Working Notes "Window sizing rule" bullet.
- `.agent/project-structure.md` — new `window_geometry.rs` / `window_geometry_tests.rs` entries and updated descriptions of the edited files.
- `.kilo/plans/20261214-feedback-task1-window-sizing-frontend-spec.md` §12 operator checks OP-T1-01..OP-T1-05 (V21–V25) belong to the consolidated 4.5a report — do not mark them passed from container results.

---

## 16. Acceptance mapping to the original TODO Task 1

| TODO Task 1 requirement | Where satisfied |
| --- | --- |
| Window height larger than resolution on every open, even after user resize | Fixed: user geometry persisted (`window.geometry` row, R1/R6), restored on launch (R8 steps 1–5), clamped to monitor on first frame (R8 steps 6–8, R9) — oversized restored values are capped, never re-fitted. |
| User-resized size kept across runs | Persistence cadence R7 (boot read once, clean-exit write once) implemented in `WindowGeometryStore` + shell capture/on_exit (§6, §10). |
| Content-fit ONLY on orientation switch | `fit_window_to_content` remains but runs at launch-fallback and is reserved for the Wave 5 switch (R3); both mode formulas + minima implemented egui-free with tests (R10–R13, §4–§5). |
| Vertical mode: height fits current timers, height ≤ resolution, width = card width + chrome | `vertical_content_size` + `constrain_size` (R11), numbers verified in V11. |
| Horizontal mode: width fits current timers, width ≤ resolution, height = card height + chrome | `horizontal_content_size` (R12), numbers verified in V12. |
| Guards: vertical width ≥ card width; horizontal height ≥ card height | `base_minimum` (R13) + `minimum_size` effective native minimum (V14/V15), installed via `MinInnerSize` on the first frame. |

Completion criteria for this step: all 10 files edited per §3–§11; gate exit 0 + `ALL CHECKS PASSED`; self-review §13 all green; one commit per §14; explicit summary of what was done and what was NOT done returned to the caller.
