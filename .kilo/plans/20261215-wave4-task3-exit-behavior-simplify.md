# Simplification Plan — Wave 4 Task 3 Exit Behavior

- **Scope:** Task 3 files only (`feat/wave4-persistence-recovery`, commits `e605094`, `a3aa50a`, `80ae77c`).
- **Method reviewed:** duplication reusing existing helpers, redundant assertions, overly complex fixtures, dead code.
- **Restriction:** do NOT change any production behavior or spec-pinned contract, do NOT run the container gate, do NOT commit. Every step below is atomic and pre-specified for a junior implementer (50% restriction).
- **Contract safety (Task 2 lesson):** all steps S1–S6 are **test-only** dedup. No production field, state shape, gate, boot-chain connection or dialog structure is touched. The separate `exit_close_last_used`/`exit_cancel_last_used` gates (spec R9), the dual-baseline separate settings connection (spec §3.1) and the two-label/Close-first dialog (R6–R8) are pinned and untouched.

## Findings summary

| ID | Kind | File(s) | Severity |
|----|------|---------|----------|
| S1 | `AppStateSources` fixture wiring now exists in **5 copies** (Task 3's `exit_settings` line had to be added in 4 of them) | `src/app/app_state.rs`, `src/app/app_state_test_helpers.rs` | high |
| S2 | Canonicalize `action_drain_pause_all_test_helpers.rs` to delegate to the single `sources()` and absorb the duplicated `create_stopped`/`visible_stopped_ids`; add symmetric `stopped_event_count` | `src/app/action_drain_pause_all_test_helpers.rs` | high |
| S3 | Delete 5 private duplicate fixture helpers from history tests | `src/app/action_drain_history_tests.rs` | medium |
| S4 | Delete 12 duplicate fixture helpers from repaint helpers; keep only the repaint-specific `local_details_update` behind a re-export facade | `src/app/action_drain_repaint_test_helpers.rs` | medium |
| S5 | Inline `.filter(Stopped).count()` blocks repeated 3× in exit drain tests | `src/app/action_drain_exit_tests.rs` | low |
| S6 | Destructure → assert row → reconstruct → assert block repeated 4× in exit-behavior store tests | `src/app/exit_behavior_tests.rs` | low |

Deferred/rejected items (NOT implemented) are listed at the bottom with reasons.

---

## Step S1 — Make the canonical `AppStateSources` fixture reachable app-wide (test-only)

`app_state_test_helpers.rs::sources()` is the canonical wiring (Task 2 S2b.1 + Task 3 added `in_memory_exit_behavior_store()` there). The three `action_drain` fixture files duplicate the exact same body, which is why Task 3 had to add the same 2 lines to each. Verify equality before proceeding: `local_sources()` bodies in the three action_drain files are identical to `sources()` (same timezone `"Europe/Lisbon"`, same `database_path: "unused.sqlite3"`, same `CheckpointStore::in_memory(UnixSeconds::new(0))`).

**S1.1 — `src/app/app_state.rs`** (line 189): widen only the module path so sibling test subtrees can reach it:

```rust
#[cfg(test)]
#[path = "app_state_test_helpers.rs"]
pub(super) mod test_helpers;
```

Change ONLY the `mod test_helpers;` line (`mod` → `pub(super) mod`). Leave every other `#[path]` test module declaration unchanged.

**S1.2 — `src/app/app_state_test_helpers.rs`**: widen exactly two items to `pub(crate)` (keep all others `pub(super)`):

- `pub(super) fn in_memory_repository` → `pub(crate) fn in_memory_repository`
- `pub(super) fn sources` → `pub(crate) fn sources`

Update the module doc first line to: `//! Shared in-memory fixtures for every `AppState`-sources test module in the crate.`

**Verification after S1:** `cargo test` compiles and passes with no change to any test outcome (nothing consumes the new visibility yet).

---

## Step S2 — Canonical `action_drain` fixture helpers

File: `src/app/action_drain_pause_all_test_helpers.rs`. Delete `local_repository` and `local_sources` entirely (no test body calls them; only the old `local_state` bodies did — verified by grep: `local_repository()`/`local_sources(` appear only inside the three helper files themselves). Replace `local_state` with a delegation, and APPEND the three new helpers. After the edit the file's imports are:

```rust
use super::*;
use crate::app::app_state::test_helpers;
use crate::domain::{EventKind, UnixSeconds};
use crate::persistence::{StoredTimer, TimerTransition};
```

Removed imports: `std::path::PathBuf`, `rusqlite::Connection`, `crate::app::app_state_sources::AppStateSources`, `crate::app::window_geometry::WindowGeometryStore`, `crate::app::CheckpointStore`, `crate::app::ExitBehaviorStore`, `crate::persistence::{SettingsRepository, TimerRepository}` (and `TimerTransition` stays, `TimerDetailsUpdate` was never here). Update the module doc to end with the sentence: `Shared `AppStateSources` wiring lives in `app_state_test_helpers`; this module adds the action-drain-local helpers.`

**S2.1 — replace `local_repository`, `local_sources`, `local_state` (current lines 16–35) with:**

```rust
pub(super) fn local_state() -> AppState {
    AppState::new(test_helpers::sources(test_helpers::in_memory_repository())).unwrap()
}
```

**S2.2 — keep `create_running`, `pause_in_place`, `stop_in_place`, `running_ids`, `active_ids`, `event_kinds`, `paused_event_count` byte-identical** (current lines 37–95).

**S2.3 — append these three helpers at the end of the file** (`create_stopped` and `visible_stopped_ids` move in verbatim from the repaint helper — the composed body is semantically identical to the history-test private `create_stopped`: same `create_timer(at, zero segments)` then one `Stop` applied at the same `at`; `stopped_event_count` mirrors the existing `paused_event_count`):

```rust
pub(super) fn create_stopped(state: &mut AppState, at: UnixSeconds) -> i64 {
    let timer_id = create_running(state, at);
    stop_in_place(state, timer_id, at);
    timer_id
}

pub(super) fn visible_stopped_ids(state: &AppState) -> Vec<i64> {
    state.stopped_timers().iter().map(StoredTimer::id).collect()
}

pub(super) fn stopped_event_count(state: &AppState, timer_id: i64) -> usize {
    event_kinds(state, timer_id)
        .iter()
        .filter(|kind| **kind == EventKind::Stopped)
        .count()
}
```

**Verification after S2:** `cargo test pause_all` passes (pause-all drain tests exercise `local_state` through the delegation).

---

## Step S3 — History tests reuse the canonical helpers

File: `src/app/action_drain_history_tests.rs`.

**S3.1 — delete the private helpers** `local_repository`, `local_sources`, `local_state` (lines 16–35), `create_stopped` (lines 37–53) and `visible_stopped_ids` (lines 55–57).

**S3.2 — replace the whole import block (lines 4–14) with:**

```rust
use super::*;
use super::pause_all_test_helpers::{create_stopped, local_state, visible_stopped_ids};
use crate::domain::UnixSeconds;
```

**S3.3 — do NOT touch the four test bodies.** They reference only the imported names plus `super::*` items (`InitialTimeDraft`, `InfoWindows`, `HistoryRestoreDialogState`, `ActionDrain`, `TabAction`).

**Verification after S3:** `cargo test history` passes; `create_stopped` results and `visible_stopped_ids` order are unchanged (composed version produces the identical event history).

---

## Step S4 — Repaint helper becomes a thin facade

File: `src/app/action_drain_repaint_test_helpers.rs`. Delete every function that duplicates `pause_all_test_helpers` (verified byte-identical: `local_repository`, `local_sources`, `local_state`, `create_running`, `pause_in_place`, `stop_in_place`, `running_ids`, `active_ids`, `event_kinds`, `paused_event_count`, plus the now-relocated `create_stopped` and `visible_stopped_ids`). `action_drain_repaint_tests.rs` itself is NOT edited. After the edit the ENTIRE file is:

```rust
//! Local in-memory fixtures for the accepted-change repaint drain tests
//! (compiled via nested `#[path]` from `action_drain_repaint_tests.rs`).
//! All shared fixtures come from `pause_all_test_helpers`; only the
//! repaint-specific details-update fixture lives here.

use crate::persistence::TimerDetailsUpdate;

pub(super) use super::super::pause_all_test_helpers::{
    active_ids, create_running, create_stopped, event_kinds, local_state, pause_in_place,
    paused_event_count, running_ids, visible_stopped_ids,
};

pub(super) fn local_details_update(timer_id: i64, name: &str) -> TimerDetailsUpdate {
    TimerDetailsUpdate {
        timer_id,
        name: name.to_string(),
        comment: String::new(),
    }
}
```

The re-export list is exactly the set of names `action_drain_repaint_tests.rs` references (grep-verified); `stop_in_place` is NOT used there, so it must stay out of the list (an unused `pub(super) use` is an `unused_imports` warning).

**Verification after S4:** `cargo test repaint` passes with zero warnings (`cargo test 2>&1 | findstr unused` returns nothing for these files).

---

## Step S5 — Exit drain tests reuse `stopped_event_count`

File: `src/app/action_drain_exit_tests.rs`.

**S5.1 — replace the loop (lines 40–48):**

```rust
    for timer_id in formerly_running {
        assert_eq!(stopped_event_count(&state, timer_id), 1);
        assert_eq!(event_kinds(&state, timer_id).last(), Some(&EventKind::Stopped));
    }
```

**S5.2 — in `stale_stop_batch_rolls_back_and_continues`, replace lines 97–106 (the two `let ..._stops = ...filter...count();` blocks and their asserts) with:**

```rust
    assert_eq!(stopped_event_count(&state, first_id), 1);
    assert_eq!(stopped_event_count(&state, second_id), 1);
```

Keep the two `paused_event_count(..., 0)` asserts and everything else unchanged. `EventKind` stays imported (still used by the `kinds.last()` asserts).

**Verification after S5:** `cargo test exit_tests` / `cargo test stop_all_batch stale_stop_batch` pass.

---

## Step S6 — Exit-behavior store tests: one round-trip assertion helper

File: `src/app/exit_behavior_tests.rs`. The destructure → assert persisted row → reconstruct → assert cached-value block is written 4 times with the same shape.

**S6.1 — add, immediately after the `BEHAVIORS` const (line 19), with NO doc comment (self-evident):**

```rust
fn assert_row_and_reconstruction(store: ExitBehaviorStore, expected_text: &str, expected: ExitBehavior) {
    let ExitBehaviorStore { repository, .. } = store;
    assert_eq!(
        repository.get(EXIT_BEHAVIOR_KEY).unwrap(),
        Some(expected_text.to_string())
    );
    let reconstructed = ExitBehaviorStore::new(repository).unwrap();
    assert_eq!(reconstructed.behavior(), expected);
}
```

**S6.2 — replace the tails of the four tests (keep every earlier assertion of each test):**

- `missing_row_persists_notify_and_survives_reconstruction`: after `assert_eq!(store.behavior(), ExitBehavior::Notify);` → `assert_row_and_reconstruction(store, "notify", ExitBehavior::Notify);`
- `malformed_row_falls_back_and_rewrites_notify`: same replacement line as above.
- `every_option_save_reconstruct_round_trip`: after `store.save(behavior).unwrap();` → `assert_row_and_reconstruction(store, text, behavior);`
- `behavior_is_cached_after_boot_read`: after `assert_eq!(store.behavior(), ExitBehavior::Close);` and the direct `repository.set(..., "pause_all")`, replace the final 3 lines with `assert_row_and_reconstruction(store, "pause_all", ExitBehavior::PauseAll);` (this additionally asserts the row text, a strict superset of the previous tail).

**Verification after S6:** `cargo test exit_behavior` passes; all 7 test names still present.

---

## Post-implementation self-check (junior implementer)

1. `cargo test` full suite: identical pass list as before (no test deleted or renamed; only helper plumbing).
2. `cargo test` build emits zero `unused_imports`/`dead_code` warnings in the six touched files.
3. `rg "exit_settings|ExitBehaviorStore::new" src/app/action_drain_*.rs` matches nothing — the fixture wiring is single-sourced.
4. Every touched file still ≤ 200 lines total.
5. Production code is untouched except the single `#[cfg(test)]`-gated word in `app_state.rs` (`mod` → `pub(super) mod test_helpers;`).
6. Implement each step in order S1 → S2 → S3 → S4 → S5 → S6; run the step's verification command before the next step.

---

## Deferred / rejected observations (NOT implemented here)

- **R1 — `debounce_exit_tests.rs` duplicates `fake_clock`/`advance`/`assert_existing_gates_open`** from the frozen `debounce_crash_recovery_tests.rs` (~20 lines). The Task 3 spec deliberately compiled exit gates as a NEW third `#[path]` child "so the frozen existing debounce test files stay unchanged" (both file headers state the freeze). Dedup would edit Task-2-pinned tests and change their assertion scope. Respect the freeze.
- **D2 — 8 near-identical `Option<Instant>` allow/mark gate pairs in `debounce.rs`.** Already deferred in the Task 2 simplify plan (its D2) as a medium structural refactor; Task 3 added 2 pairs following the pinned pattern. Still deferred.
- **R3 — `queue_running_batch` (`tempus_deck_app/exit.rs`) collect-then-loop** could be one `actions.extend(...)`, and it mirrors `crash_recovery_dialog.rs::queue_pause_all` (already deferred cross-modal duplication, Task 2 plan D1). Kept as-is to preserve visual symmetry with the crash convention documented in `docs/egui-ui-conventions.md` (commit 80ae77c).
- **R4 — `main.rs` opens a second settings connection/repository pair for the exit store.** Spec §3.1 pins a dual-baseline contract: the exit store must NOT share the geometry store's `SettingsRepository`; a shared `open_settings_repository()` helper would obscure the pinned separation at the call sites. Rejected.
- **R5 — `close_directive_covers_running_and_no_running_matrix` re-encodes the production match table in the test.** Deliberate spec-matrix pinning (R4 of the Task 3 spec). Rejected.
- **R6 — `ExitConfirmDialogView::show` early-return + final `close_confirmed`** reads as a double check but encodes the pinned R8 dismissal precedence. Rejected (behavior-pinned, cosmetic-only change).

## Files edited by this plan (Task 3 scope only)

- `src/app/app_state.rs` (S1.1, cfg(test) mod visibility)
- `src/app/app_state_test_helpers.rs` (S1.2)
- `src/app/action_drain_pause_all_test_helpers.rs` (S2)
- `src/app/action_drain_history_tests.rs` (S3)
- `src/app/action_drain_repaint_test_helpers.rs` (S4)
- `src/app/action_drain_exit_tests.rs` (S5)
- `src/app/exit_behavior_tests.rs` (S6)

No production behavior change anywhere; no file outside the Task 3 touched list is edited; no new TODO file is created from here (deferred items live in this plan only).
