# Task 4 Plan — Tests & Docs (Wave 4, step 4.1b)

> **Source TODO:** `.agent/todos/20261209/20261209-todo-6-wave4-persistence-recovery.md` — Task 4.
> **Global plan:** `.kilo/plans/20261215-wave4-persistence-recovery.md` (decisions D1, D5; Task 4 = backend/test/doc only → 4.1b only, NO front-end spec).
> **Executed by:** a JUNIOR implementer under 50% restriction. Every choice below is already made; do not re-derive, do not expand scope.
> **Planning-only rule for this plan's author was honored:** no `src/` changes, no commits, no container runs were made while writing this plan.

---

## 0. Junior Restrictions (hard boundaries)

- Touch ONLY the files listed in this plan. No other file may be created, edited or deleted.
- No version bump (Cargo.toml is already `0.3.0`). No branch changes (stay on `feat/wave4-persistence-recovery`).
- No push, no merge, no TODO-file `[DONE]` marking (that is step 5 / step 4.6 of the Critical Workflow, not this task).
- No production (`#![cfg(test)]`-free) code changes of any kind. The only `src/` change allowed is the test module in Step 2.
- Do not "improve", reformat or refactor any existing test or doc content beyond the exact edits specified.
- If any step's precondition fails (a file does not look like described, the gate fails non-fmt), STOP and return the error output to the caller. Never improvise a fix.
- All cargo/docker commands run ONLY through the `alpine-vm` MCP (`vm_status` first). The host has no Rust/Cargo.
- Before every commit: read `.gitignore`, run `git status`, and stage only the files named by the step (gitignore-compliance rule).

---

## 1. Pre-execution state (already landed by Tasks 1–3; verified 2026-12-16)

Branch `feat/wave4-persistence-recovery`, working tree clean, HEAD `7e9798e` (Task 3 marked `[DONE]`).
`Cargo.toml` version = `0.3.0`. Tasks 1–3 are `[DONE]` in the TODO file.

Landed Wave 4 test artifacts (the audit evidence of Step 1):

| File | Tests | Line anchors |
|---|---|---|
| `src/app/app_state_reopen_recompute_tests.rs` (Task 1) | 6 | L19 `restarted_running_timer_keeps_state_and_advances_elapsed`, L43 `restarted_paused_timer_is_frozen_at_its_pause_timestamp`, L65 `restarted_running_timer_after_resume_excludes_the_paused_span`, L97 `restarted_stopped_timer_freezes_at_its_stop_timestamp`, L119 `restarted_timer_records_every_state_change_timestamp_exactly`, L157 `reboot_recomputes_every_non_stopped_timer_in_the_active_view` |
| `src/app/checkpoint_store_tests.rs` (Task 2) | 9 | L42 `first_running_checkpoint_saves_immediately`, L54 `checkpoint_cadence_has_exact_299_300_boundaries`, L68 `loaded_checkpoint_seeds_cadence_across_restart`, L79 `startup_staleness_has_exact_299_300_boundaries`, L101 `no_running_or_backward_clock_does_not_save`, L111 `legacy_snapshot_fields_do_not_drive_recovery`, L122 `clear_removes_checkpoint_and_restarts_schedule`, L138 `failed_save_is_throttled_for_300_seconds`, L156 `startup_decision_is_cached_from_single_boot_load` |
| `src/app/crash_recovery_dialog_state_tests.rs` (Task 2) | 5 | L6, L21, L30, L40, L50 |
| `src/app/debounce_crash_recovery_tests.rs` (Task 2) | 3 | two 299/300 ms gate boundaries + cross-independence |
| `src/app/exit_behavior_tests.rs` (Task 3) | 7 | L33, L42, L58, L75, L82, L91, L100 |
| `src/app/exit_confirm_dialog_state_tests.rs` (Task 3) | 5 | one-shot open/focus/confirm/dismiss/reopen |
| `src/app/debounce_exit_tests.rs` (Task 3) | 3 | L35, L45, L55 |
| `src/app/action_drain_exit_tests.rs` (Task 3) | 2 | L10 `stop_all_batch_stops_only_running_and_persists_each_stop`, L59 `stale_stop_batch_rolls_back_and_continues` |

Injected-time evidence: every checkpoint store test supplies `UnixSeconds` values (no clock call anywhere, `checkpoint_store_tests.rs` header L1–L2); the reopen tests use synthetic timestamps via the `at()` helper and the shared `restart` fixture (`app_state_test_helpers.rs` L54–L61, boots a fresh `AppState` over the same in-memory database exactly like the production boot chain); debounce tests use the injected `Instant` fake clock.

