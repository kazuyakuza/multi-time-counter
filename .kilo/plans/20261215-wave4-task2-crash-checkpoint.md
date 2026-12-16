# Plan — Wave 4 Task 2: Crash Checkpoint (step 4.1b Analysis & Planning)

- **Workflow step:** 4.1b only (implementation planning). No `src/` change, no commit, no gate
  run is performed by this document.
- **Date:** 2026-12-15 · **Branch:** `feat/wave4-persistence-recovery` · **Authority TODO:**
  `.agent/todos/20261209/20261209-todo-6-wave4-persistence-recovery.md`, **Task 2 only**.
- **Normative front-end input (must be implemented verbatim):**
  `.kilo/plans/20261215-wave4-task2-crash-checkpoint-frontend-spec.md` (R1–R22, V1–V27,
  OP-T2-1..9). Every requirement R# below refers to that spec.
- **Global decision:** `.kilo/plans/20261215-wave4-persistence-recovery.md` D2 (restore =
  keep-timers-as-is + dismiss; Pause-all fallback).
- **Target implementer:** JUNIOR developer under 50% restriction. All structural, architectural
  and scope decisions are encoded here; no open choices. If any pinned boundary does not fit,
  STOP and report to the planner (spec R17) — never improvise.

---

## 0. Encoded design decisions (do not re-derive)

1. **D2 wording:** "checkpoint diff exceeds 5 minutes" = `now - saved_at >= 300` seconds;
   equality is stale; missing row or negative (future) diff is not stale (spec §1, R3).
2. **Ownership:** `AppState` privately owns a new egui-free `CheckpointStore` (window-geometry
   store precedent). `AppStateSources` gains a `checkpoint_store: CheckpointStore` field (the
   STORE, not the raw repository). The shell never touches `CheckpointRepository`.
3. **Dialog ownership:** `TempusDeckApp` owns only the egui-free `CrashRecoveryDialogState`
   (one-shot, opened at construction from the cached boot staleness; never in `AppState`, never
   in egui memory, never reopened).
4. **Timestamp-only mechanism:** every scheduled row is
   `{ active_timer_id: None, snapshot_state: TimerState::Running, saved_at: now }`. Loaded
   legacy id/state values are ignored for recovery decisions.
5. **Cadence:** first RUNNING frame saves immediately; later saves only when the in-memory
   baseline is ≥ 300 s old; a failed attempt is throttled by a separate retry baseline; the boot
   row seeds the baseline across restart.
6. **Restore = keep already-reloaded timers exactly as persisted + dismiss. No timer mutation,
   no checkpoint clear, no TabAction.** Pause-all = one existing `Apply(Pause)` per click-time
   RUNNING id (ascending persisted-creation slice order). Neither clears the row.
7. **Clean exit is the sole clear site:** `on_exit` clears first (unconditional), then the
   existing geometry save; stderr on failure; no predicate, no pre-read, no retry.
8. **No new repaint site, no new clock read, no scheduler thread/timer, no `TabAction`
   variant, no `DebounceAction` variant, no schema/SQL/persistence change, no new dependency.**

---

## 1. Research findings (current state, verified)

| File (src/) | Lines today | Touched? | Notes |
|---|---|---|---|
| `persistence/checkpoint_repository.rs` | 71 | **NO** | `save/load/clear` exist; single row id=1; SQL in `statements.rs` |
| `persistence/checkpoint_snapshot.rs` | 10 | **NO** | `Copy` DTO, fields pub |
| `persistence/schema.rs` | 107 | **NO** | `checkpoint` table exists; `SCHEMA_VERSION` = 1 unchanged |
| `app/app_state.rs` | 199 | YES | at cap — geometry accessors MUST move to `app_state/geometry.rs` |
| `app/app_state_sources.rs` | 14 | YES | gains `checkpoint_store` field |
| `app/app_state_test_helpers.rs` | 43 | YES | fixture gains empty store |
| `app/action_drain_pause_all_test_helpers.rs` | 90 | YES | `local_sources` gains the field (test-only) |
| `app/action_drain_repaint_test_helpers.rs` | 110 | YES | same (test-only) |
| `app/main.rs (src/main.rs)` | 87 | YES | boot chain gains 3rd connection + store |
| `app/mod.rs (src/app/mod.rs)` | 47 | YES | declares/re-exports |
| `app/tempus_deck_app.rs` | 148 | YES | field + wiring + on_exit clear |
| `app/debounce.rs` | 127 | YES | two new global gates |
| `app/debounce_tests.rs` | 185 | **NO (frozen)** | new gate tests go to a separate `#[path]` file |
| `app/style.rs` | 120 | YES | one token |
| `app/tabs.rs` | 195 | **NO** | no production change |
| `app/action_drain.rs` | 185 | **NO** | no production change |
| `app/history_restore_dialog_state.rs` | 51 | **NO** | precedent only |
| `app/history_restore_dialog.rs` | 63 | **NO** | precedent only |
| `app/pause_all_button.rs` | 51 | **NO** | Apply(Pause)-queue precedent only |

**Persistence-layer additions: NONE.** `CheckpointRepository` already has `save`/`load`/`clear`;
SQL text lives only in `persistence/` and is not touched. The only "missing" piece is the boot
call — `CheckpointStore::new` performs exactly one production `load` (R2). Existing
`src/persistence/tests/checkpoint_repository_tests.rs` stays unchanged (R20).

**Reused existing APIs only** (no new egui surface beyond what `history_restore_dialog.rs`
already uses: `egui::Modal::new(...).show(ctx, closure)` + `should_close()`, `add_enabled`,
`request_focus`).

---

## 2. Step A — CheckpointStore + AppState integration + boot wiring

### 2.1 NEW `src/app/checkpoint_store.rs` (≤200 lines)

```rust
//! egui-free crash-checkpoint store: owns `CheckpointRepository`, performs the
//! sole boot `load`, caches the stale startup decision, tracks the in-memory
//! cadence/retry baselines, saves due timestamp-only snapshots and clears on
//! clean exit. No eframe/egui import and no wall-clock call — every `now` is
//! supplied by the caller (spec 3.2, R15).

use crate::domain::{TimerState, UnixSeconds};
use crate::persistence::{CheckpointRepository, CheckpointSnapshot, StorageError};

/// Nonvisual cadence/staleness constant; never in `style.rs`, never duplicated
/// in the dialog, never replaced by a duration literal at call sites (spec 3.2).
const CHECKPOINT_INTERVAL_SECONDS: i64 = 300;

pub struct CheckpointStore {
    repository: CheckpointRepository,
    last_saved_at: Option<UnixSeconds>,
    last_save_attempt_at: Option<UnixSeconds>,
    startup_crash_checkpoint: Option<CheckpointSnapshot>,
}
```

