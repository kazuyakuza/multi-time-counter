# Task 5 Front-end Implementation Verification — Pause all + FULL Q1 repaint fix

- **Workflow step:** 4.5a only
- **Verification date:** 2026-12-15
- **Scope:** `.agent/todos/20261214/20261214-todo-1.md`, Task 5 only
- **Branch / verified HEAD:** `feat/operator-feedback-batch` / `6428ed0` at verification time; post-fix state `c8b19bd` (FIX-1 + Q-1/Q-2; verdicts in §1/§3/§4 reflect the post-fix state)
- **Authoritative spec:** `.kilo/plans/20261214-feedback-task5-pause-all-frontend-spec.md`, including amendment precedence and R17–R24
- **Implementation plan:** `.kilo/plans/20261214-feedback-task5-pause-all-q1.md`
- **Approved simplifications checked:** S1 and S3 applied; S2 remains rejected
- **Overall verdict:** **PASS post-fix (R22/V34 resolved in commit `c8b19bd`; see §7 FIX-1).** The production Pause-all and accepted-change repaint implementation matches the amended spec.
- **Q1 status:** **full amendment implemented; operator confirmation pending. Q1 remains OPEN.** The former paused-only stale-frame symptom was not runtime-reproduced before this amendment and is not claimed as reproduced or resolved here.

## 1. Result summary and evidence boundary

Post-fix state (commit `c8b19bd` applied FIX-1 + accepted Q-1/Q-2 hardening; gate re-run exit 0, 262 tests, target test `ok`):

| Check set | PASS | FAIL | PENDING-OPERATOR | Total |
|---|---:|---:|---:|---:|
| R1–R24 | 23 | 0 | 1 (R16) | 24 |
| V1–V36 | 33 | 0 | 3 (V25, V26, V36) | 36 |
| Operator checklist | 0 | 0 | 9 (OP-T5-1..9) | 9 |

Original pre-fix counts: R 22/1/1, V 32/1/3.

The only FAIL is test-evidence coverage: `empty_and_mixed_drains_combine_acceptance` places the accepted `Apply(Pause)` last, so it cannot demonstrate that a later action drains after an accepted result. Static production inspection proves the `for` loop and non-short-circuiting `|=` are correct, but R22 expressly requires this scenario in the egui-free test matrix.

No Windows GUI was run. Static source evidence and container tests do not prove button pixels, disabled visuals, keyboard delivery, immediate frame visibility, Q1 closure, or idle repaint behavior.

## 2. Automated gate evidence

`alpine-vm_vm_status` reported the VM running and SSH-reachable before the gate. The required command ran on the VM:

```text
docker compose -f /multi-time-counter/docker-compose.yml run --rm rust sh scripts/dev-checks.sh
```

Authoritative result: **exit code 0** and **`ALL CHECKS PASSED`**.

Evidence log: `logs/checks/dev-checks-20261215T143913Z.log` (gitignored):

- lines 2, 285, 596, and 598: fmt-check, check, test, and clippy each report `PASS` with exit 0.
- line 318: `running 262 tests`.
- lines 323–332: the seven repaint-classification tests and three Pause-all drain tests pass.
- lines 378 and 380: both Pause-all debounce tests pass.
- line 582: `test result: ok. 262 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out`.
- line 599: `ALL CHECKS PASSED`.

No host Cargo command was run. A transient SSH failure occurred only while first attempting to read the log; `vm_status` was checked again and the read succeeded. This did not affect the completed gate result.

## 3. Requirement verification — R1–R24

