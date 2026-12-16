# Wave 4 Task 2 — Front-end Implementation Verification

- **Workflow step:** 4.5a only — verification/report; no implementation or task completion
- **Date:** 2026-12-16
- **Branch / audited HEAD:** `feat/wave4-persistence-recovery` / `8ec06ae`
- **Audited implementation commits:** `1249e8c`, `ecb60ec`, `ee609d7`, `882acaa`, `8ec06ae`
- **Normative spec:** `.kilo/plans/20261215-wave4-task2-crash-checkpoint-frontend-spec.md` (R1–R22, V1–V27, OP-T2-1..9)
- **Comparison base:** `9651156` (Task 1 completion, immediately before Task 2 implementation)

## 1. Overall verdict

**CHANGES REQUIRED — the implementation is not specification-complete.**

| Area | Result |
|---|---|
| R1–R22 | **20 SATISFIED, 2 DEVIATED, 0 NOT IMPLEMENTED** — R4 and R22 are deviated |
| V1–V27 | **25 PASS, 2 FAIL** — V7 and V26 fail; V27 passes as a reporting requirement only |
| Container gate | **PASS** — exit 0, `ALL CHECKS PASSED`, 285 tests |
| Windows GUI/process validation | **NOT PERFORMED** — OP-T2-1..9 all remain **PENDING** |
| Junior 50% structural restriction | **One violation found** — simplification S1 removed the spec-mandated `last_saved_at` state without a spec amendment |

The only production contract deviation is the removal of the independent last-success checkpoint baseline. The currently exposed cadence, stale-boundary, no-running, backward-clock, and failure-throttling behavior is implemented and tested, but that does not satisfy the explicit dual-baseline contract. Documentation then recorded the simplified mechanism and contains two additional consistency/whitespace issues.

No additional static defects were found in modal composition, Restore/Pause-all behavior, dismissal precedence, one-shot focus, debounce independence, style-token usage, accessible button naming, repaint/clock discipline, or egui-free ownership boundaries. Actual GUI delivery, focus, keyboard activation, backdrop blocking, constrained layout, crash survival, and clean-exit behavior remain operator evidence only.

## 2. Verification evidence and limits

### 2.1 Static and commit evidence

- Read every new/changed Task 2 production and test module, the three required documentation files, the implementation plan, the review-fix plan, and the simplification plan.
- `git diff --name-status 9651156..HEAD` contains only the Task 2 app/boot modules, their fixture updates, and the required documentation. It contains no `src/persistence/*`, `Cargo.toml`, `Cargo.lock`, Task 3, Settings, or TODO change.
- `git diff --exit-code 9651156..HEAD -- src/persistence src/app/tabs.rs src/app/action_drain.rs src/app/debounce_tests.rs src/app/app_state_reopen_recompute_tests.rs` produced no output: those frozen production/test files are unchanged.
- `git diff 9651156..HEAD -- src/app/style.rs` shows only the crash-token documentation and `CRASH_RECOVERY_DIALOG_SPACING: f32 = 8.0`; existing visual values are unchanged.
- `git diff --check 9651156..HEAD` reports `docs/egui-ui-conventions.md:698: new blank line at EOF` (FE-03).

### 2.2 Container gate evidence

Called `alpine-vm_vm_status`, then ran exactly:

```text
docker compose -f /multi-time-counter/docker-compose.yml run --rm rust sh scripts/dev-checks.sh
```

Result on 2026-12-16:

```text
PASS fmt-check exit=0
PASS check exit=0
PASS test exit=0
PASS clippy exit=0
ALL CHECKS PASSED
```

Evidence: `logs/checks/dev-checks-20261216T142803Z.log:2,286,320,607,621-625`. The test log records **285 passed; 0 failed**. No host Cargo command was run. This gate is compiler/test/lint evidence only; it is not Windows GUI, forced-process-termination, or clean-close evidence.

## 3. Deviation and front-end quality register

### FE-01 — DEVIATION: the mandatory independent last-success baseline was removed

- **Severity:** specification-blocking; currently behavior-equivalent for the exposed scheduling API, but an unauthorized structural change.
- **Spec:** §3.2 requires private `last_saved_at` and `last_save_attempt_at`; R4 requires both to be seeded, both to advance on success, and only the attempt baseline to advance on failure. Spec §7 explicitly makes cadence/ownership changes specification deviations, not junior-local details.
- **Implementation:** `src/app/checkpoint_store.rs:14-18` has only `repository`, `last_save_attempt_at`, and `startup_crash_checkpoint`. `new` seeds only the attempt baseline at `:24-33`; `clear` resets only that baseline at `:63-67`; `attempt_save` advances only that baseline for both outcomes at `:75-79`. A source search finds no `last_saved_at` in `src/`.
- **Origin:** simplification plan S1 (`.kilo/plans/20261215-wave4-task2-crash-checkpoint-simplify.md:24-89`) explicitly removed the field; commit `882acaa` applied it. This was not a minor helper/name decision and required planner/spec amendment rather than unilateral simplification.
- **Documentation impact:** `.agent/project-info/architecture.md:231-235`, `.agent/project-info/context.md:29-33`, and `.agent/project-structure.md:29` now describe a single attempt baseline, contrary to the normative separate retry baseline in the spec and implementation plan (`20261215-wave4-task2-crash-checkpoint.md:31-33,97-102,134-138,168-180,208-209`).
- **Required fix:** FIX-01 below. Do not “fix” this by amending the spec to match the simplification unless the caller explicitly chooses a new planning amendment.

