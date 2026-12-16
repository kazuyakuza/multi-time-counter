# Simplification Plan — Wave 4 Task 2 Crash Checkpoint

- **Scope:** Task 2 files only (`feat/wave4-persistence-recovery`, commits `1249e8c`, `ecb60ec`, `ee609d7`).
- **Method reviewed:** duplication reusing existing helpers, redundant assertions, complex fixtures, dead code.
- **Restriction:** do NOT change behavior, do NOT run the container gate, do NOT commit, do NOT edit `src/persistence/*` or any file outside Task 2's touched list. Every step below is atomic and pre-specified for a junior implementer.
- **Coordination:** the sibling file `20261215-wave4-task2-crash-checkpoint-review-fix.md` (F1–F4) is expected to be applied BEFORE or AFTER this plan; none of S1–S3 collides with F1/F2/F3/F4. S1 removes `last_saved_at` which F2 never reads (F2 only exercises `last_save_attempt_at` semantics through `save_if_due`).

## Findings summary

| ID | Kind | File | Line(s) | Severity |
|----|------|------|---------|----------|
| S1 | Dead field (never read) | `src/app/checkpoint_store.rs` | 16, 27, 32–33, 67, 82 | high |
| S1b | Branch duplication revealed by S1 | `src/app/checkpoint_store.rs` | 78–91 | high |
| S2 | Test-only constructor missing → 4 sites inline the same 5-line SQLite/open/`CheckpointRepository::new` chain | `src/app/{checkpoint_store_tests,app_state_test_helpers,action_drain_history_tests,action_drain_pause_all_test_helpers,action_drain_repaint_test_helpers}.rs` | multiple | medium |
| S3 | Two helper functions in `checkpoint_store_tests.rs` still valid after S2 — no change; only `open_store` simplifies | `src/app/checkpoint_store_tests.rs` | 12–14 | low |
| D1 | Cross-file queue-loop duplication between `crash_recovery_dialog.rs::queue_pause_all` (Task 2) and `pause_all_button.rs::queue_pause_all` (pre-existing Task 5) | 2 files | — | deferred (touches Task-5 file) |
| D2 | Six near-identical `Option<Instant>` allow/mark pairs in `debounce.rs` (5 pre-existing, 2 added by Task 2) | `src/app/debounce.rs` | — | deferred (structural) |
| D3 | `confirm_restore` / `confirm_pause_all` are identical wrappers; the two mirror tests in `crash_recovery_dialog_state_tests.rs` mirror them | 2 files | — | kept (self-documenting names, spec R10/R11) |

Only S1, S1b, S2, S3 are to be implemented now. D1–D3 are recorded in this plan and belong in a future cleanup task; no new TODO file is created from here.

---

## Step S1 — Remove dead `last_saved_at` field on `CheckpointStore`

`self.last_saved_at` is written in three places but never read anywhere in the crate (verified by `git grep last_saved_at`). It is dead state.

File: `src/app/checkpoint_store.rs`

**S1.1 — struct definition.**
Delete line 16. After the edit:

```rust
pub struct CheckpointStore {
    repository: CheckpointRepository,
    last_save_attempt_at: Option<UnixSeconds>,
    startup_crash_checkpoint: Option<CheckpointSnapshot>,
}
```

**S1.2 — `new` body.**
Rename the local `last_saved_at` to `startup_attempt_baseline` (its only remaining purpose is to seed `last_save_attempt_at`). Delete the field-init line. Final body:

```rust
pub fn new(repository: CheckpointRepository, now: UnixSeconds) -> Result<Self, StorageError> {
    let loaded = repository.load()?;
    let startup_attempt_baseline = loaded.map(|snapshot| snapshot.saved_at);
    let startup_crash_checkpoint =
        loaded.filter(|snapshot| interval_reached(now, snapshot.saved_at));
    Ok(Self {
        repository,
        last_save_attempt_at: startup_attempt_baseline,
        startup_crash_checkpoint,
    })
}
```

Do not modify the doc-comment on `new` — it is still accurate ("Seeds both cadence baselines from the loaded `saved_at`") only if we count `startup_attempt_baseline` as one of them; rewrite the first line to reflect the single baseline:

Replace the sentence "Seeds both cadence baselines from the loaded `saved_at`" with "Seeds the attempt baseline from the loaded `saved_at`".

**S1.3 — `clear` body.**
Delete line 67 (`self.last_saved_at = None;`). Final body:

```rust
pub(crate) fn clear(&mut self) -> Result<(), StorageError> {
    self.repository.clear()?;
    self.last_save_attempt_at = None;
    self.startup_crash_checkpoint = None;
    Ok(())
}
```