---

## 2. Step 1 — Read-only audit verification (no edits)

Confirm the landed state still matches §1 before touching anything:

1. Read the three files `src/app/app_state_reopen_recompute_tests.rs`, `src/app/checkpoint_store_tests.rs`, `src/app/exit_behavior_tests.rs` and confirm the test names/anchors of §1 are present.
2. Grep `stale_crash_checkpoint_exists` under `src/app/` and confirm exactly TWO hits: `src/app/app_state/checkpointing.rs:13` (definition) and `src/app/tempus_deck_app.rs:59` (production consumption). Zero test hits = the gap of Step 2 is real.
3. Confirm `src/main.rs` calls `CheckpointStore::new(repo, now_unix())` (the boot load the gap test exercises).

**Audit verdict (do not re-litigate):** TODO bullet "tests for recompute-after-restart" = SATISFIED by Task 1's 6 tests. TODO bullet "checkpoint lifecycle with clock/time abstractions injected" = SATISFIED at store level by Task 2's 9 tests. ONE genuine gap remains: the `AppState`-level crash-then-reboot boot decision — `AppState::stale_crash_checkpoint_exists()` (the sole trigger the shell uses to arm the one-shot crash modal) has NO test, and no test combines "crash leaves row → reboot over it" at the `AppState` integration seam. Fill exactly that gap (Step 2). Zero other new tests.

---

## 3. Step 2 — Gap-fill: the `AppState` boot-decision test module

### 3.1 Create `src/app/app_state_checkpoint_boot_tests.rs`

Content spec (write it with real newlines; this is the ONLY `src/` change of the task):