### FE-02 — Documentation quality: crash conventions contain inaccurate/incomplete sequencing

- **Severity:** low, documentation-only; production wiring is correct.
- **Spec:** R22/V26 requires exact final conventions.
- **Issue A:** `docs/egui-ui-conventions.md:663-670` presents Restore and Pause-all as `mark … → add_enabled → confirm …`. The mandated and implemented order is **allow → add_enabled → on accepted click mark → confirm/queue** (`src/app/crash_recovery_dialog.rs:47-69`). Section 5 has the correct generic sequence, so §14 is internally inconsistent as well as inaccurate.
- **Issue B:** `docs/egui-ui-conventions.md:237-242` still calls the old order “fixed” and omits both the crash modal and post-drain checkpoint scheduler. Section 14 `:684-691` has the correct new order, leaving two conflicting descriptions.
- **Required fix:** FIX-02 below; no renderer behavior change is needed.

### FE-03 — Documentation whitespace quality gate is not clean

- **Severity:** trivial, documentation-only.
- **Evidence:** `git diff --check 9651156..HEAD` reports `docs/egui-ui-conventions.md:698: new blank line at EOF`.
- **Required fix:** FIX-03 below.

### Other front-end quality checks

| Concern | Static verdict | Evidence / remaining evidence boundary |
|---|---|---|
| Dialog rendering | PASS statically | Real `egui::Modal`, stable id, exact labels/order/token/wrapping row at `crash_recovery_dialog.rs:26-44`; no forbidden extra content. Real centering/backdrop/layout remains OP-T2-4/8 PENDING. |
| Focus | PASS statically | One-shot state arm/take at `crash_recovery_dialog_state.rs:15-34`; single Pause-all `request_focus` at `crash_recovery_dialog.rs:58-63`. Actual delivery/Tab/Enter/Space remains OP-T2-7 PENDING. |
| Debounce | PASS | Independent fields/methods and `None` initialization at `debounce.rs:31-39,49-73,127-147`; 299/300 and full cross-independence tests pass. |
| Style tokens/theme | PASS | Exactly one new visual token, `8.0`, at `style.rs:56-58`; no other style value changed in the Task 2 diff. |
| Accessible names | PASS statically | Standard full-word `Restore` and `Pause all` buttons at `crash_recovery_dialog.rs:47-60`; no tooltip-only name or icon-only control. Real assistive/keyboard behavior remains OP-T2-7 PENDING. |
| Egui-free separation | PASS | `AppState` privately owns the store (`app_state.rs:32-43`); shell owns dialog state (`tempus_deck_app.rs:35-46`); store and dialog state contain no egui/clock/repository UI access beyond the store’s owned persistence adapter. Renderer receives only the specified four references (`crash_recovery_dialog.rs:18-23`). |
| Restore/Pause-all behavior | PASS statically | Restore queues nothing (`crash_recovery_dialog.rs:46-54`); Pause-all captures ids only after accepted confirmation and queues existing `Apply(Pause)` in slice order (`:64-83`). Runtime event/order verification remains OP-T2-5/6 PENDING. |
| Repaint/clock/performance | PASS statically | Only two repaint calls exist (`tempus_deck_app.rs:136-146`); scheduler uses frame `now` after drain (`:110,129-145`); id allocation is click-only (`crash_recovery_dialog.rs:64-83`). No scheduler clock/thread/timer was added. |

## 4. R1–R22 requirement verdicts