Methods (exact contracts, spec 3.2):

```rust
impl CheckpointStore {
    /// Exactly one repository `load`. Seeds both cadence baselines from the
    /// loaded `saved_at`; caches the loaded snapshot only when stale. Errors
    /// propagate to boot (R2/R3).
    pub fn new(
        mut repository: CheckpointRepository,
        now: UnixSeconds,
    ) -> Result<Self, StorageError> {
        let loaded = repository.load()?;
        let last_saved_at = loaded.map(|snapshot| snapshot.saved_at);
        let startup_crash_checkpoint =
            loaded.filter(|snapshot| interval_reached(now, snapshot.saved_at));
        Ok(Self {
            repository,
            last_saved_at,
            last_save_attempt_at: last_saved_at,
            startup_crash_checkpoint,
        })
    }

    /// Cached `Copy` boot decision; never queries SQLite, never recomputes
    /// against a later clock (R3/R8).
    pub(crate) fn startup_crash_checkpoint(&self) -> Option<CheckpointSnapshot> {
        self.startup_crash_checkpoint
    }

    /// R4 scheduling: no RUNNING timers → `Ok(false)` with no write and no
    /// baseline change; otherwise attempt only when the attempt baseline is
    /// ≥ 300 s old (or `None`). Success sets BOTH baselines to `now` and
    /// returns `Ok(true)`; failure sets ONLY the attempt baseline and
    /// returns the error (300-second write-failure throttle, R6).
    pub(crate) fn save_if_due(
        &mut self,
        has_running_timers: bool,
        now: UnixSeconds,
    ) -> Result<bool, StorageError> {
        if !has_running_timers {
            return Ok(false);
        }
        if !self.save_is_due(now) {
            return Ok(false);
        }
        self.attempt_save(now)
    }

    /// One repository `clear` even when no row exists; on success resets
    /// every cached cadence/startup value (R7, test 7).
    pub(crate) fn clear(&mut self) -> Result<(), StorageError> {
        self.repository.clear()?;
        self.last_saved_at = None;
        self.last_save_attempt_at = None;
        self.startup_crash_checkpoint = None;
        Ok(())
    }

    fn save_is_due(&self, now: UnixSeconds) -> bool {
        self.last_save_attempt_at
            .is_none_or(|baseline| interval_reached(now, baseline))
    }

    fn attempt_save(&mut self, now: UnixSeconds) -> Result<bool, StorageError> {
        let outcome = self.repository.save(timestamp_only_snapshot(now));
        match outcome {
            Ok(()) => {
                self.last_saved_at = Some(now);
                self.last_save_attempt_at = Some(now);
                Ok(true)
            }
            Err(error) => {
                self.last_save_attempt_at = Some(now);
                Err(error)
            }
        }
    }
}

/// Timestamp-only crash marker (R1): the id/state columns are schema
/// placeholders; only `saved_at` is meaningful.
fn timestamp_only_snapshot(now: UnixSeconds) -> CheckpointSnapshot {
    CheckpointSnapshot {
        active_timer_id: None,
        snapshot_state: TimerState::Running,
        saved_at: now,
    }
}

/// The single staleness/cadence predicate: `now - since >= 300` (D2/R3/R4).
/// A future `since` yields a negative diff and is never true.
fn interval_reached(now: UnixSeconds, since: UnixSeconds) -> bool {
    now.seconds_since(since) >= CHECKPOINT_INTERVAL_SECONDS
}

#[cfg(test)]
#[path = "checkpoint_store_tests.rs"]
mod tests;
```

Notes:
- `is_none_or` mirrors the existing `debounce.rs` gate style (single-section boolean rule is
  satisfied by the early returns; no `&&` in any `if`).
- `last_saved_at` is a spec-mandated field (3.2); the decision logic reads only
  `last_save_attempt_at` (which equals `last_saved_at` in normal operation, R4).
- The file must contain NO `SystemTime`/`Instant`/clock import (R2/R15/V18).

### 2.2 NEW `src/app/checkpoint_store_tests.rs` (≤200 lines, R18 — nine tests)

Declared from `checkpoint_store.rs` via `#[cfg(test)] #[path]`. Uses real in-memory SQLite and
supplied `UnixSeconds` values; NO clock function anywhere. Compact shared helpers; every
test/helper ≤50 lines; file ≤200 lines (if it cannot fit, STOP and report — R17).

Helpers:

```rust
use rusqlite::Connection;

use super::*;

fn in_memory_repository() -> CheckpointRepository {
    CheckpointRepository::new(Connection::open_in_memory().unwrap()).unwrap()
}

fn open_store(now: i64) -> CheckpointStore {
    CheckpointStore::new(in_memory_repository(), UnixSeconds::new(now)).unwrap()
}

/// Seeds one row directly, then hands the repository back for a `CheckpointStore::new`.
fn seed_row(saved_at: i64, state: TimerState) -> CheckpointRepository {
    let mut repository = in_memory_repository();
    repository
        .save(CheckpointSnapshot {
            active_timer_id: None,
            snapshot_state: state,
            saved_at: UnixSeconds::new(saved_at),
        })
        .unwrap();
    repository
}

/// Recovers the parent-private repository (tests are a child module and may
/// destructure the private fields; spec R18).
fn repository_of(store: CheckpointStore) -> CheckpointRepository {
    let CheckpointStore { repository, .. } = store;
    repository
}
```

Exact test names + assertions:

1. **`first_running_checkpoint_saves_immediately`** — empty store at 1000;
   `save_if_due(true, 1000)` → `Ok(true)`; destructure, `repository.load()` → `Some(snapshot)`
   with `saved_at == UnixSeconds::new(1000)`, `active_timer_id == None`,
   `snapshot_state == TimerState::Running`.
2. **`checkpoint_cadence_has_exact_299_300_boundaries`** — save at 1000; at 1299 → `Ok(false)`
   and row `saved_at` still 1000; at 1300 → `Ok(true)` and row 1300; repeat the 1599/1600 pair.
3. **`loaded_checkpoint_seeds_cadence_across_restart`** — save at 1000; recover repository;
   `CheckpointStore::new(repository, 1100)` → `startup_crash_checkpoint()` is `None` (diff
   100 not stale); `save_if_due(true, 1299)` → false; `save_if_due(true, 1300)` → true.
   Proves restart does not restart the interval.