- Module doc comment (//!): "Wave 4 Task 4 boot-decision tests: a crash leaves the checkpoint row, and rebooting `AppState` over it flags the cached crash decision."
- Imports (exact):
  - `use rusqlite::Connection;`
  - `use super::super::test_helpers::{in_memory_repository, sources, zero_segments};`
  - `use super::super::AppState;`
  - `use crate::app::{CheckpointStore, AppStateSources};`
  - `use crate::domain::{TimerState, UnixSeconds};`
  - `use crate::persistence::{CheckpointRepository, CheckpointSnapshot};`
- Constants: `const SAVED_AT: i64 = 1_000;` and `const STALE_BOOT_NOW: i64 = SAVED_AT + 300;` (reuses the store's `>= 300 s` staleness rule; equality is stale).
- Helper `fn stale_row_repository() -> CheckpointRepository`: open `Connection::open_in_memory()`, build `CheckpointRepository::new(...)` (same pattern as `in_memory_repository()` in `checkpoint_store_tests.rs` L8–L10 — the repository constructor applies the schema), `save` one `CheckpointSnapshot { active_timer_id: None, snapshot_state: TimerState::Running, saved_at: UnixSeconds::new(SAVED_AT) }`, return the repository. All results `.unwrap()`.
- Helper `fn sources_with_stale_checkpoint_row(mut base: AppStateSources) -> AppStateSources` (1 param): `base.checkpoint_store = CheckpointStore::new(stale_row_repository(), UnixSeconds::new(STALE_BOOT_NOW)).unwrap();` then return `base`. (The `AppStateSources` fields are public — precedent: `app_state_tests.rs` L90–91 mutates `source_values.machine_timezone`.)
- Test 1 `#[test] fn reboot_over_a_stale_checkpoint_row_flags_the_crash_decision()`:
  1. `let mut crashed_session = AppState::new(sources(in_memory_repository())).unwrap();`
  2. `crashed_session.create_timer(UnixSeconds::new(SAVED_AT), zero_segments()).unwrap();`
  3. Simulate the crash + reboot: destructure the timer connection out of the state — `let AppState { repository, .. } = crashed_session;` (exact precedent: the `restart` fixture, `app_state_test_helpers.rs` L58–L61) — and build `let rebooted = AppState::new(sources_with_stale_checkpoint_row(sources(repository))).unwrap();`
  4. Assert `rebooted.stale_crash_checkpoint_exists()` is `true` (the boot decision, `pub(crate)`, `checkpointing.rs` L13–L15).
  5. Assert `rebooted.running_timers().len()` is `1` (the reloaded running timer is intact — ties the checkpoint trigger to the recompute guarantee).
- Test 2 `#[test] fn clean_boot_and_cleared_checkpoint_keep_no_stale_decision()`:
  1. `let clean = AppState::new(sources(in_memory_repository())).unwrap();` → assert `clean.stale_crash_checkpoint_exists()` is `false` (empty checkpoint row at boot).
  2. `let mut crashed = AppState::new(sources_with_stale_checkpoint_row(sources(in_memory_repository()))).unwrap();` → assert `crashed.stale_crash_checkpoint_exists()` is `true`.
  3. `crashed.clear_checkpoint().unwrap();` (the sole clean-exit clear delegate, `checkpointing.rs` L28–L30) → assert `crashed.stale_crash_checkpoint_exists()` is `false` again.
- No other helpers, no clock call, no egui import. Expected file size ≈ 60 lines (well under the 200-line cap).

These two tests do NOT duplicate the store-level tests: the store tests assert `CheckpointStore::startup_crash_checkpoint()` directly; these assert the `AppState` boot chain (`AppState::new` → owned store boot load → delegate accessor → clean-exit clear delegate), which currently has zero coverage.

### 3.2 Declare the module from `src/app/app_state_tests.rs`

`app_state_tests.rs` is currently 189 lines. Insert immediately AFTER the existing nested declaration block (L12–L14, `mod reopen_recompute_tests;`) and before `fn start_request()`:

```rust
#[cfg(test)]
#[path = "app_state_checkpoint_boot_tests.rs"]
mod checkpoint_boot_tests;
```

Exactly 4 lines (3 + one blank separator line). Final file ≈ 193 lines — under the cap. Do NOT touch anything else in the file.

---

## 4. Step 3 — Container gate (MANDATORY: a `src/` file changed)

1. Call `alpine-vm_vm_status` FIRST. If the VM is not running/SSH-reachable, STOP and report to the caller.
2. Run (allowlisted `docker` prefix; single command, no chaining):
   `docker compose -f /multi-time-counter/docker-compose.yml run --rm rust sh scripts/dev-checks.sh`
   with `timeoutMs` = `1200000`.
3. The command **exit code is authoritative** (cargo stderr may be missing from the MCP capture). `ALL CHECKS PASSED` + exit 0 = green. Record the observed test count from the `test result:` lines — Step 5 needs it.
4. **Single fmt fallback rule:** if (and only if) the ONLY failure is the fmt-check, run once: `docker compose -f /multi-time-counter/docker-compose.yml run --rm rust cargo fmt`, then re-run the full gate of 4.2 exactly once. Any other failure (check/test/clippy), or a second fmt failure: STOP, return the combined output to the caller.
5. Expect the test count to be the pre-Task-4 count + 2 (the two new tests). Do not assume the exact number; use the observed value.

---

## 5. Step 4 — Test commit (exists only because the Step 2 gap-fill was needed)

1. Read `.gitignore` and run `git status`. Ensure `logs/checks/`, `dist/`, `target/` and any gitignored path are NOT staged; stage ONLY:
   - `src/app/app_state_checkpoint_boot_tests.rs` (new)
   - `src/app/app_state_tests.rs` (declaration)
2. Commit with message: `test(app): cover the AppState crash-then-reboot boot decision`
3. Do NOT push. Do NOT stage the plan file or the TODO file (they commit at step 4.6).

---

## 6. Step 5 — Documentation pass (three files, exact edits)

### 6.1 `.agent/project-info/architecture.md`

- **Edit A — status blockquote (L3–4).** Replace the opening of the blockquote:
  - OLD: `> **Status (Wave 3 complete; Wave 4 Tasks 2–3 crash checkpoint and exit-behavior close\n> flow implemented):** the timer`
  - NEW: `> **Status (Wave 4 complete: reopen recompute, crash checkpoint and the exit-behavior\n> close flow implemented and tested):** the timer`
  Keep the rest of the blockquote sentence unchanged.
- **Edit B — new Data Flow item 8 (consolidated recovery flow).** Insert AFTER item 7 (which ends at L308 with "…so a restart re-shows every persisted stopped row.") and BEFORE the `## Boundary Rules` heading (L310). New numbered item — cross-references only, no duplication of items 2–4:

```markdown
8. Recovery data flow end to end (Wave 4 Tasks 1–4). The three mechanisms above
   compose into one recovery timeline; the persisted timer timestamps are always
   the sole source of elapsed time and timer state (items 2–4 carry the details):
   - **Boot (clean or after a crash):** `main.rs::boot_app_state` loads every
     timer from SQLite, so every non-stopped timer recomputes its elapsed from
     the persisted timestamps before the window opens (item 2 — close/reopen
     loses nothing); the same boot chain performs the single checkpoint load
     (stale iff `now - saved_at >= 300` — item 3) and the single `exit.behavior`
     read/default write (item 4).
   - **Previous session crashed:** the stale row arms the one-shot crash modal
     before the window opens — Restore keeps the reloaded timers exactly as
     persisted or Pause all queues the existing per-id `Apply(Pause)` (item 3);
     the elapsed readouts are already correct from timestamps with no restore
     action needed.
   - **Clean close:** a close request evaluates the exit matrix (item 4);
     `pause_all`/`stop_all` reuse the per-id `Apply` drain path (item 1); the
     deferred `ViewportCommand::Close` is sent after the drain, and every
     accepted clean close reaches `on_exit`, which clears the checkpoint BEFORE
     the geometry write (item 3) — no stale row survives a clean exit.
   - **Kill/crash mid-session:** `on_exit` never runs, the last checkpoint row
     stays, and the next boot re-enters this flow at the stale-row modal above.
```

- **Edit C — Critical Paths (L325–329).** Append one sentence to the existing "Crash/close recovery (checkpoint + recompute)" bullet: `Wave 4 Task 4 locked the flow with reopen-recompute, injected-time checkpoint-lifecycle and AppState boot-decision tests.`
- **Verify-only (no edit unless genuinely stale):** Module Map Wave 4 Task 2/3 paragraphs (L204–226), Working Notes exit-behavior rule (L359–363). Do not rewrite them.

### 6.2 `.agent/project-structure.md`

- **Edit A — stale version line (L139).** `- Cargo.toml - Rust package \`tempusdeck\` 0.2.0 (edition 2021; …)` → change `0.2.0` to `0.3.0`. Nothing else on the line.
- **Edit B — list the new test module.** Insert immediately AFTER the `app_state_reopen_recompute_tests.rs` entry (L30):
  `    - app_state_checkpoint_boot_tests.rs - Wave 4 Task 4 boot-decision tests via a nested #[path] child of the tests module (declared from app_state_tests.rs, beside the reopen-recompute child): rebooting over a stale checkpoint row flags the cached crash decision with the reloaded running timer intact, and a clean boot plus a post-clear state keep no stale decision (fixtures via test_helpers; injected boot times, no clock call)`
- **Edit C — mechanical stale-claim sweep after the simplify/fix cycles (verify, fix only if a check fails).** Spot-check each expected fact; if one mismatches, correct the doc line to match the code (minimal wording change); if all pass, no further edit:
  1. `src/app/checkpoint_store.rs` contains `CHECKPOINT_INTERVAL_SECONDS = 300`, the dual baselines `last_saved_at`/`last_save_attempt_at`, `startup_crash_checkpoint()`, `save_if_due(…)`, `clear()` — matching the L33 entry.
  2. `src/app/tempus_deck_app/` contains `recovery.rs` and `exit.rs` (L11–L13 entries) — confirm with a directory listing on the VM or the file tool.
  3. `src/app/mod.rs` re-exports `CheckpointStore` and `ExitBehaviorStore` and does NOT re-export `ExitBehavior`/`ExitDirective`/`CrashRecoveryDialogState` (L9 entry).
  4. The L30/L34/L47–L52/L61–L65 test-file entries name files that exist on disk.
  5. `Cargo.toml` version is `0.3.0` (matches Edit A).

### 6.3 `.agent/project-info/context.md` (per project-info instructions)

Replace `<TEST_COUNT>` below with the count observed in Step 3.

- **Edit A — "Current Work Focus" section (L3–21):** replace the WHOLE paragraph under the heading with:

```markdown
Wave 4 (persistence integration, close & crash recovery) is IMPLEMENTATION-COMPLETE
on `feat/wave4-persistence-recovery` (all 4 tasks `[DONE]` in
`20261209-todo-6-wave4-persistence-recovery.md`; version 0.3.0; container gate
green — `ALL CHECKS PASSED`, exit 0, <TEST_COUNT> tests). Task 1 locked the
reopen-recompute behavior with 6 restart/recompute integration tests; Task 2
added the crash checkpoint (immediate-first 5-minute cadence, clean-exit clear,
one-shot recovery modal); Task 3 added the exit-behavior setting and the
native-close flow; Task 4 audited the test coverage, filled the single
boot-decision gap (2 tests in `app_state_checkpoint_boot_tests.rs`), consolidated
the end-to-end recovery data flow in `architecture.md` and refreshed
`project-structure.md`/this file. Remaining: operator Windows GUI validation
(all OP checklists PENDING — container success is never GUI evidence) and the
Wave 4 step-5 closeout (TODO rename, merge to `main`, push `origin` ONLY).
```

- **Edit B — "Recent Changes":** prepend ONE new bullet at the very top of the list (above the existing "Wave 4 Task 2 4.2–4.4 (2026-12-16)" bullet):

```markdown
- Wave 4 Task 4 4.2–4.6 (2026-12-16): tests & docs closeout. The audit confirmed
  the TODO's test bullets were already satisfied by Task 1 (6 reopen-recompute
  tests, `app_state_reopen_recompute_tests.rs`) and Task 2 (9 injected-time
  checkpoint-store tests, `checkpoint_store_tests.rs`, plus dialog/gate tests);
  the one gap — no `AppState`-level crash-then-reboot boot-decision test
  (`stale_crash_checkpoint_exists()`, the shell's modal trigger, was untested) —
  was filled with 2 tests in `app_state_checkpoint_boot_tests.rs`.
  `architecture.md` gained the consolidated end-to-end recovery data-flow item
  (Data Flow #8) tying recompute + checkpoint + exit close into one timeline;
  `project-structure.md` fixed the stale `0.2.0` Cargo.toml line to `0.3.0` and
  listed the new test module; focus/next-steps refreshed below. Container gate
  green (`ALL CHECKS PASSED`, exit 0, <TEST_COUNT> tests). No push (step 5
  pending).
```

- **Edit C — "Immediate Next Steps":** insert as the NEW item 1 (renumber nothing else; keep every existing item):
  `1. Close out Wave 4 (step 5 of the Critical Workflow): mark the TODO file DONE (`20261209-todo-6-wave4-persistence-recovery-DONE.md`), commit the wave's plan/artifacts, merge `feat/wave4-persistence-recovery` to `main` and push to `origin` ONLY.`
- Do NOT delete or reorder any other content in the file (overwrite-prevention rule).

---

## 7. Step 6 — Docs commit

1. Read `.gitignore`; run `git status`; stage ONLY:
   - `.agent/project-info/architecture.md`
   - `.agent/project-structure.md`
   - `.agent/project-info/context.md`
2. Commit with message: `docs(recovery): document the wave 4 recovery data flow and refresh structure`
3. Do NOT push. The plan file and the `[DONE]` TODO edit are committed at step 4.6, not here.

---

## 8. Step 7 — Final verification checklist (map back to the TODO)

Before signaling completion, confirm every item:

- [ ] TODO bullet "Unit/integration tests for recompute-after-restart …" → satisfied by `app_state_reopen_recompute_tests.rs` (Task 1, 6 tests) — audit recorded in §2, no duplication.
- [ ] TODO bullet "…checkpoint lifecycle (clock/time abstractions injected for testability)" → satisfied by `checkpoint_store_tests.rs` (9 injected-`UnixSeconds` scenarios) + the new `AppState` boot-decision tests (Step 2).
- [ ] New test module declared via `#[path]` from `app_state_tests.rs`; both files still under 200 lines.
- [ ] Container gate green (`ALL CHECKS PASSED`, exit 0) with the final `src/` state; test count recorded.
- [ ] `architecture.md` carries the consolidated recovery data-flow item + status + Critical Paths sentence.
- [ ] `project-structure.md` lists the new test module and reads `0.3.0` on the Cargo.toml line.
- [ ] `context.md` focus/recent-changes/next-steps updated with the observed gate numbers.
- [ ] Exactly 2 commits exist on top of `7e9798e` (test commit + docs commit), no push, working tree clean afterwards.

---

## 9. Explicitly OUT of scope

- `docs/egui-ui-conventions.md`: NO edits (Task 4 adds no UI; §14/§15 already landed in Tasks 2–3 — verify-only if curious, change nothing).
- No production code, no settings UI (Wave 5), no TODO-file edits, no merge/push (step 5), no new plan/spec files, no clippy `--all-targets` fix (recorded known gap, conventions §9).