| ID | Verdict | Evidence and diff against spec |
|---|---|---|
| **R1** | **SATISFIED** | Every due save calls repository `save` once with `None`/`Running`/supplied `now` (`checkpoint_store.rs:75-89`). Startup compares only `saved_at` (`:24-33,94-96`); legacy Paused data is covered by `checkpoint_store_tests.rs:108-117`. Persistence/schema/SQL/DTO are unchanged by the Task 2 diff; `SCHEMA_VERSION = 1` remains at `persistence/schema.rs:7`. |
| **R2** | **SATISFIED** | Boot order is timer → settings/geometry → checkpoint repository/store with `now_unix()` → timezone → `AppStateSources` (`main.rs:57-78`), before viewport/`run_native` (`:24-49`). Store construction performs the only production checkpoint `load` (`checkpoint_store.rs:24-25`). Errors propagate with `?` through `BootError::Storage` (`boot_error.rs:9-13,36-40`). `with_state` retains two arguments (`tempus_deck_app.rs:49`). |
| **R3** | **SATISFIED** | Construction caches only stale snapshots and seeds cadence from the boot row (`checkpoint_store.rs:24-33`); predicate is `seconds_since >= 300` (`:92-96`). No timer/state/existence guard exists. Missing/299/future/300 cases pass in `checkpoint_store_tests.rs:76-96`; cache isolation is tested at `:148-164`. Later saves do not mutate the startup cache. |
| **R4** | **DEVIATED** | Immediate save, exact 299/300 cadence, restart continuity, and 300-second failure throttling are implemented (`checkpoint_store.rs:47-79`) and tested. **However, the required `last_saved_at` field is absent, so success cannot update both baselines and failure cannot preserve a distinct last-success value** (`:14-18,24-33,63-79`). See FE-01. |
| **R5** | **SATISFIED** | Update renders History then crash modal, drains once, then calls the scheduler with the same frame `now` (`tempus_deck_app.rs:110,129-145`). Scheduler returns before any store call while open and logs only actual due-save errors (`tempus_deck_app/recovery.rs:35-41`). Because dismissal occurs before the drain, Restore/Escape/backdrop resume scheduling in that frame; Pause-all drains first, leaving no RUNNING timers. No extra clock/repaint/thread/timer exists. |
| **R6** | **SATISFIED** | No-RUNNING returns without write/baseline mutation (`checkpoint_store.rs:47-59`); backward diffs fail the shared `>=300` predicate (`:70-72,92-96`); failed attempts advance the retry baseline and surface `Err` (`:75-79`). Exact stderr is at `tempus_deck_app/recovery.rs:39-40`. Boundary/failure tests are at `checkpoint_store_tests.rs:98-106,135-146`. Dual-baseline structural noncompliance is recorded only under R4/FE-01. |
| **R7** | **SATISFIED** | `on_exit` invokes the clear helper before the geometry block (`tempus_deck_app.rs:149-158`). Clear is unconditional, has no pre-read/predicate, logs the exact error and returns so geometry can proceed (`tempus_deck_app/recovery.rs:44-50`). Store clear performs one repository clear and resets state only after success (`checkpoint_store.rs:61-68`). Production search finds no other checkpoint clear path and no `Drop` implementation. |
| **R8** | **SATISFIED** | `with_state` reads cached staleness once before moving state and constructs the dialog (`tempus_deck_app.rs:49-63`). Dialog state has no open/reopen/evaluate method and consumes focus/confirmation permanently (`crash_recovery_dialog_state.rs:12-59`). Shell renders it only while that boot-created state is open (`tempus_deck_app/recovery.rs:14-30`). |
| **R9** | **SATISFIED** | Exact `egui::Modal::new(egui::Id::new("crash_recovery_restore"))`, two labels, spacing token, then Restore → Pause-all `horizontal_wrapped` (`crash_recovery_dialog.rs:26-44`). `CRASH_RECOVERY_DIALOG_SPACING: f32 = 8.0` is the only added visual constant (`style.rs:56-58`). No substitute window/title/timer data/close control/fixed size/custom backdrop appears. Real pixels remain OP-T2-4 PENDING. |
| **R10** | **SATISFIED** | Restore allow → enabled button → click mark → `confirm_restore`, with no action, timer mutation, repository access, clear, or repaint classification (`crash_recovery_dialog.rs:46-54`). `ActionDrain` is unchanged. Any subsequent write is solely the normal post-drain scheduler (`tempus_deck_app.rs:132-133`). Task 1 timestamp recompute tests remain authoritative. |
| **R11** | **SATISFIED** | Pause-all uses its independent gate, marks on click, queues only after `confirm_pause_all` returns true, captures click-time RUNNING ids in slice order, and emits existing `Apply(Pause)` (`crash_recovery_dialog.rs:58-83`). It has no RUNNING-count disable, so zero RUNNING consumes with an empty batch. Existing drain supplies per-action clock/persistence/reload/sync/repaint (`action_drain.rs:30-48,64-76`). |
| **R12** | **SATISFIED** | Content handles Restore before Pause-all, then `ModalResponse::should_close()` dismissal (`crash_recovery_dialog.rs:26-44,47-69`). Escape/backdrop is not separately consumed. Pause-all focus is requested only when the one-shot state returns true (`:58-63`; state `:28-34`). Standard buttons retain visible accessible names. Default Modal blocking and real keyboard behavior remain OP-T2-4/7 PENDING. |
| **R13** | **SATISFIED** | Two independent `Option<Instant>` fields, initialized `None` in both constructors, use the existing 300 ms window (`debounce.rs:25-39,49-73,127-150`). No `DebounceAction` variant or sentinel id was added (`:17-23`). Crash tests cover both boundaries and all eight existing gates in both directions (`debounce_crash_recovery_tests.rs:21-30,32-78`). |
| **R14** | **SATISFIED** | Initial tab remains `Tab::Running` (`tempus_deck_app.rs:55`); no modal code changes selection, sends viewport commands, calls sizing helpers, or closes info sessions. Layout uses default Modal plus `horizontal_wrapped` only (`crash_recovery_dialog.rs:26-44`). `tabs.rs`, `action_drain.rs`, and window helpers retain their prior behavior; native/layout checks remain OP-T2-8/9 PENDING. |
| **R15** | **SATISFIED** | Source search finds exactly two repaint calls at `tempus_deck_app.rs:137,145`, in the required order. Checkpoint DB calls are confined to boot load (`checkpoint_store.rs:25`), due save (`:76`), and exit clear (`:64`). Clock calls are boot (`main.rs:70`), display frame (`tempus_deck_app.rs:110`), and existing drained Create/Apply (`action_drain.rs:54,70`). Fixed dialog content allocates no id vector except accepted Pause-all (`crash_recovery_dialog.rs:64-83`). |
| **R16** | **SATISFIED** | Fatal boot propagation is at `main.rs:57-78`; exact due-save and clear stderr messages are at `tempus_deck_app/recovery.rs:39-40,47-48`. No checkpoint error UI, loading/network path, timestamp formatting, count, or stale-time presentation exists in the dialog (`crash_recovery_dialog.rs:26-44`). |
| **R17** | **SATISFIED** | Store is privately AppState-owned and egui-free (`app_state.rs:32-43`); checkpoint/geometry/shell child modules have the specified responsibilities (`app_state/checkpointing.rs`, `app_state/geometry.rs`, `tempus_deck_app/recovery.rs`). Geometry accessors retain their prior signatures/bodies (`app_state/geometry.rs:10-22`). Only `CheckpointStore` is newly re-exported (`app/mod.rs:45-53`). Mechanical limits are recorded in §6. The unauthorized S1 field removal is a contract/authority failure tracked under R4/FE-01, not a file-cap workaround. |
| **R18** | **SATISFIED** | All nine exact-name store scenarios exist in `checkpoint_store_tests.rs:41-164`, use real in-memory SQLite and injected `UnixSeconds`, including query-only failure throttling and direct-row cache isolation. All nine pass in the gate log at lines 374-380, 387, and 423. The same-store post-clear schedule assertion is present at `:120-133`. |
| **R19** | **SATISFIED** | Five exact-name egui-free dialog-state scenarios exist at `crash_recovery_dialog_state_tests.rs:5-57`; three crash-gate scenarios exist at `debounce_crash_recovery_tests.rs:32-78`. All eight pass in gate-log lines 384-389 and 393-395. No renderer test or reopen API was introduced. |
| **R20** | **SATISFIED** | Frozen checkpoint-repository, reopen-recompute, drain, repaint, and old debounce tests are unchanged by the Task 2 diff; only `AppStateSources` fixture construction changed in three drain fixtures (`action_drain_history_tests.rs:19-28`, pause-all helper `:19-28`, repaint helper `:21-30`). Empty stores are shell-unscheduled, so fixtures do not write checkpoints. All pre-existing and new suites pass: 285/285. |
| **R21** | **SATISFIED** | Prescribed Alpine/Docker command rerun for this verification: exit 0; fmt/check/test/clippy all pass; `ALL CHECKS PASSED`; 285 tests. See §2.2. No host Cargo was used. |
| **R22** | **DEVIATED** | Required mechanism/module documentation is present: architecture Data Flow item 3 (`architecture.md:224-246`), conventions §14 (`egui-ui-conventions.md:629-697`), and the new module map entries (`project-structure.md:7-61`). No Task 3/Settings implementation or TODO change appears. **However, docs describe the unauthorized single-baseline mechanism (FE-01), §14 states the wrong click sequence and §7 retains the old “fixed” shell order (FE-02), and diff-check reports the trailing blank line (FE-03).** |