4. **`startup_staleness_has_exact_299_300_boundaries`** — empty store → no startup snapshot;
   row at 1000 reopened at 1299 → `None`; reopened at 900 (negative/future diff) → `None`;
   reopened at 1300 → `Some` with `saved_at == UnixSeconds::new(1000)`.
5. **`no_running_or_backward_clock_does_not_save`** — `save_if_due(false, 5000)` → false and
   row/baselines unchanged (later save at 1000 still succeeds immediately proves baselines
   untouched); after a save at 1000, `save_if_due(true, 999)` → false and row still 1000.
6. **`legacy_snapshot_fields_do_not_drive_recovery`** — `seed_row(1000, TimerState::Paused)`;
   reopen at 1300 → startup snapshot cached (timestamp-only decision, state ignored); then
   `save_if_due(true, 1300)` → true and the reloaded row has `snapshot_state == Running` and
   `active_timer_id == None` (marker replaced the legacy fields).
7. **`clear_removes_checkpoint_and_restarts_schedule`** — save at 1000; `clear()` → ok;
   `startup_crash_checkpoint()` → `None`; recovered `repository.load()` → `None`; a fresh
   store built from that repository saves immediately at any time (schedule reset).
8. **`failed_save_is_throttled_300_seconds`** — fixture per spec R18.8:

   ```rust
   let mut connection = Connection::open_in_memory().unwrap();
   crate::persistence::apply_schema(&mut connection).unwrap();
   connection.execute_batch("PRAGMA query_only = ON;").unwrap();
   let repository = CheckpointRepository::new(connection).unwrap();
   let mut store = CheckpointStore::new(repository, UnixSeconds::new(1000)).unwrap();
   assert!(store.save_if_due(true, UnixSeconds::new(1000)).is_err());
   assert!(!store.save_if_due(true, UnixSeconds::new(1299)).unwrap()); // throttled
   assert!(store.save_if_due(true, UnixSeconds::new(1300)).is_err());  // retried once
   assert!(repository_of(store).load().unwrap().is_none());
   ```

   (`PRAGMA foreign_keys = ON` and the `user_version` read inside
   `CheckpointRepository::new` do not write the DB file, so they succeed under
   `query_only`; the schema was applied BEFORE enabling it, per spec.) If this fixture
   errors unexpectedly, STOP and report to the planner — do not invent another failure
   injection.
9. **`startup_decision_is_cached_from_single_boot_load`** — `seed_row(1000, Running)`;
   `CheckpointStore::new(repository, 1300)`; assert cached snapshot `saved_at == 1000`; then
   overwrite the row DIRECTLY through the parent-private field
   (`store.repository.save(... saved_at = 9000 ...)`); assert the cached startup snapshot
   still reports 1000 AND the cadence baseline still derives from 1000
   (`save_if_due(true, 1299)` → false, `save_if_due(true, 1300)` → true) — proving no second
   load ever happened.

### 2.3 NEW `src/app/app_state/checkpointing.rs` (~25 lines, spec 3.3)

```rust
//! Private `AppState` child for crash-checkpoint operations (spec 3.3): the
//! cached boot staleness, the post-drain due-save and the clean-exit clear.
//! Delegates all persistence to the owned `CheckpointStore`; no repository
//! read, no timer-list reload.

use crate::domain::UnixSeconds;
use crate::persistence::StorageError;

use super::AppState;

impl AppState {
    /// Cached boot decision only; never recomputed (R3/R8).
    pub(crate) fn stale_crash_checkpoint_exists(&self) -> bool {
        self.checkpoint_store.startup_crash_checkpoint().is_some()
    }

    /// Captures `has_running_timers()` from the in-memory RUNNING slice, then
    /// delegates; no timer-list reload and no repository read (R5).
    pub(crate) fn save_checkpoint_if_due(&mut self, now: UnixSeconds) -> Result<bool, StorageError> {
        let has_running_timers = self.has_running_timers();
        self.checkpoint_store.save_if_due(has_running_timers, now)
    }

    /// The sole clean-exit clear delegate (R7).
    pub(crate) fn clear_checkpoint(&mut self) -> Result<(), StorageError> {
        self.checkpoint_store.clear()
    }
}
```

### 2.4 NEW `src/app/app_state/geometry.rs` (~20 lines — pure extraction, R17)

Move `restored_window_geometry` and `save_window_geometry` UNCHANGED out of `app_state.rs`:

```rust
//! Private `AppState` child holding the unchanged window-geometry accessors
//! (moved verbatim from `app_state.rs` to free line-cap room; no behavior
//! change, spec R17).

use crate::app::window_geometry::WindowGeometry;
use crate::persistence::StorageError;

use super::AppState;

impl AppState {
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
}
```

### 2.5 EDIT `src/app/app_state.rs` (199 → ~190 lines)

1. Add imports: `use super::checkpoint_store::CheckpointStore;` and narrow the geometry import
   to `use super::window_geometry::WindowGeometryStore;` (`WindowGeometry` is no longer named
   in this file).
2. Add the private field `checkpoint_store: CheckpointStore,` to the struct (after
   `window_geometry_store`).
3. In `AppState::new`, add `checkpoint_store: sources.checkpoint_store,` (field-by-field move,
   same as the existing lines).
4. DELETE the two moved geometry methods from the `impl` block (they now live in
   `app_state/geometry.rs`).
5. Declare the two production child modules beside the existing `mod history_removals;`:

```rust
mod checkpointing;
mod geometry;
```

6. Amend the module doc comment minimally: mention that crash-checkpoint persistence goes
   through the owned `CheckpointStore` (child `checkpointing`) and geometry accessors moved to
   the `geometry` child. Keep it short (self-documenting code rule).
7. Do NOT touch any test-module declaration at the bottom; do NOT touch any other method.

### 2.6 EDIT `src/app/app_state_sources.rs` (14 → ~17 lines)

```rust
use super::checkpoint_store::CheckpointStore;

pub struct AppStateSources {
    pub repository: TimerRepository,
    pub window_geometry_store: WindowGeometryStore,
    pub checkpoint_store: CheckpointStore,
    pub machine_timezone: String,
    pub database_path: PathBuf,
}
```

Field ordered to match the boot chain; no logic (spec 3.1).

### 2.7 EDIT `src/app/app_state_test_helpers.rs` (43 → ~53 lines)

Add (after `in_memory_geometry_store`):