Do not change the doc-comment.

**S1.4 — `attempt_save` body (S1b consolidation).**
Once `last_saved_at` is gone, both match arms write only `self.last_save_attempt_at = Some(now);` and differ only in the returned value. Hoist the shared write:

```rust
fn attempt_save(&mut self, now: UnixSeconds) -> Result<bool, StorageError> {
    let outcome = self.repository.save(timestamp_only_snapshot(now));
    self.last_save_attempt_at = Some(now);
    outcome.map(|()| true)
}
```

**S1.5 — do not change `save_if_due` semantics or the module-level docs beyond S1.2's sentence.**

**Verification after S1:** run `git grep "last_saved_at" -- src` and expect zero matches.

---

## Step S2 — Add `#[cfg(test)] pub(crate) fn CheckpointStore::in_memory(now)`

Four Task 2 test files build the same in-memory store from scratch. `rusqlite` is already a normal (not dev-only) dependency in `Cargo.toml`, so no new import path is required beyond `rusqlite::Connection` inside the `#[cfg(test)]` block.

File: `src/app/checkpoint_store.rs`

**S2.1 — add a new test-only impl block at the end of the file, immediately BEFORE the existing `#[cfg(test)] #[path = "checkpoint_store_tests.rs"] mod tests;` line.** Content:

```rust
#[cfg(test)]
impl CheckpointStore {
    /// Fresh empty in-memory store seeded with the given boot instant; used by
    /// every `AppStateSources` fixture (spec 3.1) so the SQLite/
    /// `CheckpointRepository` construction chain lives in exactly one place.
    pub(crate) fn in_memory(now: UnixSeconds) -> Result<Self, StorageError> {
        let connection = rusqlite::Connection::open_in_memory()
            .map_err(StorageError::from_rusqlite)?;
        let repository = CheckpointRepository::new(connection)?;
        Self::new(repository, now)
    }
}
```

Note: `CheckpointRepository::new` already applies the schema, so the `open_in_memory` + `new` chain is complete. Fully-qualified `rusqlite::Connection::open_in_memory()` keeps the non-test imports untouched.

## Step S2b — Use the new constructor in the 4 duplicated sites

**S2b.1 — `src/app/app_state_test_helpers.rs`**

Replace lines 30–33 (`in_memory_checkpoint_store`) with:

```rust
pub(super) fn in_memory_checkpoint_store() -> CheckpointStore {
    CheckpointStore::in_memory(UnixSeconds::new(0)).unwrap()
}
```

Remove `CheckpointRepository` from the top-of-file `use crate::persistence::{...}` list (line 7 becomes `use crate::persistence::SettingsRepository;`). Keep the `Connection` import (still used by `in_memory_repository` and `in_memory_geometry_store`).

**S2b.2 — `src/app/action_drain_history_tests.rs`**

Replace the 5-line `checkpoint_store:` value inside `local_sources` (lines 24–28) with:

```rust
checkpoint_store: CheckpointStore::in_memory(UnixSeconds::new(0)).unwrap(),
```