## 5. V1–V27 verification matrix

| ID | Verdict | Verification evidence |
|---|---|---|
| **V1** | **PASS** | R1: `checkpoint_store.rs:75-89,92-96`; legacy test `checkpoint_store_tests.rs:108-117`; unchanged persistence diff. |
| **V2** | **PASS** | R2: `main.rs:24-49,57-78`; sole production load `checkpoint_store.rs:24-25`; two-argument constructor `tempus_deck_app.rs:49`. |
| **V3** | **PASS** | R3: exact predicate `checkpoint_store.rs:92-96`; missing/299/future/300 test passed (`checkpoint_store_tests.rs:76-96`; gate log `:387`). |
| **V4** | **PASS** | Immediate first marker and repeated 299/300 boundaries passed (`checkpoint_store_tests.rs:41-63`; gate log `:375-376`). This row does not waive the separate V7 dual-baseline failure. |
| **V5** | **PASS** | Boot row seeds restart cadence (`checkpoint_store.rs:24-33`; test `:65-74`; gate log `:380`). |
| **V6** | **PASS** | Post-drain same-`now` scheduling and open-prompt skip at `tempus_deck_app.rs:129-145` and `tempus_deck_app/recovery.rs:35-41`; no new scheduler repaint/clock/thread. |
| **V7** | **FAIL** | No-running/backward-clock and failure-throttle tests pass (`checkpoint_store_tests.rs:98-106,135-146`; gate log `:374,423`), **but success updates only one baseline and no last-success field exists** (`checkpoint_store.rs:14-18,24-33,75-79`). Required dual-baseline semantics are absent. |
| **V8** | **PASS** | `tempus_deck_app.rs:149-158`, `tempus_deck_app/recovery.rs:44-50`, `checkpoint_store.rs:61-68`; source search found no second production clear or pre-clear load. |
| **V9** | **PASS** | Task 2 diff contains no exit-behavior setting, close interception, exit-confirm dialog, `Drop`, or Settings implementation. Dialog choices do not call clear. |
| **V10** | **PASS** | One boot construction (`tempus_deck_app.rs:49-63`), no reopen/evaluate API (`crash_recovery_dialog_state.rs:12-59`), five one-shot tests passed (gate log `:384-389`). |
| **V11** | **PASS** | Exact real Modal/id/two labels/Restore-then-Pause-all row at `crash_recovery_dialog.rs:26-44`; no forbidden substitute or extra content. GUI presentation remains OP-T2-4 PENDING. |
| **V12** | **PASS** | `style.rs:56-58`; Task 2 style diff contains no other value change. Existing navigation/sizing/theme code remains unchanged apart from the specified insertion. |
| **V13** | **PASS** | Restore path contains only gate/confirm and no action (`crash_recovery_dialog.rs:46-54`); scheduler/repaint/drain remain external and unchanged (`tempus_deck_app.rs:132-146`). |
| **V14** | **PASS** | Click-time slice-id capture and only `Apply(Pause)` at `crash_recovery_dialog.rs:64-83`; existing per-id/empty/stale/repaint behavior passed in gate log `:325-333`. |
| **V15** | **PASS** | Static precedence/dismissal/focus/full-name buttons at `crash_recovery_dialog.rs:26-69`; one-shot state tests passed. Actual Escape/backdrop/focus/keyboard behavior is OP-T2-7 PENDING. |
| **V16** | **PASS** | `debounce.rs:17-39,49-73,127-150`; complete eight-gate cross-independence test `debounce_crash_recovery_tests.rs:52-78`; all three tests passed (gate log `:393-395`). |
| **V17** | **PASS** | No dialog-native resize/tab/info-session call exists; default Modal/wrapped row only (`crash_recovery_dialog.rs:26-44`). Initial Running tab at `tempus_deck_app.rs:55`. Constrained runtime layout remains OP-T2-8 PENDING. |
| **V18** | **PASS** | Exactly two repaint sites (`tempus_deck_app.rs:136-146`), confined DB call sites (`checkpoint_store.rs:25,64,76`), sanctioned clocks (`main.rs:70`; `tempus_deck_app.rs:110`; `action_drain.rs:54,70`), click-only id allocation (`crash_recovery_dialog.rs:75-83`). Empty drain/repaint tests passed (gate log `:329,331,335`). |
| **V19** | **PASS** | Fatal boot path `main.rs:57-78`; exact stderr strings `tempus_deck_app/recovery.rs:39-40,47-48`; no new UI/network/loading/time-format path in `crash_recovery_dialog.rs`. |
| **V20** | **PASS** | Private store ownership `app_state.rs:32-43`; shell-only dialog state `tempus_deck_app.rs:35-46`; four-field thin view `crash_recovery_dialog.rs:18-23`; required private child modules and sole new re-export `app/mod.rs:45-53`. |
| **V21** | **PASS** | Mechanical audit in §6: every touched source/test file ≤200 lines; inspected function/test bodies ≤50 lines; depth/argument/privacy rules retained; frozen files unchanged; no cap workaround or unrelated production refactor. The spec-mandated field removal is separately failed under V7 and the junior-authority check, not hidden by this mechanical pass. |
| **V22** | **PASS** | Nine exact-name store tests at `checkpoint_store_tests.rs:41-164`; all passed in gate log `:374-380,387,423`; real in-memory SQLite/query-only/cache-isolation fixtures are present. |
| **V23** | **PASS** | Five exact-name state tests at `crash_recovery_dialog_state_tests.rs:5-57`; all passed in gate log `:384-389`; no egui context or reopen API. |
| **V24** | **PASS** | Existing checkpoint repository tests passed (gate log `:524-529`), six reopen-recompute tests passed (`:364-370`), Pause-all/repaint tests passed (`:325-333`), and the full suite is 285/285 (`:607`). Frozen-file diff is empty. |
| **V25** | **PASS** | Current 4.5a gate: exit 0, fmt/check/test/clippy pass, `ALL CHECKS PASSED`, 285 tests (`dev-checks-20261216T142803Z.log:2,286,607,621-625`). No host Cargo. |
| **V26** | **FAIL** | Architecture/conventions/structure contain the required sections and no out-of-scope implementation, but the documented mechanism is not the exact normative one: single-baseline wording (FE-01), wrong gate sequence and stale fixed order (FE-02). Trailing blank line is FE-03. |
| **V27** | **PASS (reporting only)** | §8 carries OP-T2-1..9 with every item **PENDING** and explicit Windows evidence rules. No container result is represented as GUI/crash-process evidence. No OP item itself has passed. |