```rust
use crate::app::CheckpointStore;
use crate::persistence::CheckpointRepository;

/// Empty in-memory checkpoint store with a FIXED injected boot time for the
/// existing `AppState` fixtures (spec 3.1); no fixture writes a checkpoint.
pub(super) fn in_memory_checkpoint_store() -> CheckpointStore {
    let repository = CheckpointRepository::new(Connection::open_in_memory().unwrap()).unwrap();
    CheckpointStore::new(repository, UnixSeconds::new(0)).unwrap()
}
```

Then add `checkpoint_store: in_memory_checkpoint_store(),` inside the existing
`pub(super) fn sources(repository: TimerRepository) -> AppStateSources` struct literal
(signature unchanged so no call site churns). `UnixSeconds` is already reachable via
`use super::*;`.

### 2.8 EDIT the two drain-test fixture files (test-only, R20)

- `src/app/action_drain_pause_all_test_helpers.rs` (90 → ~95): import
  `use crate::app::CheckpointStore;` + `use crate::persistence::CheckpointRepository;` and add
  to `local_sources`'s struct literal:
  `checkpoint_store: CheckpointStore::new(CheckpointRepository::new(Connection::open_in_memory().unwrap()).unwrap(), UnixSeconds::new(0)).unwrap(),`
- `src/app/action_drain_repaint_test_helpers.rs` (110 → ~115): identical one-field addition.

No behavior of these suites changes — scheduling is shell-invoked only, so no drain test writes
a checkpoint.

### 2.9 EDIT `src/main.rs` (87 → ~97 lines, R2)

Amend the boot chain exactly as pinned (order: timer repo → settings repo →
`WindowGeometryStore` boot read → checkpoint repo → `CheckpointStore::new(repo, now_unix())` →
timezone → sources → state):

```rust
use tempusdeck::app::{
    boot_data_dir, launch_size, now_unix, AppState, AppStateSources, BootError, CheckpointStore,
    LaunchInput, TempusDeckApp, TimerCounts, WindowGeometryStore, DATABASE_FILE_NAME,
};
use tempusdeck::persistence::{
    CheckpointRepository, SettingsRepository, StorageError, TimerRepository,
};
```

In `boot_app_state`, insert after `let window_geometry_store = WindowGeometryStore::new(...)?;`
and BEFORE `let machine_timezone = ...`:

```rust
let checkpoint_connection =
    rusqlite::Connection::open(&database_path).map_err(StorageError::from_rusqlite)?;
let checkpoint_repository = CheckpointRepository::new(checkpoint_connection)?;
let checkpoint_store = CheckpointStore::new(checkpoint_repository, now_unix())?;
```

And add `checkpoint_store,` to the `AppStateSources { ... }` literal. Update the
`boot_app_state` doc comment to list the new chain steps. `TempusDeckApp::with_state` stays at
two arguments; no other `main.rs` change. Boot storage failures keep propagating through
`BootError::Storage` via `?`.

### 2.10 EDIT `src/app/mod.rs` (47 → ~53 lines, R17)

```rust
mod checkpoint_store;
mod crash_recovery_dialog;
mod crash_recovery_dialog_state;
```
(alphabetical placement among the existing private `mod` list) plus:

```rust
pub use checkpoint_store::CheckpointStore;
```

(only new public re-export; dialog/renderer/debounce-internals stay private). Update the module
doc comment list to name the crash modules.

### 2.11 Gate + commit A

- Container gate (see §6): must exit 0 with `ALL CHECKS PASSED` BEFORE the commit.
- Commit A: stage ONLY the files touched in §2.1–2.10 + `Cargo.toml`/`Cargo.lock` if unchanged
  → skip them (they must be unchanged). Message:

```text
feat(checkpoint): timestamp-only crash-checkpoint store with boot staleness and 300s cadence
```

---

## 3. Step B — Dialog state/renderer + shell wiring + debounce gates + style token

### 3.1 EDIT `src/app/debounce.rs` (127 → ~157 lines, R13)

Add beside the existing global gates (fields, both constructors, four methods):

```rust
    crash_restore_last_used: Option<Instant>,
    crash_pause_all_last_used: Option<Instant>,

    /// `true` while the crash-modal `Restore` button may be clicked again
    /// (independent global 300 ms gate; Task 2 spec R13).
    pub fn allow_crash_restore(&self) -> bool {
        self.crash_restore_last_used
            .is_none_or(|last_used| self.gate_open(last_used))
    }

    pub fn mark_crash_restore_used(&mut self) {
        self.crash_restore_last_used = Some((self.now_fn)());
    }

    /// `true` while the crash-modal `Pause all` button may be clicked again
    /// (independent of `allow_pause_all`; Task 2 spec R13).
    pub fn allow_crash_pause_all(&self) -> bool {
        self.crash_pause_all_last_used
            .is_none_or(|last_used| self.gate_open(last_used))
    }

    pub fn mark_crash_pause_all_used(&mut self) {
        self.crash_pause_all_last_used = Some((self.now_fn)());
    }
```

Initialize both to `None` in `new` AND `with_now_fn`. NO new `DebounceAction` variant, no
sentinel id, `BUTTON_DEBOUNCE_MS`/`DEBOUNCE_WINDOW` reused unchanged. Update the module doc
comment to list the two new gates. `debounce_tests.rs` (185 lines) stays UNTOUCHED.

### 3.2 NEW `src/app/debounce_crash_recovery_tests.rs` (~75 lines, R19 tests 6–8)

Declared from `debounce.rs` as a SECOND test module:

```rust
#[cfg(test)]
#[path = "debounce_crash_recovery_tests.rs"]
mod crash_recovery_tests;
```

Local copies of the established fake-`Instant` fixture (the helpers of `debounce_tests.rs` are
private to that module — spec says "local copy"):

```rust
fn fake_clock() -> (DebounceClock, Rc<Cell<Instant>>) { /* same pattern as debounce_tests.rs */ }
fn advance(clock_time: &Rc<Cell<Instant>>, millis: u64) { /* same */ }
```

Tests:

6. **`crash_restore_gate_has_the_same_300ms_window`** — `mark_crash_restore_used()`; at
   +299 ms `allow_crash_restore()` false; at +300 ms true.
7. **`crash_pause_all_gate_has_the_same_300ms_window`** — same boundary for
   `allow_crash_pause_all` / `mark_crash_pause_all_used`.