| ID | Status | Evidence / finding |
|---|---|---|
| R1 | PASS | `tabs.rs:102-107,112-136,148-154`: initial-time input and existing spacing precede one `horizontal_wrapped` row with `New timer` then `Pause all`; the row is outside the card `ScrollArea`. The renderer is unconditional in Running, including empty/paused-only states. History/Settings have no Pause-all control. |
| R2 | PASS | `pause_all_button.rs:21-27,30-36,49-51`: exact ordinary `egui::Button::new("Pause all")`, named compound predicate, default `add_enabled`, and mark-before-queue. No custom disabled styling, icon-only variant, or required tooltip exists. Keyboard/visual delivery remains OP-T5-1/8. |
| R3 | PASS | `tabs.rs:129-134` supplies only `app_state.running_timers()`. `pause_all_button.rs:34-43` allocates the click-local `Vec<i64>` only after an accepted click and appends exactly one `Apply(Pause)` per id in slice order. `tabs.rs:39-67` has no PauseAll variant or StoredTimer action payload. |
| R4 | PASS | Creation controls render before cards (`tabs.rs:102-107,126-165`), and actions are appended without sort/deduplication. `action_drain.rs:30-48,66-76,142-146` drains every action and defensively reloads on error. `timer_repository.rs:65-103,175-187` retains per-action transaction/domain error behavior. |
| R5 | PASS | `action_drain.rs:66-75` performs one `now_unix()` per Apply and reuses `AppState::apply`; `app_state.rs:142-145` persists and canonically reloads. No shared Pause-all timestamp or bulk path exists. `action_drain.rs:153-168` synchronizes open info snapshots; `app_state.rs:56-66` retains newest-first active ordering. |
| R6 | PASS | The commit diff for `app_state.rs` is empty; it remains 199 lines. Existing `running_timers()` is at `app_state.rs:69-71`. New egui code is private `pause_all_button.rs`; `mod.rs:32` privately declares it with no re-export. |
| R7 | PASS | `debounce.rs:25-35,46-66,109-121` adds the independent optional-`Instant` gate, initializes it in both constructors, and reuses the private 300 ms `DEBOUNCE_WINDOW`. No sentinel or new `DebounceAction` exists. Two-way independence tests are at `debounce_tests.rs:150-185`. |
| R8 | PASS | `tabs.rs:119,126-136` reuses `INITIAL_TIME_ACTION_SPACING` and default `horizontal_wrapped` spacing. The protected diff confirms `style.rs` and window modules are unchanged. No new token, fixed button width, breakpoint, auto-resize, toast, spinner, or network behavior appears. |
| R9 | PASS | This report preserves the distinction: the prior Q1 symptom is documented but unreproduced; render-before-drain and no-RUNNING cadence are static facts; actual visibility is operator evidence. See §6 below. |
| R10 | PASS (superseded) | Q1-A1 is historical under the amendment precedence. No pre-drain `matches!`/action-variant pre-scan was implemented. The approved full R17–R24 accepted-result design is present instead (`action_drain.rs:30-48`; `tempus_deck_app.rs:124-136`). |
| R11 | PASS (as amended by R19) | The only repaint sites are the permitted immediate accepted-change request and existing RUNNING-only 250 ms request (`tempus_deck_app.rs:124-137`). No gate-expiry timer or paused/stopped periodic cadence exists. |
| R12 | PASS | Required files and three scenarios exist. `action_drain_pause_all_tests.rs:9-44` covers mixed state/events/order, `:47-87` covers paused+stopped and completely empty no-ops, and `:90-132` covers stale/duplicate Pause continuation. Log lines 324–326 prove all three execute and pass over real in-memory SQLite. |
| R13 | PASS | `debounce_tests.rs:151-158` covers 299/300 ms; `:161-185` covers every required gate in both directions using seven fresh-clock closures. Both pass at log lines 378/380; the full 262-test run also passes every pre-existing debounce/ticking test. Constructor/method source independently proves the gate is initially open. |
| R14 | PASS | Gate result is exit 0 / `ALL CHECKS PASSED` / 262 tests. All touched source files are ≤200 lines and reviewed bodies/depth/argument/privacy rules hold; see §5. No dependency/schema/SQL/settings/boot/version change appears in the commit. |
| R15 | PASS | Directly affected conventions, project structure, architecture, and context were updated (`docs/egui-ui-conventions.md:32-88,138-221,223-320`; `.agent/project-structure.md:8-51`; `architecture.md:183-198,205-241,274-315`). One non-blocking stale attribute description is recorded as Q-2 in §8. |
| R16 | PENDING-OPERATOR | OP-T5-1..9 are all carried in §9 with PENDING status. No container result is used as visual, accessibility, frame-delivery, or Q1 runtime evidence. |
| R17 | PASS | The implementation selects approach (b): `ActionDrain::drain` returns an accepted-change bool (`action_drain.rs:30-48`), with no moved drain, pre-scan, hybrid, or second drain. The egui 0.31.1 semantics cited in §6 match the pinned docs. |
| R18 | PASS | `action_drain.rs:30-48` OR-accumulates every handler result without short-circuiting; empty input returns false. Create/Apply acceptance is `outcome.is_ok()` (`:53-75`); Remove returns `row_moved` (`:112-118`); Restore reads the count before dismissal (`:132-137`); all three excluded handlers return false (`:81-107,122-126`). |
| R19 | PASS | `tempus_deck_app.rs:122-137` retains render → one drain, captures `repaint_required`, performs one guarded immediate request, then the independent RUNNING-only 250 ms cadence. A source-wide search finds exactly these two repaint call sites and no `request_discard`. |
| R20 | PASS | OpenInfo, SaveDetails, and OpenHistoryRestoreDialog unconditionally contribute false (`action_drain.rs:81-107,122-126`). Their visibility exclusions are accurately documented at `docs/egui-ui-conventions.md:209-213` and `architecture.md:192-198`; no renderer/drain reorder or second drain exists. |
| R21 | PASS | Empty action vectors return false (`action_drain.rs:30-48`), so an immediate follow-up with no input cannot self-schedule; without RUNNING timers the second guard is also false. Clock call sites remain one display read plus one per Create/Apply (`tempus_deck_app.rs:103`; `action_drain.rs:54,70`). The flag adds only boolean outcome handling. |
| R22 | **PASS** (post-fix `c8b19bd`) | All seven named tests exist and pass, and the helper uses real in-memory SQLite. The original gap (accepted `Apply(Pause)` last in `empty_and_mixed_drains_combine_acceptance`) was repaired per §7 FIX-1: the batch now runs `Apply(Pause)` first with a reopened `OpenInfo` session as the post-acceptance witness. |
| R23 | PASS | Conventions §6 contains the five required normative bullets verbatim (`docs/egui-ui-conventions.md:189-199`), §7 has the amended order (`:223-265`), and architecture has the two-site rule/no-loop invariant (`architecture.md:216-224,274-283`). `context.md:179-186` keeps Q1 OPEN pending OP-T5-9. |
| R24 | PASS | The production diff is limited to the specified Pause-all/drain/shell files; protected production files are unchanged. `action_drain.rs` is 185 lines and all other caps hold. Runtime Q1 closure is not claimed; V36/OP-T5-9 remains pending. |