## 6. Mechanical limits and implementer-boundary audit

### 6.1 Touched source/test file line counts

All Task 2-touched `src/` files are at or below 200 lines:

| File | Lines | File | Lines |
|---|---:|---|---:|
| `src/main.rs` | 95 | `src/app/app_state.rs` | 193 |
| `src/app/app_state/checkpointing.rs` | 31 | `src/app/app_state/geometry.rs` | 23 |
| `src/app/app_state_sources.rs` | 16 | `src/app/app_state_test_helpers.rs` | 51 |
| `src/app/checkpoint_store.rs` | 113 | `src/app/checkpoint_store_tests.rs` | 164 |
| `src/app/crash_recovery_dialog.rs` | 84 | `src/app/crash_recovery_dialog_state.rs` | 63 |
| `src/app/crash_recovery_dialog_state_tests.rs` | 57 | `src/app/debounce.rs` | 160 |
| `src/app/debounce_crash_recovery_tests.rs` | 78 | `src/app/mod.rs` | 53 |
| `src/app/style.rs` | 124 | `src/app/tempus_deck_app.rs` | 159 |
| `src/app/tempus_deck_app/recovery.rs` | 51 | `src/app/action_drain_history_tests.rs` | 170 |
| `src/app/action_drain_pause_all_test_helpers.rs` | 92 | `src/app/action_drain_repaint_test_helpers.rs` | 112 |