8. **`crash_gates_are_independent_of_each_other_and_existing_gates`** — three blocks:
   a) for each of the 7 existing marks (Transition(Pause), OpenInfo, SaveDetails,
   RemoveHistoryTimer via `mark_used(1, …)`, `mark_creation_used`,
   `mark_history_restore_prompt_used`, `mark_history_restore_used`) use a fresh clock, apply
   the mark, assert BOTH `allow_crash_restore()` and `allow_crash_pause_all()` stay true
   (use a marker-closure array `[&dyn Fn(&mut DebounceClock); 7]` like the Task 5 test);
   b) fresh clock, `mark_crash_restore_used()` → `allow_crash_pause_all()` true and all seven
   existing allow-methods true (named helper `assert_existing_gates_open(&clock)` listing the
   seven calls);
   c) fresh clock, `mark_crash_pause_all_used()` → `allow_crash_restore()` true and all seven
   existing allows true (the existing `allow_pause_all` included).

### 3.3 EDIT `src/app/style.rs` (120 → ~125 lines, R9/V12)

Exactly one new constant (placed after `HISTORY_ACTION_SPACING`):

```rust
/// Vertical gap between the crash-recovery modal's question and its
/// Restore/Pause-all row (Wave 4 Task 2 spec R9).
pub const CRASH_RECOVERY_DIALOG_SPACING: f32 = 8.0;
```

No other value changes; amend the module doc comment's token list minimally.

### 3.4 NEW `src/app/crash_recovery_dialog_state.rs` (~50 lines, spec 3.4)

```rust
//! Egui-free one-shot startup state for the crash-recovery notice: boot-open/
//! closed, a one-shot Pause-all focus request and the Restore/Pause-all/
//! dismiss transitions. No repository, timer, egui, clock or reopen
//! operation — the prompt cannot reappear in the same process (R8).

#[derive(Default)]
pub struct CrashRecoveryDialogState {
    open: bool,
    pending_pause_all_focus: bool,
}

impl CrashRecoveryDialogState {
    /// Opens (and arms the one-shot Pause-all focus) only when the cached boot
    /// staleness is true; otherwise closed with no focus request (R8/R12).
    pub fn new(stale_checkpoint_exists: bool) -> Self {
        let mut state = Self::default();
        if stale_checkpoint_exists {
            state.open = true;
            state.pending_pause_all_focus = true;
        }
        state
    }

    pub fn is_open(&self) -> bool {
        self.open
    }

    /// True exactly once for the boot opening, then false forever (no rearm
    /// while open — there is deliberately NO `open`/`reopen`/`evaluate` API).
    pub fn take_pause_all_focus_request(&mut self) -> bool {
        let requested = self.pending_pause_all_focus;
        self.pending_pause_all_focus = false;
        requested
    }

    /// If open: close, clear focus, grant permission once; if closed: false.
    pub fn confirm_restore(&mut self) -> bool {
        self.close_granting_permission()
    }

    /// Same close/permission semantics for the Pause-all choice (R11).
    pub fn confirm_pause_all(&mut self) -> bool {
        self.close_granting_permission()
    }

    /// Escape/backdrop dismissal: closes without granting either choice (R12).
    pub fn dismiss(&mut self) {
        self.open = false;
        self.pending_pause_all_focus = false;
    }

    fn close_granting_permission(&mut self) -> bool {
        if !self.open {
            return false;
        }
        self.dismiss();
        true
    }
}

#[cfg(test)]
#[path = "crash_recovery_dialog_state_tests.rs"]
mod tests;
```

### 3.5 NEW `src/app/crash_recovery_dialog_state_tests.rs` (~70 lines, R19 tests 1–5)

Declared from the state module via `#[path]`. No egui context, no fixtures needed:

1. **`no_stale_checkpoint_starts_closed`** — for both `CrashRecoveryDialogState::new(false)`
   and `CrashRecoveryDialogState::default()`: `is_open()` false; `confirm_restore()` false;
   `confirm_pause_all()` false; `take_pause_all_focus_request()` false.
2. **`stale_checkpoint_opens_with_one_pause_focus`** — `new(true)`: `is_open()` true; first
   focus take true; second take false; a further take while still open stays false.
3. **`restore_confirmation_closes_exactly_once`** — `new(true)`; first `confirm_restore()`
   true and `is_open()` false; second `confirm_restore()` false; afterwards
   `confirm_pause_all()` false and `take_pause_all_focus_request()` false.
4. **`pause_confirmation_closes_exactly_once`** — `new(true)`; first `confirm_pause_all()`
   true, second false; `confirm_restore()` false afterwards.
5. **`dismiss_grants_neither_choice_and_clears_focus`** — `new(true)`; `dismiss()`; `is_open()`
   false; `confirm_restore()` false; `confirm_pause_all()` false; focus take false (and it
   cannot be rearmed — no reopen API exists).

### 3.6 NEW `src/app/crash_recovery_dialog.rs` (~65 lines, R9–R13)