Update the `use crate::persistence::{CheckpointRepository, SettingsRepository, TimerRepository};` line (13) to `use crate::persistence::{SettingsRepository, TimerRepository};` — `CheckpointRepository` is no longer referenced. Keep `Connection` (still used in `local_repository` and `local_sources`' settings line).

**S2b.3 — `src/app/action_drain_pause_all_test_helpers.rs`**

Same edit as S2b.2:
- Replace the 5-line inline block inside `local_sources` (lines 26–30) with `checkpoint_store: CheckpointStore::in_memory(UnixSeconds::new(0)).unwrap(),`
- Change the `use crate::persistence::{CheckpointRepository, SettingsRepository, StoredTimer, TimerRepository, TimerTransition};` list to drop `CheckpointRepository` (line 13 becomes `use crate::persistence::{SettingsRepository, StoredTimer, TimerRepository, TimerTransition};`).
- Keep `Connection` import (used by `local_repository` and `local_sources`).

**S2b.4 — `src/app/action_drain_repaint_test_helpers.rs`**

Same pattern:
- Replace the 5-line inline block inside `local_sources` (lines 27–31) with `checkpoint_store: CheckpointStore::in_memory(UnixSeconds::new(0)).unwrap(),`
- Change `use crate::persistence::{CheckpointRepository, SettingsRepository, StoredTimer, TimerDetailsUpdate, TimerRepository, TimerTransition,};` to drop `CheckpointRepository` (line 13 becomes `use crate::persistence::{SettingsRepository, StoredTimer, TimerDetailsUpdate, TimerRepository, TimerTransition};`).
- Keep `Connection` import.

## Step S3 — Reuse the new constructor inside `checkpoint_store_tests.rs`

File: `src/app/checkpoint_store_tests.rs`

**S3.1 — replace `open_store` (lines 12–14) body to use `CheckpointStore::in_memory`:**

```rust
fn open_store(now: i64) -> CheckpointStore {
    CheckpointStore::in_memory(UnixSeconds::new(now)).unwrap()
}
```

**S3.2 — keep `in_memory_repository`, `seed_row`, `repository_of`, `saved_at_of` unchanged.** `seed_row` still needs a bare `CheckpointRepository` to pre-populate before handing it to `CheckpointStore::new`; `in_memory_repository` continues to serve that and the `failed_save_is_throttled_300_seconds` connection setup.

---

## Post-implementation self-check (junior implementer)

1. `git grep "last_saved_at" -- src` returns no hits.
2. `git grep "CheckpointRepository::new(Connection::open_in_memory" -- src/app` returns no hits outside `src/persistence/tests/` (this file's own `checkpoint_store_tests.rs::in_memory_repository` still uses it — that is intentional and out of S2's dedup target because it must feed `seed_row` a bare repository).
3. Touched files still ≤200 lines each; test bodies still ≤50 lines each.
4. No new public items are introduced: `CheckpointStore::in_memory` is `pub(crate)` and gated by `#[cfg(test)]`.
5. No imports removed that are still referenced elsewhere in the same file; the reviewer's grep for each removed name in the file must return zero hits.

---

## Deferred observations (NOT implemented here; candidate future cleanup)

- **D1 — `queue_pause_all` duplication.** `src/app/crash_recovery_dialog.rs::queue_pause_all` (added by Task 2) and `src/app/pause_all_button.rs::queue_pause_all` (Task 5, pre-existing) share an identical 5-line `running_ids → TabAction::Apply { Pause }` loop. Extracting a `pub(crate) fn queue_pause_all(running: &[StoredTimer], out: &mut Vec<TabAction>)` next to `TabAction` in `src/app/tabs.rs` would deduplicate both, but modifying `pause_all_button.rs` falls outside Task 2's touched-file list. Belongs to a future cross-modal cleanup task.
- **D2 — six near-identical global gates in `debounce.rs`.** Task 2 followed the existing `Option<Instant>` + `allow_X` + `mark_X_used` shape for `crash_restore` and `crash_pause_all`, matching the pre-existing pattern set by `creation`, `history_restore_prompt`, `history_restore`, `pause_all`. A shared `GlobalGate` struct (or a `HashMap<GlobalGateKey, Instant>`) would remove ~30 lines, but it must also rewrite 5 pre-existing gates, all of their callers, and both test files — a medium structural refactor outside Task 2. Belongs to a future debounce cleanup task.
- **D3 — `confirm_restore` / `confirm_pause_all` in `src/app/crash_recovery_dialog_state.rs` have identical bodies and mirror tests.** The two names exist to keep the `crash_recovery_dialog.rs` click handlers self-documenting (R10 vs R11). Collapsing to a single `acknowledge()` would drop the self-documenting call-site names and force one test file to lose an assertion; the current shape is acceptable. Not a simplification target.
- **D4 — `startup_staleness_has_exact_299_300_boundaries` repeats the same `CheckpointStore::new(seed_row(1000, TimerState::Running), UnixSeconds::new(X))` construction three times.** A `boot_stale(saved_at, now) -> Option<CheckpointSnapshot>` helper would tighten it. The test file is at 160 lines (under the 200 cap) and the pattern is readable; leave as-is.
- **D5 — `save_if_due` returns `Result<bool, StorageError>`; the bool is never read by production (`recovery.rs` only pattern-matches on `Err`).** Keeping the `bool` return preserves the R4 test surface (`assert!(...)` / `assert!(!...)` on `unwrap()`), so removing it would weaken the tests more than it simplifies the API. Leave as-is.

---

## Files edited by this plan (Task 2 scope only)

- `src/app/checkpoint_store.rs` (S1, S1b, S2.1)
- `src/app/checkpoint_store_tests.rs` (S3.1)
- `src/app/app_state_test_helpers.rs` (S2b.1)
- `src/app/action_drain_history_tests.rs` (S2b.2)
- `src/app/action_drain_pause_all_test_helpers.rs` (S2b.3)
- `src/app/action_drain_repaint_test_helpers.rs` (S2b.4)

No file outside the Task 2 touched list is edited.