Frozen comparison files also remain within their prior limits: `action_drain.rs` 185, `tabs.rs` 195, `debounce_tests.rs` 185, and `app_state_reopen_recompute_tests.rs` 190.

### 6.2 Functions, depth, parameters, privacy

- Manual inspection found no touched function/test body over 50 lines. Examples near the upper end are `TempusDeckApp::update` (`tempus_deck_app.rs:106-147`, 40-line body) and `pause_all_batch_pauses_only_running_and_persists_each_pause` (`action_drain_pause_all_tests.rs:9-48`, 38-line body).
- New logic uses early returns/helpers and remains within maximum depth 2. Compound conditions are not introduced in Task 2 code.
- Public new operations have at most two explicit parameters; renderer/shell collaborations use the specified parameter objects.
- Store/dialog/shell fields remain private. `CrashRecoveryDialogView` exposes only the four fields required by the spec; only boot-required `CheckpointStore` is newly re-exported.
- No commented-out implementation, dependency edit, Task 3 close behavior, or unrelated production refactor appears.

### 6.3 Junior 50% restriction

- **Violation:** S1 removed a normative store field and changed the specified cadence-state representation. That is an architectural/behavioral-contract decision, not an internal helper name or minor local detail. It should have been returned to the planner, not applied as simplification.
- **Acceptable:** S2/S3 test-only fixture deduplication is `#[cfg(test)]`, `pub(crate)`, behavior-preserving, and limited to the required fixture connections. F1–F4 repaired required test coverage/naming without changing production behavior.
- All other inspected ownership, modal, scheduler, debounce, styling, module, and scope decisions follow the spec.

## 7. Required fix steps (caller routes; not implemented here)

### FIX-01 — Restore the dual-baseline store contract and align mechanism docs

1. In `src/app/checkpoint_store.rs`, restore the private field:
   `last_saved_at: Option<UnixSeconds>` beside `last_save_attempt_at`.
2. In `CheckpointStore::new`, seed **both** fields from the loaded row’s `saved_at`; retain exactly one boot `load` and the existing cached stale predicate.
3. In `clear`, reset **both** baselines and `startup_crash_checkpoint` only after repository clear succeeds.
4. In `attempt_save`, restore distinct outcome handling:
   - success: set `last_saved_at = Some(now)` and `last_save_attempt_at = Some(now)`, then return `Ok(true)`;
   - failure: set only `last_save_attempt_at = Some(now)` and return the original storage error;
   - preserve the existing one-save-call and 300-second scheduling behavior.
5. Strengthen existing tests without changing their required names/scenarios:
   - in `first_running_checkpoint_saves_immediately`, assert both private baselines equal `Some(UnixSeconds::new(1000))` after success;
   - in `failed_save_is_throttled_for_300_seconds`, assert `last_saved_at` remains `None` while the attempt baseline advances to each failed-attempt timestamp;
   - retain the same-store clear/restart, cache-isolation, and all other existing assertions.
6. Replace single-baseline wording in `.agent/project-info/architecture.md:231-235`, `.agent/project-info/context.md:29-33`, and `.agent/project-structure.md:29` with the normative mechanism: boot seeds both; normal success advances both; failure advances only the separate attempt/retry baseline; `last_saved_at` continues to describe the last success.
7. Do not change the modal, persistence schema/repository, scheduler call sites, or public API for this fix.

### FIX-02 — Correct the egui conventions

1. At `docs/egui-ui-conventions.md:237-242`, insert the crash modal after the History modal and insert post-drain checkpoint scheduling before the two existing repaint sites. Keep the two repaint sites and their order unchanged.
2. At `docs/egui-ui-conventions.md:663-670`, replace both misleading sequences with:
   - Restore: `allow_crash_restore()` → `add_enabled` → on accepted click `mark_crash_restore_used()` → `confirm_restore()`;
   - Pause all: `allow_crash_pause_all()` → `add_enabled()` → on accepted click `mark_crash_pause_all_used()` → `confirm_pause_all()` → only on true, capture ids and queue Apply(Pause).
3. Leave §14’s correct shell-order paragraph at `:684-691` and §6’s two-site repaint policy intact.

### FIX-03 — Remove the extra documentation blank line

Remove the additional blank line at the end of `docs/egui-ui-conventions.md`, leaving one normal trailing newline after the final content line.

### Post-fix validation required by the caller/implementer

1. Re-run `git diff --check 9651156..HEAD`; require no output.
2. Call `alpine-vm_vm_status`, then run exactly:
   `docker compose -f /multi-time-counter/docker-compose.yml run --rm rust sh scripts/dev-checks.sh`.
3. Require exit 0 and `ALL CHECKS PASSED`; the proposed assertion-only test strengthening keeps the count at 285.
4. Re-run 4.5a verdicts for R4/R22 and V7/V26. OP-T2-1..9 remain PENDING regardless of the new gate result.

## 8. Windows operator checklist — ALL PENDING

**No item below was executed in this verification.** Container success is never GUI or crash-process evidence.

### 8.1 Setup and evidence rules

- Back up the operator database before destructive/crash trials. Use the normal Windows `%APPDATA%\TempusDeck\tempusdeck.sqlite3` location unless deliberately isolated.
- Inspect checkpoint contents outside the running app with a Windows SQLite tool and:

```text
SELECT active_timer_id, snapshot_state, saved_at FROM checkpoint WHERE id = 1;
```