```rust
//! Thin real `egui::Modal` renderer for the one-shot crash-recovery notice
//! (Task 2, R9–R13): exact text, Restore→Pause-all row, deferred per-id Pause
//! actions, one-shot Pause-all focus, independent debounce gates and
//! backdrop/Escape dismissal. No repository, AppState or domain mutation.

use eframe::egui;

use super::crash_recovery_dialog_state::CrashRecoveryDialogState;
use super::debounce::DebounceClock;
use super::style;
use super::tabs::TabAction;
use crate::domain::TimerAction;
use crate::persistence::StoredTimer;

/// Param-object exception to the max-args rule: everything one modal frame
/// needs. `running_timers` is the LIVE RUNNING-only slice; ids are captured
/// ONLY on an accepted Pause-all click (no per-frame allocation, R15).
pub struct CrashRecoveryDialogView<'a> {
    pub state: &'a mut CrashRecoveryDialogState,
    pub running_timers: &'a [StoredTimer],
    pub debounce: &'a mut DebounceClock,
    pub actions: &'a mut Vec<TabAction>,
}

impl CrashRecoveryDialogView<'_> {
    pub fn show(&mut self, ctx: &egui::Context) {
        let modal_response = egui::Modal::new(egui::Id::new("crash_recovery_restore"))
            .show(ctx, |modal_ui| self.render_content(modal_ui));
        if modal_response.should_close() {
            self.state.dismiss();
        }
    }

    /// Fixed content order (R9): two Body labels, one style-token gap, ONE
    /// horizontal_wrapped row — full-word `Restore` first, then `Pause all`.
    fn render_content(&mut self, modal_ui: &mut egui::Ui) {
        modal_ui.label("TempusDeck did not close cleanly.");
        modal_ui.label("Restore running timers from their saved timestamps?");
        modal_ui.add_space(style::CRASH_RECOVERY_DIALOG_SPACING);
        modal_ui.horizontal_wrapped(|row| {
            self.render_restore_button(row);
            self.render_pause_all_button(row);
        });
    }

    /// Restore = acknowledge only (R10): mark gate → confirm → no action.
    fn render_restore_button(&mut self, row: &mut egui::Ui) {
        let enabled = self.debounce.allow_crash_restore();
        let response = row.add_enabled(enabled, egui::Button::new("Restore"));
        if response.clicked() {
            self.debounce.mark_crash_restore_used();
            self.state.confirm_restore();
        }
    }

    /// Pause all is the sole state-changing fallback (R11); the one-shot
    /// initial focus goes here (R12).
    fn render_pause_all_button(&mut self, row: &mut egui::Ui) {
        let enabled = self.debounce.allow_crash_pause_all();
        let response = row.add_enabled(enabled, egui::Button::new("Pause all"));
        if self.state.take_pause_all_focus_request() {
            response.request_focus();
        }
        if response.clicked() {
            self.debounce.mark_crash_pause_all_used();
            if self.state.confirm_pause_all() {
                self.queue_pause_all();
            }
        }
    }

    /// One existing `Apply(Pause)` per click-time RUNNING id in slice order
    /// (ascending persisted creation id); no new TabAction, no debounce
    /// marking per timer (R11).
    fn queue_pause_all(&mut self) {
        let running_ids: Vec<i64> = self.running_timers.iter().map(StoredTimer::id).collect();
        for timer_id in running_ids {
            self.actions.push(TabAction::Apply {
                timer_id,
                action: TimerAction::Pause,
            });
        }
    }
}
```

Notes:
- NO `AppState`, snapshot, timestamp, clock or native-frame field (spec 3.4).
- `should_close()` after `show()` owns Escape-while-topmost and backdrop; calling `dismiss`
  on an already-closed state is a harmless no-op, and `confirm_*` only grants while open —
  the R12 precedence (Restore → Pause all → should_close) and the closed-state second line of
  defense (R13) hold without extra flags.
- The renderer is untested by design (conventions §8; declared as an untested renderer).

### 3.7 NEW `src/app/tempus_deck_app/recovery.rs` (~50 lines, spec 3.1)

```rust
//! Private shell child for Task 2 crash-recovery orchestration: crash-modal
//! construction, the post-drain due-save/error report and the clean-exit
//! checkpoint clear. Child-module access keeps the shell fields private and
//! the parent below the file cap (spec R17).

use eframe::egui;

use super::TempusDeckApp;
use super::super::crash_recovery_dialog::CrashRecoveryDialogView;
use super::super::tabs::TabAction;
use crate::domain::UnixSeconds;

impl TempusDeckApp {
    /// Crash modal, only while its boot-created state is open (R8/R9).
    pub(super) fn show_crash_recovery_dialog(
        &mut self,
        ctx: &egui::Context,
        actions: &mut Vec<TabAction>,
    ) {
        if !self.crash_recovery_dialog.is_open() {
            return;
        }
        let mut view = CrashRecoveryDialogView {
            state: &mut self.crash_recovery_dialog,
            running_timers: self.app_state.running_timers(),
            debounce: &mut self.debounce,
            actions,
        };
        view.show(ctx);
    }

    /// Post-drain scheduling with the SAME frame `now`; skipped entirely while
    /// the prompt is open so the stale evidence stays untouched (R5). A failed
    /// due save is stderr-only and throttled by the store (R6).
    pub(super) fn save_checkpoint_after_drain(&mut self, now: UnixSeconds) {
        if self.crash_recovery_dialog.is_open() {
            return;
        }
        if let Err(error) = self.app_state.save_checkpoint_if_due(now) {
            eprintln!("Failed to save checkpoint: {error}");
        }
    }

    /// Clean exit is the sole clear site: unconditional, before the geometry
    /// save, stderr on failure, shutdown continues (R7).
    pub(super) fn clear_checkpoint_on_exit(&mut self) {
        if let Err(error) = self.app_state.clear_checkpoint() {
            eprintln!("Failed to clear checkpoint: {error}");
        }
    }
}
```

(The exact `use super::super::…` vs `crate::app::…` paths may be normalized by rustfmt/clippy;
behavior must match this sketch.)

### 3.8 EDIT `src/app/tempus_deck_app.rs` (148 → ~160 lines, spec 3.5, R7)

1. Add `mod recovery;` beside `mod window;` and
   `use super::crash_recovery_dialog_state::CrashRecoveryDialogState;`.
2. Add the field `crash_recovery_dialog: CrashRecoveryDialogState,` to the struct.
3. Constructor — read staleness BEFORE moving `AppState` (two arguments unchanged):

```rust
pub fn with_state(creation_context: &eframe::CreationContext<'_>, app_state: AppState) -> Self {
    style::apply(&creation_context.egui_ctx);
    let stale_checkpoint_exists = app_state.stale_crash_checkpoint_exists();
    Self {
        app_state,
        // …existing fields unchanged…
        history_restore_dialog: HistoryRestoreDialogState::default(),
        crash_recovery_dialog: CrashRecoveryDialogState::new(stale_checkpoint_exists),
    }
}
```

4. In `update`, insert exactly two call sites per the pinned order (spec 3.5):

```rust
self.show_history_restore_dialog(ctx, &mut actions);
self.show_crash_recovery_dialog(ctx, &mut actions);          // step 4: crash modal
let repaint_required = self.drain_actions(actions);
self.save_checkpoint_after_drain(now);                       // step 6: post-drain scheduling
if repaint_required {                                        // step 7: unchanged two repaint sites
    ctx.request_repaint();
}
if self.app_state.has_running_timers() {
    ctx.request_repaint_after(Duration::from_millis(TICK_INTERVAL_MS));
}
```

No new repaint request, no scheduler clock read (`now` is the one display read), no change to
the drain.

5. `on_exit` — clear FIRST, then the unchanged geometry write:

```rust
fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
    self.clear_checkpoint_on_exit();
    if let Some(geometry) = self.latest_geometry {
        if let Err(error) = self.app_state.save_window_geometry(geometry) {
            eprintln!("Failed to save window geometry: {error}");
        }
    }
}
```

6. Amend the module doc comment: the shell now also owns the one-shot crash-recovery dialog
   state and delegates checkpoint scheduling/clearing to the `recovery` child.

