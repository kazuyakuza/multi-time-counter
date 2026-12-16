# [CRITICAL] Fix Plan — Wave 4 Task 2 Crash Checkpoint Code Review

- **Scope:** Task 2 only (`feat/wave4-persistence-recovery`, commits `1249e8c`, `ecb60ec`, `ee609d7`).
- **Decision:** Review found specification test-coverage/naming deviations. Production code behavior matches the plan and R1–R22; all required fixes below are test/doc-only.
- **Restriction:** Do NOT change production `src/` logic, do NOT touch `src/persistence/`, do NOT add dependencies, do NOT implement Task 3, do NOT commit.

## Required fixes

### F1 — R19.8 test omits the Running-tab Pause-all direction [CRITICAL]

- **File:** `src/app/debounce_crash_recovery_tests.rs`
- **Problem:** `crash_gates_are_independent_of_each_other_and_existing_gates` marker array has 7 entries and omits `mark_pause_all_used`. R19.8 requires independence from Running Pause-all in both directions; the existing `mark_pause_all_used → crash gates stay open` direction is untested.
- **Exact steps:**
  1. Change `let markers: [&dyn Fn(&mut DebounceClock); 7] = [` to `let markers: [&dyn Fn(&mut DebounceClock); 8] = [`.
  2. Add this entry to the array (e.g. after `mark_history_restore_used`):
     `&|clock| clock.mark_pause_all_used(),`
  3. Keep the existing `assert_existing_gates_open(...)` checks in both directions unchanged.
  4. Test file stays within the 200-line cap (currently 77 lines).

### F2 — R18.7 test does not prove the cleared store's cadence baselines reset [HIGH]

- **File:** `src/app/checkpoint_store_tests.rs`
- **Problem:** `clear_removes_checkpoint_and_restarts_schedule` destructures the store into a fresh store after `clear()`, so its later save succeeds because the fresh store has a `None` baseline; it never proves `clear()` reset `last_saved_at`/`last_save_attempt_at` on the same store (a clear without baseline reset would still pass).
- **Exact steps:** Update the test body to the following (keeps the existing fresh-store assertion, adds a same-store post-clear save at `1001`, only 1 second after the old `1000` baseline — impossible unless both baselines were reset):
  ```rust
  #[test]
  fn clear_removes_checkpoint_and_restarts_schedule() {
      let mut store = open_store(1000);
      store.save_if_due(true, UnixSeconds::new(1000)).unwrap();
      store.clear().unwrap();
      assert_eq!(store.startup_crash_checkpoint(), None);
      assert_eq!(saved_at_of(&store), None);
      assert!(store.save_if_due(true, UnixSeconds::new(1001)).unwrap());
      assert_eq!(saved_at_of(&store), Some(UnixSeconds::new(1001)));
      store.clear().unwrap();
      let repository = repository_of(store);
      assert_eq!(repository.load().unwrap(), None);
      let mut fresh = CheckpointStore::new(repository, UnixSeconds::new(5000)).unwrap();
      assert!(fresh.save_if_due(true, UnixSeconds::new(5000)).unwrap());
  }
  ```
  Keep every test/helper ≤50 lines and file ≤200 lines.

### F3 — R18.8 test name differs from the normative spec name [LOW]

- **File:** `src/app/checkpoint_store_tests.rs`
- **Problem:** Implementation test is `failed_save_is_throttled_300_seconds`; front-end spec R18.8 names it `failed_save_is_throttled_for_300_seconds`.
- **Exact steps:** Rename the test function to `failed_save_is_throttled_for_300_seconds`. No other references exist.

### F4 — Project-structure test-description wording after F1 [LOW]

- **File:** `.agent/project-structure.md` (line 54, `debounce_crash_recovery_tests.rs` bullet)
- **Problem:** After F1 the count changes; bullet currently says independence from "all seven pre-existing gates".
- **Exact steps:** Change "all seven pre-existing gates" to "all eight pre-existing gates" (or "every pre-existing gate"). No other doc change required.

## Validation after fixes (fix implementer, per workflow)

1. Self-check touched files: line counts ≤200, test bodies ≤50 lines, no commented code, private-by-default, single-section conditions, max-2 params.
2. Run the container gate once via `alpine-vm_vm_status` then:
   `docker compose -f /multi-time-counter/docker-compose.yml run --rm rust sh scripts/dev-checks.sh`
3. Required result: exit code 0 and `ALL CHECKS PASSED`; test count stays 285 (no new tests, only strengthened/renamed tests).
4. Do not run host cargo; do not commit (reviewer/caller handles next step).

## Non-blocking observations (no fix required for Task 2 review)

- `src/app/checkpoint_store_tests.rs` contains the `PRAGMA query_only = ON;` test fixture and calls `crate::persistence::apply_schema`; this is the exact fixture mandated by spec R18.8 and plan §2.2, not an implementer boundary violation. No production SQL exists outside `src/persistence/`.
- `src/app/debounce_crash_recovery_tests.rs` uses `Instant::now()` only as the local fake-clock seed, matching the established `debounce_tests.rs` pattern (spec R19).
- `.agent/project-info/architecture.md` Module Map opening paragraph (lines 18–20) still describes the boot chain without the new checkpoint connection/repository/store step; the Data Flow §3 mechanism and app module bullet are complete. Optional doc-consistency cleanup, not required by plan §5.1.
- `.agent/project-structure.md` line 132 lists Cargo.toml version 0.2.0 while Cargo.toml is 0.3.0; this is pre-existing from the step 3 version bump, not introduced by Task 2.