## 4. Verification matrix — V1–V36

| ID | Status | Acceptance evidence |
|---|---|---|
| V1 | PASS | Layout and always-present control: `tabs.rs:102-136,148-154`. |
| V2 | PASS | Exact label, ordinary Button, named enabled predicate, default disabled rendering: `pause_all_button.rs:21-27,49-51`; keyboard/a11y runtime evidence is OP-T5-8. |
| V3 | PASS | RUNNING-only source at `tabs.rs:129-134`; existing accessor at `app_state.rs:69-71`; empty Task 5 diff for `app_state.rs`. |
| V4 | PASS | Click-only id capture and ordered Apply(Pause) queue at `pause_all_button.rs:34-43`; no PauseAll variant at `tabs.rs:39-67`. |
| V5 | PASS | Pre-render RUNNING slice excludes paused/stopped/new same-frame Create; actions extend the queue before later card actions (`tabs.rs:126-165`), with no sort/dedup. |
| V6 | PASS | Existing independent error/reload/continue path at `action_drain.rs:30-48,66-76,142-146` and `timer_repository.rs:65-103`; stale scenario passes at log line 324. |
| V7 | PASS | One drain-time clock read per success at `action_drain.rs:54,67-75`; existing apply/reload/info-sync path remains at `app_state.rs:142-145` and `action_drain.rs:153-168`. |
| V8 | PASS | Mixed-state/order/event assertions at `action_drain_pause_all_tests.rs:9-43`; test passes at log line 326. |
| V9 | PASS | `app_state.rs` 199 lines and byte-unchanged by this commit; `tabs.rs` 195 lines; thin renderer is 51 lines. |
| V10 | PASS | Dedicated gate at `debounce.rs:35,109-121`; 299/300 and full independence tests at `debounce_tests.rs:151-185`; log lines 378/380. |
| V11 | PASS | Allow → render → mark → queue at `pause_all_button.rs:21-43`; no per-timer `mark_used` call exists in that file. |
| V12 | PASS | Existing spacing/wrapping at `tabs.rs:119,126-136`; `style.rs` and window files have no Task 5 diff. |
| V13 | PASS | §6 explicitly separates the unreproduced historical symptom, static frame facts, amendment wiring, and pending runtime result. |
| V14 | PASS (superseded) | Explicit FULL amendment approval is recorded in the plan at lines 16–29. No Q1-A1 pre-scan exists; full result-driven wiring is at `tempus_deck_app.rs:124-136`. |
| V15 | PASS (as amended) | Source-wide repaint search returns only `tempus_deck_app.rs:128,136`; no renderer/drain repaint, `request_discard`, action pre-scan, or paused cadence exists. |
| V16 | PASS | Paused+stopped and fresh-empty no-op coverage at `action_drain_pause_all_tests.rs:47-87`; log line 325. |
| V17 | PASS | Exact Stop(A), Pause(A), Pause(B), Pause(B) scenario and no-extra-event/continuation assertions at `action_drain_pause_all_tests.rs:90-132`; log line 324. |
| V18 | PASS | Real `Connection::open_in_memory()` fixtures at `action_drain_pause_all_test_helpers.rs:14-29`; no egui context. Actual renderer construction statically matches the test vector (`pause_all_button.rs:34-43`; test `:16-22`). |
| V19 | PASS | Both named debounce tests pass (log lines 378/380), and all 262 tests pass (log line 582), including existing debounce/ticking coverage. |
| V20 | PASS | Ordinary `show` performs only gate/emptiness checks (`pause_all_button.rs:21-32`); id allocation is isolated to accepted click (`:34-43`); drain reuses per-Apply persistence. |
| V21 | PASS | File/body/depth/argument/privacy audit in §5 passes. `pause_all_enabled` is private and `mod pause_all_button` has no re-export. |
| V22 | PASS | Required VM gate exited 0 with `ALL CHECKS PASSED`; log line 582 reports 262/262 tests. No host Cargo used. |
| V23 | PASS | `git diff 6428ed0^ 6428ed0 --name-status` lists only the 15 intended source/docs files. Protected diff for AppState/style/domain/persistence/main/Cargo files is empty. |
| V24 | PASS | Documentation changes are confined to conventions, structure, architecture, and context and contain the required Task 5 topics. Q-2 records a minor declaration wording mismatch without changing this scope verdict. |
| V25 | PENDING-OPERATOR | OP-T5-1..6 and OP-T5-8 are PENDING in §9; no GUI results are inferred from tests. |
| V26 | PENDING-OPERATOR | FULL amendment approval is recorded; OP-T5-7 is retained as superseded by OP-T5-9. Actual Pause-all and paused-only Stop follow-up results await OP-T5-9. |
| V27 | PASS | Approach (b) and render → drain wiring are proven at `action_drain.rs:30-48` and `tempus_deck_app.rs:102-137`; pinned egui semantics are traced in §6. |
| V28 | PASS | Create/Apply bool outcomes at `action_drain.rs:53-75`; accepted/rejected scenarios pass at log lines 323/329. Queue order and existing synchronization are unchanged. |
| V29 | PASS | Actual Remove result and pre-dismissal Restore count at `action_drain.rs:112-118,132-137`; scenario passes at log line 332. |
| V30 | PASS | Exclusion handlers at `action_drain.rs:81-107,122-126`; accepted/excluded session scenarios pass at log lines 327/330/331. Docs do not claim same-frame visibility for them. |
| V31 | PASS | Exactly two post-drain repaint sites in required order at `tempus_deck_app.rs:124-137`; no other repaint call exists under `src/`. |
| V32 | PASS | Empty drain false at `action_drain.rs:30-48`, empty-follow-up witness at `action_drain_repaint_tests.rs:197`, and no-RUNNING guard at `tempus_deck_app.rs:135-137`; static trace in §6 proves zero idle self-requests. |
| V33 | PASS | Clock search finds only display/Create/Apply call sites (`tempus_deck_app.rs:103`; `action_drain.rs:54,70`). No added timer-id allocation/DB read occurs in boolean classification. |
| V34 | **PASS** (post-fix `c8b19bd`) | R22 scenario 7 complete after FIX-1: the accepted Apply is followed by an observable reopened `OpenInfo` session; gate re-run exit 0 with 262 tests passing. |
| V35 | PASS | Amended two-site/exclusion/no-loop docs: `docs/egui-ui-conventions.md:189-221`; `architecture.md:274-283`. Q1 stays OPEN at `context.md:179-186`; no dated closure claim exists. |
| V36 | PENDING-OPERATOR | Caps, gate, and scope checks pass, but actual immediate visibility/idle behavior requires OP-T5-9. No runtime-resolution claim is made. |