### 3.9 Gate + commit B

- Container gate must exit 0 (`ALL CHECKS PASSED`) BEFORE the commit.
- Commit B — stage the Step B files only:

```text
feat(crash-dialog): one-shot crash-recovery modal with Restore-keep and Pause-all fallback
```

---

## 4. Tests summary (exact placement)

| Test module file | Declared from | Tests |
|---|---|---|
| `src/app/checkpoint_store_tests.rs` (NEW) | `checkpoint_store.rs` `#[cfg(test)] #[path] mod tests;` | R18.1–9 (§2.2 names) |
| `src/app/crash_recovery_dialog_state_tests.rs` (NEW) | `crash_recovery_dialog_state.rs` `#[cfg(test)] #[path] mod tests;` | R19.1–5 (§3.5 names) |
| `src/app/debounce_crash_recovery_tests.rs` (NEW) | `debounce.rs` `#[cfg(test)] #[path] mod crash_recovery_tests;` | R19.6–8 (§3.2 names) |
| `src/persistence/tests/checkpoint_repository_tests.rs` | unchanged | R20 regression gate |
| `src/app/app_state_reopen_recompute_tests.rs` | unchanged (fixtures rebuilt transparently via `sources`) | R20 |
| `src/app/action_drain_pause_all_tests.rs` / `action_drain_repaint_tests.rs` | unchanged behavior; helper files gain the one DTO field | R20 |
| Renderer files | untested by design (conventions §8) | static/operator evidence |

Count expectation: 9 + 5 + 3 = 17 new tests on top of the current 262.

---

## 5. Docs step (Task 2's 4.4 documentation; owner: docs-specialist)

### 5.1 `.agent/project-info/architecture.md` — the TODO's required mechanism documentation

1. **Data Flow item 3** — REPLACE the placeholder paragraph
   (`3. Crash checkpoint: storage exists (CheckpointRepository). The 5-minute save schedule,
   the clean-exit removal and the startup restore prompt are planned (Wave 4).`) with:

```text
3. Crash checkpoint (Wave 4 Task 2 — final mechanism, decision D2): the egui-free
   `CheckpointStore` (owned privately by `AppState`, child `app_state/checkpointing.rs`)
   owns `CheckpointRepository` and performs the ONLY production checkpoint `load` at boot,
   before the window opens; it caches the startup decision — a row is stale iff
   `now - saved_at >= 300` seconds (equality is stale; a missing row or a negative diff is
   not) — and that cache is immutable for the process: it is the sole trigger for the
   one-shot crash-recovery modal. While RUNNING timers exist the shell calls one
   post-drain `save_checkpoint_if_due(display now)` per frame: the first RUNNING frame
   saves immediately (no five-minute blind spot) and later saves fire only when the
   in-memory baseline is at least 300 seconds old; a failed attempt is throttled by a
   separate retry baseline (at most one failed DB write per 300 seconds;
   `Failed to save checkpoint: {error}` on stderr). Every saved row is a timestamp-only
   marker (`active_timer_id = None`, `snapshot_state = Running`, `saved_at = now`) — the
   persisted timer timestamps remain the sole source of elapsed time and timer state; the
   id/state columns are schema placeholders. Scheduling is suspended while the crash
   prompt is open. Clean exit (`eframe::App::on_exit`) unconditionally clears the row
   first (`Failed to clear checkpoint: {error}` on failure), then writes the window
   geometry — the sole clear site; a crash leaves the row, so a later boot whose row diff
   is at least 300 seconds shows the real `egui::Modal` (`crash_recovery_restore`) once:
   `Restore` keeps the already-reloaded timers exactly as persisted (no mutation, no
   clear) or `Pause all` queues one existing `Apply(Pause)` per click-time RUNNING id;
   Escape/backdrop keep timers running. Task 3's exit-behavior options must preserve this
   same `on_exit` clear for every accepted clean close.
```

2. **Module Map, `app/` bullet** — append a sentence: Wave 4 Task 2 added `checkpoint_store.rs`
   (egui-free `CheckpointStore`, no clock call, 300 s interval constant), the private
   `app_state/checkpointing.rs` + `app_state/geometry.rs` children, the shell-owned one-shot
   `crash_recovery_dialog_state.rs` rendered by `crash_recovery_dialog.rs` (`egui::Modal`,
   two independent 300 ms crash gates in `debounce.rs`, style token
   `CRASH_RECOVERY_DIALOG_SPACING`) and the orchestration child
   `tempus_deck_app/recovery.rs` (post-drain scheduling skipped while the prompt is open;
   `on_exit` clears before the geometry save).
3. **Status header + `Planned: dialogs` line** — remove the crash restore prompt from the
   planned list (keep the exit-confirm dialog as Task 3); note Task 2 in the status sentence.
4. **Critical Paths** — "Crash/close recovery (checkpoint + recompute)" line: scheduling and
   the recovery modal are now implemented (Wave 4 Task 2); Task 3 close behavior remains
   planned.

### 5.2 `docs/egui-ui-conventions.md`

1. Add **§14 "Crash recovery (`egui::Modal`)"** (after §13) covering: the one-shot boot state
   (`CrashRecoveryDialogState::new(stale)`; no reopen API), the exact modal id
   `crash_recovery_restore` + exact two Body labels + `CRASH_RECOVERY_DIALOG_SPACING` +
   `Restore`→`Pause all` wrapping row, one-shot Pause-all focus via
   `take_pause_all_focus_request`, Restore-keep semantics (no action, no repaint
   classification), Pause-all = per-id `Apply(Pause)` through the existing drain, Escape/
   backdrop via `should_close()` → `dismiss`, the two independent 300 ms crash gates, the
   shell order (crash modal between the History modal and the drain; post-drain scheduling
   skipped while open; `on_exit` clear first), and test placements
   (`checkpoint_store_tests.rs`, `crash_recovery_dialog_state_tests.rs`,
   `debounce_crash_recovery_tests.rs`). Do NOT weaken §6 (the two repaint sites remain exactly
   two; the scheduler requests nothing).
2. Update the §2 contents list with the new section.
3. §5 — extend the gate list and the mandatory pattern line with
   `allow_crash_restore`/`allow_crash_pause_all` (independent global gates).
4. §7 — note the crash-modal queueing path (existing `TabAction::Apply`, no new variant).
5. §8 — add the three new `#[path]` test modules and add
   `crash_recovery_dialog.rs` to the untested-renderer list.

### 5.3 `.agent/project-structure.md`