`saved_at` uses the existing ISO UTC format. No result means no row. For clean-exit evidence, `SELECT COUNT(*) FROM checkpoint WHERE id = 1;` must return 0.

- “Force-end” means Windows Task Manager/Details → End task or an equivalent forced kill, never title-bar Close. Allow the prior SQLite statement to finish; do not kill during an external DB write.
- Measure recent/stale trials from observed `saved_at`, not merely process launch. Wait at least 300 seconds plus normal clock/inspection tolerance for stale trials.
- Record actual dialog/timer/event/database behavior. Do not patch timing, retry failed validation, or infer GUI success from tests.

### OP-T2-1 — Initial marker and exact periodic cadence — **PENDING**

Start with no checkpoint row. Create one RUNNING timer and confirm the first supplied running frame creates a row with `active_timer_id` NULL, `snapshot_state` `running`, and current `saved_at`. Record it. Interact normally for less than five minutes and confirm no earlier rewrite. After the 300-second boundary with the timer still RUNNING, confirm one refreshed timestamp, then stability for another sub-five-minute interval. Confirm visible elapsed continues normally.

### OP-T2-2 — No-running suspension and unconditional clean-exit clear — **PENDING**

With a checkpoint present, pause every RUNNING timer, note `saved_at`, wait beyond 300 seconds with only Paused/Stopped timers, and confirm no refresh. Separately start empty with only Paused/Stopped timers and confirm no row is created. Cleanly close in running and no-running trials; after each, checkpoint count is zero even when a row existed. Reopen and confirm no crash dialog after either clean exit.

### OP-T2-3 — Recent crash leaves row but shows no startup dialog — **PENDING**

Create a RUNNING timer and confirm its initial checkpoint. Force-end, confirm the same row remains, and relaunch while `now - saved_at < 300`. Confirm no crash modal and that persisted RUNNING elapsed advanced from timestamps. Leave the app running past the original checkpoint’s 300-second boundary: normal cadence refreshes the row, but no dialog appears mid-run or later in that process.

### OP-T2-4 — Stale startup modal content and input blocking — **PENDING**

Force-end with a checkpoint and relaunch only after diff ≥300 seconds. Confirm one centered real modal with backdrop appears on startup, with exactly `TempusDeck did not close cleanly.` then `Restore running timers from their saved timestamps?`, followed by `Restore` then `Pause all`. Confirm no timestamp, elapsed diff, timer count/list, close icon, error/loading UI, or extra title. Attempt tabs, cards, Running Pause all, History Restore, and an info window behind it; all background interaction must be blocked until dismissal.

### OP-T2-5 — Restore keeps recovered timers without new transitions — **PENDING**

Prepare at least two RUNNING timers, one Paused timer with known event history, and one stopped History timer. Force-end with a checkpoint, wait until stale, relaunch, and choose `Restore`. Confirm close; all formerly RUNNING timers remain RUNNING with elapsed including the closed gap; Paused remains Paused; stopped remains in History; no duplication/reorder. Inspect Info event lists and confirm Restore added no Resumed/Paused/other event. Confirm a fresh due checkpoint is written after Restore and the dialog never reopens in that process, including after waiting, changing tabs, and creating/resuming another timer.

### OP-T2-6 — Pause-all fallback pauses only RUNNING timers — **PENDING**

Repeat the mixed-state stale-start setup and choose `Pause all`. Confirm close and every click-time RUNNING card renders Paused on the follow-up frame without another interaction. Each formerly RUNNING timer gains exactly one Paused event with a valid drain timestamp; pre-paused gains none; stopped History is unchanged; active order is stable. Confirm no due checkpoint refresh after the batch leaves zero RUNNING timers and no second dialog. Cleanly close afterward and verify the old row is cleared.

### OP-T2-7 — Escape, backdrop, focus, and keyboard behavior — **PENDING**

In separate stale-start trials, dismiss with Escape and backdrop click. In both, confirm close, no Pause batch, RUNNING timers continue, no lifecycle events are added, and the dialog cannot reopen in that process. On another opening, confirm Pause all receives initial focus once, Tab navigates the two standard buttons, and Enter/Space activates the focused choice. Verify keyboard Restore matches OP-T2-5 and keyboard Pause all matches OP-T2-6.

### OP-T2-8 — Rapid input, constrained layout, and gate independence — **PENDING**

Use narrow native widths and confirm fixed modal text remains readable and the Restore/Pause-all row wraps without native auto-resize or horizontal clipping. Rapidly double-click each choice in separate stale-start trials; only one choice is consumed, no stacked dialog appears, and Pause all creates no duplicate events. After dismissal, verify Running Pause all, New timer, per-timer actions, Info, and History Restore remain governed only by their established gates rather than inheriting a crash-dialog block.

### OP-T2-9 — Regression and crash-versus-clean distinction — **PENDING**

Recheck ordinary create/pause/resume/stop, Running Pause all, elapsed ticking, History Remove/Restore, info editing, stable ordering, and geometry restore. Confirm Restore does not reopen or close unrelated info windows and Pause-all performs only normal snapshot synchronization. Contrast one forced termination with one clean close using the same running setup: forced termination leaves the last checkpoint and can produce a later stale prompt; clean close always removes it and never produces that prompt on reopen.

## 9. Work explicitly not performed