## 5. Source limits, scope, simplification, and implementer-restriction audit

Touched/new source line counts at HEAD:

| File | Lines | File | Lines |
|---|---:|---|---:|
| `action_drain.rs` | 185 | `debounce.rs` | 127 |
| `debounce_tests.rs` | 185 | `mod.rs` | 47 |
| `pause_all_button.rs` | 51 | `tabs.rs` | 195 |
| `tempus_deck_app.rs` | 148 | `action_drain_pause_all_test_helpers.rs` | 90 |
| `action_drain_pause_all_tests.rs` | 132 | `action_drain_repaint_test_helpers.rs` | 110 |
| `action_drain_repaint_tests.rs` | 198 |  |  |

- Every reviewed function/test body is ≤50 lines; nesting is ≤2; new functions have at most two explicit parameters plus `self`, with the specified parameter-object exceptions.
- `app_state.rs` remains 199 lines and `style.rs` remains untouched. Domain, persistence, SQL/schema, boot/window helpers, dependencies, and version files have no Task 5 diff.
- S1 is applied: the second `create_stopped` is a bare statement at `action_drain_repaint_tests.rs:70`.
- S2 remains rejected: stopped-id snapshots stay inline at `action_drain_pause_all_tests.rs:54,69`, and no helper was added.
- S3 is applied: `action_drain_repaint_tests.rs:4-5` has only the nested `#[path]` declaration; the parent declaration remains `#[cfg(test)]` at `action_drain.rs:183-185`.
- No unauthorized production architecture or scope choice was found. FIX-1 addresses a coverage deficiency inherited from the plan's scenario wording/snippet, not an implementer production redesign.