List accurately: new files `app/checkpoint_store.rs`, `app/checkpoint_store_tests.rs`,
`app/app_state/checkpointing.rs`, `app/app_state/geometry.rs`,
`app/crash_recovery_dialog_state.rs`, `app/crash_recovery_dialog_state_tests.rs`,
`app/crash_recovery_dialog.rs`, `app/tempus_deck_app/recovery.rs`,
`app/debounce_crash_recovery_tests.rs`; amended responsibilities of `main.rs` (boot chain),
`app_state.rs`, `app_state_sources.rs`, `app_state_test_helpers.rs`, the two drain test-helper
files, `tempus_deck_app.rs`, `debounce.rs`, `style.rs`, `app/mod.rs` (`CheckpointStore`
re-export).

### 5.4 Commit C (docs)

After the docs edits, re-run the container gate (docs are not compiled, but the between-steps
rule keeps the tree green) — then:

```text
docs(checkpoint): document the crash-checkpoint mechanism and recovery modal conventions
```

Also append the Task 2 4.2–4.4 summary entry to `.agent/project-info/context.md`
(what landed, gate result, OP-T2-1..9 still PENDING for the Windows operator pass) per the
project-info closing rule.

---

## 6. Verification and gates

- Host Cargo is PROHIBITED. All cargo runs inside the container on the Alpine VM via the
  `alpine-vm` MCP:
  1. Call `alpine-vm_vm_status` FIRST (before every `vm_run_command`).
  2. Run exactly:
     `docker compose -f /multi-time-counter/docker-compose.yml run --rm rust sh scripts/dev-checks.sh`
  3. The exit code is authoritative (cargo stderr may be missing from MCP capture).
- **Single cargo fmt fallback rule:** if `dev-checks.sh` fails ONLY on fmt-check, run exactly
  ONE `docker compose -f /multi-time-counter/docker-compose.yml run --rm rust cargo fmt`,
  then re-run `dev-checks.sh` once. If it still fails, fix the code by hand — never loop.
- Gate runs: once after Step A (before commit A) and once after Step B (before commit B);
  once more after the docs step.
- Line-cap self-check before each gate (`ls`/read the files): every touched/new `src/` file
  ≤200 lines; every function/test body ≤50 lines; `app_state.rs` ≤200 after the extraction
  (~190); `tempus_deck_app.rs` ≤200 (~160); `debounce.rs` ~157; `debounce_tests.rs` UNCHANGED
  at 185; `style.rs` ~125; `main.rs` ~97.
- Windows GUI/process claims are NEVER inferred from container success — OP-T2-1..9 stay
  PENDING for the operator (spec §6; recorded by the later 4.5a report, not by this plan).

---

## 7. Git actions

- Branch: `feat/wave4-persistence-recovery` (created in workflow step 2 — prerequisite; if the
  branch does not exist, STOP and report; do NOT create it in 4.2).
- Version bump is step 3's work (0.2.0 → 0.3.0), NOT this task's — `Cargo.toml` stays
  untouched by Task 2 commits unless step 3 already bumped it.
- Before EVERY commit: read `.gitignore`, run `git status`, stage ONLY the intended files
  (never `logs/`, `dist/`, `target/`, or any gitignored path; never `git add -A`).
- Commit sequence (messages verbatim):
  - Commit A (§2.11): `feat(checkpoint): timestamp-only crash-checkpoint store with boot staleness and 300s cadence`
  - Commit B (§3.9): `feat(crash-dialog): one-shot crash-recovery modal with Restore-keep and Pause-all fallback`
  - Commit C (§5.4): `docs(checkpoint): document the crash-checkpoint mechanism and recovery modal conventions`
- No push (push happens only at workflow step 5, `origin` only).

---

## 8. Junior restrictions (50% — read before starting)

1. Implement ONLY Task 2. NO Task 1 (already done), Task 3 (`ExitBehavior`, close
   interception, exit-confirm dialog, close-time pause/stop policy) or Task 4 work.
2. NO changes under `src/persistence/` (production or tests), NO schema/`SCHEMA_VERSION`/SQL
   change, NO new dependency or `Cargo.toml` edit, NO settings key.
3. NO new `TabAction`/`DebounceAction` variant, NO sentinel timer id, NO new repaint call
   site, NO scheduler thread/timer/sleep, NO `SystemTime`/clock call outside `clock.rs` (the
   debounce injected `Instant` stays the only sanctioned exception).
4. NO checkpoint write/clear from any renderer, `AppState::new`, `reload_from_db`, Restore,
   Pause-all, Escape/backdrop, `Drop` — the write sites are exactly: boot load, due save
   (post-drain), clean-exit clear.
5. NO dialog text, id, threshold, token, or ownership deviation; no timestamps/timer lists in
   the modal; no extra modal width/height/title/close icon.
6. NO cap workaround: do not compress unrelated code, delete tests/comments wholesale, widen
   visibility, or invent another architecture. If a pinned boundary does not fit (file >200
   lines after following §2/§3 exactly, or the query-only fixture misbehaves), STOP and
   return the question to the planner.
7. NO commented-out code, no comments explaining the obvious (self-documenting code rule),
   no `TODO` markers, no new TODO file, no edit to `.agent/todos/…`.
8. Do not run the container gate more often than pinned in §6; do not run any host cargo
   command; do not push; do not merge.

---

## 9. Plan-vs-task verification checklist (this plan against TODO Task 2 + spec)

| Task 2 requirement | Where encoded |
|---|---|
| Periodic 5-min checkpoint while running | §2.1 (`save_if_due`, R4 cadence), §3.7 (post-drain call) |
| Removed on clean exit | §3.8 `on_exit` + §3.7 `clear_checkpoint_on_exit` (R7) |
| Startup pop-up when diff ≥ 5 min | §2.1 boot staleness cache (R3), §3.4 one-shot state, §3.6 modal (R9) |
| Restore running timers | D2/§0.6 + §3.6 Restore-keep (R10) |
| Mechanism documented in `architecture.md` | §5.1 (exact replacement text) |
| Persistence additions | §1: NONE — boot load only (R2) |
| Injected clock / no per-frame reads | §2.1 (caller-supplied `now`), §6 gate checks |
| Front-end spec R1–R22/V1–V27 | traceable via the R# citations in every section above |
| Junior restrictions + git + gate | §6, §7, §8 |

Plan saved at `C:\repo\multi-time-counter\.kilo\plans\20261215-wave4-task2-crash-checkpoint.md`.