- No `src/` file, TODO file, implementation plan, spec, or existing documentation file was modified.
- No fix from §7 was implemented; the caller must route fixes.
- No commit, push, merge, branch operation, or Task 2 `[DONE]` marking was performed.
- No 4.5b adherence review or 4.6 task completion was performed.
- No Windows executable was launched, no forced process termination was performed, and no GUI/operator item was marked passed.

---

## 10. Re-verification after FIX-01..03 — 2026-12-16

- **Scope:** only R4, R22, V7, V26, and FE-01/FE-02/FE-03. Sections 1–9 remain unchanged as the pre-fix record.
- **Audited branch / current HEAD:** `feat/wave4-persistence-recovery` / `0c75730bff58b96f26107062aca0089c6835cfc5` (`fix(checkpoint): restore dual-baseline store contract and correct conventions docs`).
- **Methods:** inspected `git show 0c75730`, the current source/tests/documentation, and the post-fix gate log; ran `git diff --check 9651156..HEAD` with no output.

### 10.1 Previously failed/deviated item verdicts

| Item | New verdict | Re-verification evidence |
|---|---|---|
| **R4** | **SATISFIED** | `CheckpointStore` again has private `last_saved_at` and `last_save_attempt_at` fields (`src/app/checkpoint_store.rs:14-18`). `new` performs one load and seeds both from the boot row (`:25-35`); no-running/due behavior is retained (`:49-60,73-76`); successful clear resets both only after repository success (`:65-70`); save success advances both while failure advances only the attempt baseline and returns the original error (`:78-90`). The immediate-save and exact 299/300 cadence tests remain in `checkpoint_store_tests.rs:41-76`. |
| **V7** | **PASS** | Success now has explicit assertions for both baselines (`src/app/checkpoint_store_tests.rs:41-46`). Failure assertions prove `last_saved_at` stays `None` while the retry baseline advances at each failed attempt (`:137-153`). No-running/backward-clock coverage remains at `:100-108`. The post-fix gate records 285 passed, 0 failed (`logs/checks/dev-checks-20261216T144013Z.log:607,621`). |
| **FE-01** | **RESOLVED** | FIX-01 restored the normative field, seeding, success/failure updates, clear behavior, and direct test assertions cited under R4/V7. The mechanism docs now describe both baselines: `.agent/project-info/architecture.md:230-237`, `.agent/project-info/context.md:31-34`, and `.agent/project-structure.md:29`. The prior junior-restriction structural violation is therefore cured; no scoped structural deviation remains. |
| **R22** | **SATISFIED** | The required final mechanism and module map are accurate in `architecture.md:224-248`, `project-structure.md:7-61`, and `egui-ui-conventions.md:631-699`. The fix commit touches only the prescribed store/test and documentation files; it does not change the modal, persistence schema/repository, scheduler call sites, public API, Task 3, Settings, or TODO scope. FE-02 and FE-03 are closed below. |
| **V26** | **PASS** | Architecture/context/structure consistently document boot-seeded dual baselines, success advancing both, and failure advancing only retry (`architecture.md:230-237`; `context.md:31-34`; `project-structure.md:29`). Conventions §7 now includes the crash modal and post-drain scheduler in the actual shell order (`docs/egui-ui-conventions.md:237-244`; implementation `src/app/tempus_deck_app.rs:129-145`). Conventions §14 now states allow → enabled rendering → accepted-click mark → confirm/queue for both choices (`docs/egui-ui-conventions.md:665-678`), matching `src/app/crash_recovery_dialog.rs:47-69`. No out-of-scope implementation appears in commit `0c75730`. |
| **FE-02** | **RESOLVED** | Issue A is fixed by the exact Restore/Pause-all gate sequences at `docs/egui-ui-conventions.md:665-678`. Issue B is fixed by the complete fixed shell order at `:237-244`, including History modal → crash modal → drain → checkpoint scheduling → the two existing repaint sites. Both agree with the current renderer/shell evidence cited under V26. |
| **FE-03** | **RESOLVED** | `git diff --check 9651156..HEAD` produced no output. The extra blank line was removed by commit `0c75730`; `docs/egui-ui-conventions.md` now ends with the final renderer-design content at line 699. |

### 10.2 Updated overall verdict

**PASS — SPECIFICATION-COMPLETE for the static and automated verification scope.**

- **R1–R22:** **22 SATISFIED, 0 DEVIATED, 0 NOT IMPLEMENTED**.
- **V1–V27:** **27 PASS**; V27 remains a reporting-only pass, not operator evidence.
- **Front-end quality register:** FE-01, FE-02, and FE-03 are all **RESOLVED**; no further fix steps are required for the previously reported findings.
- **Container gate evidence:** PASS — `fmt-check`, `check`, `test`, and `clippy` each exit 0; `ALL CHECKS PASSED`; **285 passed, 0 failed** (`logs/checks/dev-checks-20261216T144013Z.log:2,286,607,621,624-625`). This re-verification inspected the existing post-fix log and did not rerun the gate.
- **Windows GUI/process validation:** **NOT PERFORMED**. **OP-T2-1 through OP-T2-9 all remain PENDING**; neither the static verdict nor the container log marks any operator item passed.
- **Re-verification boundaries:** only this report was modified. No `src/` change, commit, 4.5b review, 4.6 completion, Windows executable run, or forced process termination was performed.