## 6. Q1 static frame trace and egui 0.31.1 semantics

1. **Historical evidence limit:** the earlier paused-only → Stop → idle symptom was documented as a risk, not runtime-reproduced. This verification does not rewrite that history.
2. **Click frame:** `tempus_deck_app.rs:102-123` renders the central tab/cards, previously open info windows, and the current History modal before `drain_actions` at `:124`. Thus the click frame has already rendered pre-drain state.
3. **Accepted mutation:** `ActionDrain::drain` executes the complete vector and returns the R18 bool. The shell calls `ctx.request_repaint()` once iff that result is true (`tempus_deck_app.rs:124-129`).
4. **Pinned library contract:** egui 0.31.1 [`Context::request_repaint`](https://docs.rs/egui/0.31.1/egui/struct.Context.html#method.request_repaint) says a call during a frame issues another frame right after it and repeated calls still issue only one repaint. [`request_repaint_after`](https://docs.rs/egui/0.31.1/egui/struct.Context.html#method.request_repaint_after) requests a frame after at most the supplied delay, may run sooner, and uses the smallest requested delay.
5. **No self-loop:** accepted frame N requests follow-up N+1. With no new input, N+1 creates an empty vector (`tempus_deck_app.rs:102`), whose drain returns false. If no RUNNING timers remain, `has_running_timers()` is false and neither repaint guard fires: zero application repaint requests. If RUNNING timers remain, only the established 250 ms request fires.
6. **Exclusions remain exclusions:** OpenInfo, SaveTimerDetails, and OpenHistoryRestoreDialog return false and are not guaranteed an immediate follow-up by this amendment. Their later visibility must not be reported as an R18 failure.
7. **Evidence limit:** this proves classification and call-site wiring, not actual Windows frame delivery. Q1 closes only after OP-T5-9 passes with dated evidence.

## 7. Spec-vs-implementation diff and mandatory fix

### FIX-1 — R22/V34: add an observable action after the accepted mixed-drain action

**Current diff:** `action_drain_repaint_tests.rs:189-196` drains `[OpenInfo, Apply(Pause)]`. The accepted Apply is last, so the test cannot detect an implementation that stops draining after the first accepted result. Production `action_drain.rs:30-48` is already correct and must not be redesigned.

**Directly executable repair for the caller/implementer:**

1. Edit only `src/app/action_drain_repaint_tests.rs`, inside `empty_and_mixed_drains_combine_acceptance`.
2. Immediately after the existing excluded-only drain assertion (currently ending at line 188), insert:

   ```rust
   drain.info_windows.close(timer_id);
   ```

3. In the following accepted batch, swap the two actions so `Apply(Pause)` is first and `OpenInfo` is second. The resulting tail of the test must be:

   ```rust
   drain.info_windows.close(timer_id);
   assert!(drain.drain(vec![
       TabAction::Apply {
           timer_id,
           action: TimerAction::Pause,
       },
       TabAction::OpenInfo { timer_id },
   ]));
   assert!(drain.info_windows.is_open(timer_id));
   assert!(!drain.drain(Vec::new()));
   ```

   Replace the current `assert!(running_ids(drain.app_state).is_empty());` with the shown `is_open` assertion. The preceding excluded-only batch opens the session; closing it creates a clean witness. The true batch result proves the accepted Pause ran, and the reopened session proves the later OpenInfo also drained. The final empty drain remains the no-self-loop witness.
4. This adds one physical line: `action_drain_repaint_tests.rs` becomes 199 lines, and the test remains below 50 body lines. Do not add blank lines or alter production code/test names.
5. Call `alpine-vm_vm_status`, then rerun:

   ```text
   docker compose -f /multi-time-counter/docker-compose.yml run --rm rust sh scripts/dev-checks.sh
   ```

   Require exit code 0 and `ALL CHECKS PASSED`; confirm `empty_and_mixed_drains_combine_acceptance` passes and the file remains ≤200 lines.

No other mandatory production fix is identified.

## 8. Front-end quality issues (non-blocking)

### Q-1 — Strengthen the Pause-all event-order assertion

`action_drain_pause_all_tests.rs:38-43` checks one Paused event for both newly paused ids but explicitly asserts `last() == Paused` only for `first_id`. Production append behavior is correct (`timer_repository.rs:74-90`), so R12/V8 passes; for symmetric regression evidence, add the equivalent `last()` assertion for `last_id`. This is test hardening, not a current behavior failure.

### Q-2 — Align the helper declaration wording with approved S3

`.agent/project-structure.md:51` calls the repaint fixture a nested ``#[cfg(test)] #[path]`` child. After approved S3, the literal nested declaration has only `#[path]` (`action_drain_repaint_tests.rs:4-5`); test-only compilation comes from the parent's outer `#[cfg(test)]` (`action_drain.rs:183-185`). Recommended wording:

> nested `#[path]` child, test-only through the parent `repaint_tests` module's outer `#[cfg(test)]` declaration

This is a documentation precision issue; effective compilation and V24's documentation-scope result are unaffected.

### Q-3 — Near-cap test file

`action_drain_repaint_tests.rs` is 198/200 lines and will be 199/200 after FIX-1. This is currently compliant and consistent with the accepted S3 trade-off. Future edits must preserve the cap rather than adding blank-line separation or unrelated helpers.

## 9. Operator Windows checklist — all PENDING

Record build/HEAD, Windows version, date/time, exact observed behavior, and evidence for every item. Do not convert static/container PASS results into GUI PASS results.

### OP-T5-1 — Placement, presence, and disabled state — PENDING

1. Open Running with no timers. Confirm the initial-time row is first, then the existing gap, then one action row with `New timer` before `Pause all`, above the card scroll region.
2. Confirm `Pause all` is visible with normal disabled visuals and cannot be clicked. Repeat with only paused timers.
3. Confirm History and Settings contain no Pause-all control, no new heading/count/progress text, and no confirmation dialog.

### OP-T5-2 — Mixed-state bulk behavior and existing paused timers — PENDING

1. Create at least three timers; pause one and record its existing pause/resume history in Info.
2. Click `Pause all` once. Confirm every previously RUNNING card becomes Paused and the already-paused card gains no new Pause event.
3. Confirm stopped cards remain only in History, no active card changes position, and no confirmation/extra dialog appears.

### OP-T5-3 — Per-timer persistence and restart durability — PENDING

1. With several RUNNING timers, click `Pause all` once and inspect every Info event list.
2. Confirm exactly one new Paused event per previously RUNNING timer, with valid per-action timestamps and no event added to already-paused/stopped timers.
3. Close and reopen the app. Confirm all timers remain Paused and their histories/timestamps remain correct.

### OP-T5-4 — Debounce and duplicate prevention — PENDING

1. In separate trials, rapidly double-click `Pause all`. Confirm only one batch is accepted and no timer gains duplicate Pause events.
2. On supplied frames, confirm the button renders disabled during the established 300 ms gate.
3. In the resulting paused-only session, do not require periodic re-enable animation. After a later normal interaction/frame and at least 300 ms, confirm the gate has reopened.

### OP-T5-5 — Gate independence — PENDING

1. Immediately after Pause all, exercise New timer, per-timer Resume/Stop/Info, and History Restore. Confirm they are blocked only by their own gates, not by Pause all.
2. Repeat in reverse using New timer, per-timer actions, and both History Restore gates separately; confirm none closes the Pause-all gate.
3. Confirm Pause all does not disable every per-timer button as a side effect.

### OP-T5-6 — Stable order, info drafts, responsive reachability — PENDING

1. Use a long mixed active list and open an Info window with unsaved name/comment edits.
2. Click Pause all. Confirm every active card retains its newest-first position, the Info window remains open with dirty drafts intact, and its state/event snapshot refreshes.
3. Narrow the window until the action row wraps. Scroll the long list and confirm both creation controls remain reachable outside it and the native window does not auto-resize.

### OP-T5-7 — Superseded Q1-A1 procedure — PENDING / TRACK UNDER OP-T5-9

The FULL R17–R24 amendment is explicitly planner-approved; Q1-A1 is historical. Do not run or approve a separate Q1-A1 result. Record the Pause-all and paused-only Stop evidence required by the former OP-T5-7 under OP-T5-9. Q1 remains OPEN until that evidence passes.

### OP-T5-8 — Regression and accessibility — PENDING

1. Tab to `Pause all` and activate it with Enter and Space in separate trials. Confirm standard focus/disabled behavior and the full visible/accessible name `Pause all`.
2. Recheck New timer creation, individual Pause/Resume/Stop, History Remove/Restore, stable ordering, exact `No active timers.` / `No stopped timers.` labels, and running-only ticking.

### OP-T5-9 — FULL accepted-change follow-up, Q1 closure, and idle behavior — PENDING

**Rule for every accepted-change case:** perform exactly the one stated acceptance click, release it, and leave mouse and keyboard idle. The required visual update must occur **without another interaction**. Setup actions before that click are allowed. Record the visual result, not merely persisted state.

1. **Carried Q1 case — paused-only Stop must remove the card:**
   - Create one timer and individually Pause it as setup; wait until its Paused card is visible and ensure it is the only active card.
   - Click that paused card's `Stop` exactly once, then remain idle.
   - **PASS only if the card disappears from Running automatically and `No active timers.` appears without another mouse/keyboard interaction.** After disappearance is established, a later History visit may verify the stopped record; that later visit is not part of the disappearance mechanism.
2. **RUNNING-only Pause all:** create several RUNNING timers with no paused active cards. Click `Pause all` once and remain idle. Every card must render Paused on the follow-up frame without another interaction.
3. **Individual Pause of the last RUNNING timer:** prepare a session with only one RUNNING timer (other active cards, if any, already Paused). Click that card's individual Pause once and remain idle. It must render Paused without another interaction.
4. **Stop of the last active timer:** prepare one active RUNNING timer and no other active cards. Click its `Stop` once and remain idle. **The stopped card must disappear from Running and `No active timers.` must appear without another interaction.** This is a second required card-disappearance case; persistence in History alone is insufficient.
5. **Empty-session Create:** start with no timers. Click `New timer` once and remain idle. The new card must appear without a second interaction.
6. **History Remove with no RUNNING timers:** prepare a stopped card and no RUNNING timers. In History, click its `Remove` once and remain idle. The card must disappear without another interaction.
7. **History Restore with no RUNNING timers:** click `Restore` to queue dialog opening. Dialog opening itself is an R20 exclusion and is not required to appear immediately. If the modal has not appeared, click once on a neutral non-button area of the main window to supply a frame; this interaction is permitted only for the excluded dialog-opening step, never to force an accepted list change to render. When the modal is visible, click `Yes` exactly once and then remain idle. The removed History card must reappear without another interaction. Do not classify the excluded dialog-opening behavior as an R18 failure.
8. **Idle/no-busy-loop check:** after each resulting paused/stopped/empty follow-up frame, remain idle and confirm there is no continuing self-requested repaint activity, flicker, or busy-loop. Record how this was observed. In a separate RUNNING case, confirm timers continue ticking at the established cadence.
9. **Q1 disposition:** record actual frame behavior and date evidence. OP-T5-9 passes only when every applicable accepted-change case, including both Stop-card-disappearance cases, behaves as required and no no-RUNNING idle loop occurs. If any required R18 case stays stale or an idle loop occurs, mark FAIL, keep Q1 OPEN, and make no validation-time patch. Only a full PASS permits the caller to close Q1 with dated OP-T5-9 evidence.

## 10. Verification boundary / not done

- No `src/` or documentation file was modified during this 4.5a verification.
- No commit, staging, branch operation, push, TODO completion, 4.5b adherence review, or 4.6 step was performed.
- No Windows executable was built or run and no operator item was marked passed.
- The only created artifact is this report. FIX-1 and the OP-T5-1..9 evidence remain for the caller's subsequent authorized steps.
