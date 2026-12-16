# Wave 4 Task 3 — Front-end Implementation Verification

- **Workflow step:** 4.5a only — verification/report; no implementation or commit
- **Date:** 2026-12-16
- **Task:** Task 3, Exit behavior setting (data + logic)
- **Normative spec:** `.kilo/plans/20261215-wave4-task3-exit-behavior-frontend-spec.md` (R1–R22, V1–V28, OP-T3-1..10)
- **Branch / verified HEAD:** `feat/wave4-persistence-recovery` / `b7bed47`
- **Comparison base:** `1ac85b9` (Task 2 completion)
- **Inspected implementation commits:** `e605094`, `a3aa50a`, `80ae77c`, `21d913b`, `b7bed47`
- **Evidence classes:** current source and read-only Git diffs; egui-free tests; current-HEAD Linux container gate. No Windows GUI/native-process validation was performed.

## 1. Overall verdict

**DEVIATED — one minor, non-functional R18/V22 source-rule correction is required before the implementation can be called specification-complete.**

- **Requirements:** 21 SATISFIED, 1 DEVIATED (R18), 0 NOT IMPLEMENTED.
- **Verification matrix:** 27 PASS, 1 FAIL (V22); V28 passes as a reporting requirement while all operator items remain PENDING.
- **Functional/static result:** no deviation was found in the four-option storage/decision logic, real Modal composition, close interception, RUNNING-only batches, rollback-and-continue drain reuse, post-drain Close ordering, two-site repaint discipline, or Task 2 clean-exit boundary.
- **Sole deviation:** `src/app/exit_behavior_tests.rs:21-25` introduces `assert_row_and_reconstruction(store, expected_text, expected)` with three parameters, violating the mandatory maximum of two parameters in `.kilo/rules/max-arguments-per-method.md`, incorporated by R18/V22.
- **Container gate:** PASS at current HEAD — exit code 0, `ALL CHECKS PASSED`, 302 tests passed.
- **Windows GUI/process acceptance:** NOT VERIFIED here. **OP-T3-1 through OP-T3-10 are all PENDING.** Container success is not evidence of native close delivery, dialog rendering/focus/keyboard behavior, process shutdown, or Windows persistence outcomes.

## 2. Current-HEAD container gate

`alpine-vm_vm_status` reported the VM running and SSH reachable. The required command was then run once, without host Cargo:

```text
docker compose -f /multi-time-counter/docker-compose.yml run --rm rust sh scripts/dev-checks.sh
```

| Check | Result | Log evidence |
|---|---|---|
| Command exit | **0** | Authoritative MCP command result |
| `fmt-check` | PASS, exit 0 | `logs/checks/dev-checks-20261216T155240Z.log:2` |
| Locked `check` | PASS, exit 0 | same log `:285` |
| Locked `test` | PASS, exit 0 | same log `:636` |
| Test count | **302 passed; 0 failed** | same log `:318`, `:622` |
| `clippy` | PASS, exit 0 | same log `:638` |
| Summary | **ALL CHECKS PASSED** | same log `:639` |

**Full log path:** `C:\repo\multi-time-counter\logs\checks\dev-checks-20261216T155240Z.log` (VM/project-relative path: `logs/checks/dev-checks-20261216T155240Z.log`).

The Task 3 test cases are visible passing in this log: Stop-all/stale-continuation `:319`, `:321`; exit debounce `:397-399`; exit store/directive `:414-417`, `:422-424`; exit dialog state `:418-421`, `:425`.

## 3. Requirement-by-requirement verification (R1–R22)

Verdict meanings: **SATISFIED** = static/automated evidence conforms; **DEVIATED** = an explicit spec rule is not met; **NOT IMPLEMENTED** = required implementation is absent. GUI-only portions remain subject to §7 even when their source composition is satisfied.

| ID | Verdict | Evidence and deviation details |
|---|---|---|
| **R1** | **SATISFIED** | `src/app/exit_behavior.rs:12-19` defines exactly `Close`, default `Notify`, `PauseAll`, `StopAll`; `:23-40` strictly parses/serializes only `close`, `notify`, `pause_all`, `stop_all`; `:56-62` defines exactly four directives. The module imports persistence only (`:6`), with no egui/clock/enabled flag. |
| **R2** | **SATISFIED** | `exit_behavior.rs:74-85` performs one construction `get`, retains a valid parsed value, and calls `save(default)` only when parsing returns `None`; `:88-98` provides cached reads and post-success cache update. Missing/malformed/cache/round-trip tests are at `exit_behavior_tests.rs:77-114` and pass in the gate log `:414-424`. Boot errors propagate through `src/main.rs:53-59`, `:70-86`. No SQL/schema/dependency file changed. |
| **R3** | **SATISFIED** | Required boot order and second settings connection are explicit at `src/main.rs:60-87` (geometry `:66-69`, exit `:70-73`, checkpoint `:74-77`). DTO field: `app_state_sources.rs:11-18`; private AppState ownership: `app_state.rs:34-55`; cached-only accessor: `app_state/exit_behavior.rs:8-12`; two-argument handoff before the move: `tempus_deck_app.rs:57-76`; only the store is re-exported: `app/mod.rs:30-32`, `:54`. |
| **R4** | **SATISFIED** | The sole pure matrix is `exit_behavior.rs:43-53`; all zero-RUNNING cases return `CloseDirectly`. The shell invokes it with in-memory `has_running_timers()` at `tempus_deck_app/exit.rs:35-50`, backed by `app_state.rs:108-112`. Complete 4×2 coverage is `exit_behavior_tests.rs:60-75` (gate log `:416`). No boot/tab/crash path invokes this directive. |
| **R5** | **SATISFIED** | `tempus_deck_app/exit.rs:19-32` guards with `allowed_to_close` and uses the exact `ctx.input(|input| input.viewport().close_requested())` expression; `:40` sends no command for direct close; `:56-65` sends one `CancelClose` in each intercepted family; `:104-110` sets authorization, clears the deferred flag, then sends one `Close`. Idempotent reopen is `exit_confirm_dialog_state.rs:17-24`. |
| **R6** | **SATISFIED** | `exit_confirm_dialog.rs:24-27` uses real `egui::Modal` with id `exit_confirm_close`; `:40-49` has exactly the two labels, token gap, and one `horizontal_wrapped` Close→Cancel row. No forbidden substitute/extra content exists. The sole added token is `style.rs:59-61`, `EXIT_CONFIRM_DIALOG_SPACING: f32 = 8.0`; all prior metrics remain unchanged. |
| **R7** | **SATISFIED** | Close follows allow → `add_enabled` → mark → one-shot grant at `exit_confirm_dialog.rs:52-60`; `show` returns that grant only (`:22-36`). The shell converts it to `close_after_drain` at `tempus_deck_app/exit.rs:87-97`, drains first at `tempus_deck_app.rs:147`, and sends Close only at `:162`. The renderer has no timer, repository, `on_exit`, or viewport-command access. |
| **R8** | **SATISFIED** | `exit_confirm_dialog.rs:28-35` gives a Close grant precedence over `should_close()` dismissal; button order is Close then Cancel (`:45-48`), and Cancel uses its own gate then `dismiss()` (`:63-72`). Escape/backdrop are delegated to `should_close()` with no separate key/hit handling. One-shot Cancel focus is `:66-68` plus `exit_confirm_dialog_state.rs:30-35`; reusable open/confirm/dismiss semantics are `:17-52`, tested at `exit_confirm_dialog_state_tests.rs:6-52`. Standard full-word egui buttons preserve accessible names and keyboard focusability; actual delivery is OP-T3-2/8 evidence. |
| **R9** | **SATISFIED** | Independent optional-instants are `debounce.rs:40-41`, initialized in both constructors at `:61-62` and `:77-78`; methods are `:156-176`, sharing the existing 300 ms predicate `:27-29`, `:178-180`. No new `DebounceAction` or sentinel exists (`:18-24`). Exact 299/300 and bidirectional cross-independence tests are `debounce_exit_tests.rs:34-82` (gate log `:397-399`). Automatic close methods `tempus_deck_app/exit.rs:42-49`, `:63-83` mark no gate. |
| **R10** | **SATISFIED** | Pause interception is `tempus_deck_app/exit.rs:42-45`; cancel/flag is `:63-66`; request-time ids and existing `TabAction::Apply` queueing are `:73-82`. Only `running_timers()` is copied. Its order is ascending persisted id through `app_state.rs:67-69` and `persistence/statements.rs:16-17`. Each action retains the ordinary per-action timestamp/persistence/reload path at `action_drain.rs:66-75`. No new TabAction/bulk path/debounce mark was added. |
| **R11** | **SATISFIED** | Stop interception uses the identical sequence with `TimerAction::Stop` at `tempus_deck_app/exit.rs:46-49`, `:63-83`. Mixed-state coverage proving only RUNNING ids stop and pre-Paused/pre-Stopped events remain unchanged is `action_drain_exit_tests.rs:9-56`; it passes at gate log `:319`. |
| **R12** | **SATISFIED** | Queue-order, non-short-circuit OR accumulation is `action_drain.rs:30-47`; per-Apply outcome, defensive reload, info sync, and accepted classification are `:66-75`, `:140-167`. Duplicate/stale Stop continuation is proven by `action_drain_exit_tests.rs:58-99` (gate log `:321`). The already-authorized deferred Close remains after the exhausted drain at `tempus_deck_app.rs:147-162`; no batch rollback, retry, or new error UI was introduced. |
| **R13** | **SATISFIED** | Exact frame order is visible at `tempus_deck_app.rs:119-163`: sizing/capture `:120-121`; action vector/interception `:122-123`; one display now `:124`; tabs/info/History/crash/exit `:125-146`; single drain `:147`; checkpoint `:148`; immediate repaint `:151-153`; RUNNING cadence `:159-161`; deferred Close `:162`. Actual `on_exit` remains separate at `:167-174` and is never manually called. |
| **R14** | **SATISFIED** | `tempus_deck_app.rs:167-174` clears first then conditionally writes cached geometry; `tempus_deck_app/recovery.rs:44-49` remains the sole production clear delegate. Repository-wide search found no second production clear in close/dialog/store code. Post-drain scheduling stays at `tempus_deck_app.rs:148`, with only the crash-prompt skip at `recovery.rs:35-41`. Geometry capture remains at `tempus_deck_app.rs:121`; cancellation never sets the deferred Close flag. |
| **R15** | **SATISFIED** | Repository-wide repaint search finds exactly the two existing sites, `tempus_deck_app.rs:152` and `:160`, in the required order. New close/dialog/store files contain no repaint, wall-clock, timer/thread/sleep, or per-frame DB access. `tempus_deck_app/exit.rs:24-31`, `:87-90`, `:104-110` is O(1) on ordinary frames; id allocation exists only in intercepted automatic `queue_running_batch` (`:73-82`). Modal content is fixed O(1). |
| **R16** | **SATISFIED** | Exit Modal is last after History and crash (`tempus_deck_app.rs:143-147`) and before the drain; cancellation changes only exit-dialog state. `exit_confirm_dialog.rs:45` uses wrapping layout and no sizing/navigation/info-session APIs. `src/app/tabs.rs` is unchanged from the base and still renders `Settings (implemented in Wave 5).` at `:193`. No forced-kill/logoff hook or native resize was added. |
| **R17** | **SATISFIED** | Fatal boot storage policy is retained by `main.rs:53-59`, `:60-87`; noncanonical text follows repair rather than error at `exit_behavior.rs:75-84`. Close-time errors use only `action_drain.rs:66-75`, `:140-145`. Existing checkpoint/geometry stderr paths remain `recovery.rs:46-49` and `tempus_deck_app.rs:169-172`. No network/loading/formatter/new dialog error content exists. |
| **R18** | **DEVIATED** | Ownership, module extraction, privacy, two-argument constructor, caps, and frozen files conform: largest touched source is `app_state.rs` at 197 lines; `action_drain.rs` 189; `debounce.rs` 193; `tempus_deck_app.rs` 175; all new files are shorter; new/changed function bodies are ≤50 lines. Base diffs for `debounce_tests.rs`, `debounce_crash_recovery_tests.rs`, and `action_drain_pause_all_tests.rs` are empty. **Deviation:** new helper `exit_behavior_tests.rs:21-25` has three parameters, exceeding the mandatory two-parameter maximum. See Q-T3-01. |
| **R19** | **SATISFIED** | All seven named scenarios exist: `exit_behavior_tests.rs:35-42`, `:44-58`, `:60-75`, `:77-82`, `:84-91`, `:93-100`, `:102-114`. They use real in-memory SQLite (`:6`, `:10-12`), cover strict codec, full matrix, default repair, all-option save/reconstruction and cached isolation, and all pass at gate log `:414-424`. The three-parameter helper is a separate R18 style deviation, not missing scenario coverage. |
| **R20** | **SATISFIED** | Five dialog-state scenarios: `exit_confirm_dialog_state_tests.rs:6-52`; two 300 ms boundaries plus full independence: `debounce_exit_tests.rs:34-82`; Stop-all and stale continuation: `action_drain_exit_tests.rs:9-99`. All pass in the current gate. Existing Pause-all/repaint/checkpoint/History and other regression tests also pass within the 302-test result; renderer files remain untested by design. |
| **R21** | **SATISFIED** | Required VM-first container command was run at HEAD `b7bed47`: exit 0; fmt/check/test/clippy all PASS; `ALL CHECKS PASSED`; 302 tests. See §2 and `logs/checks/dev-checks-20261216T155240Z.log:1-2`, `:285`, `:622`, `:636-639`. No host Cargo was used. This is not GUI evidence. |
| **R22** | **SATISFIED** | Final mechanism is documented in `.agent/project-info/architecture.md:212-226`, `:266-282`, `:359-363`; exact Modal/protocol/order and test placement in `docs/egui-ui-conventions.md:728-799`; every new module/test and changed responsibility in `.agent/project-structure.md:7-23`, `:49-65`. No Settings controls, portable file, dependency, second checkpoint clear, bulk transition, TODO edit, or out-of-scope Task 1/2/4 production work appears in the Task 3 diff. Commit `21d913b` is test-fixture deduplication only; existing scenarios and production behavior remain intact. |

## 4. Verification matrix (V1–V28)

| ID | Verdict | Evidence |
|---|---|---|
| **V1** | **PASS** | Exact private egui-free enum/codec/default/directive: `exit_behavior.rs:6-62`; R1. |
| **V2** | **PASS** | One boot get, valid-row precedence, missing/malformed canonical repair, fatal storage propagation: `exit_behavior.rs:74-98`; `main.rs:70-86`; R2. |
| **V3** | **PASS** | Save/reconstruction/cache/missing/malformed scenarios pass: `exit_behavior_tests.rs:77-114`; gate log `:414-424`; no frame/close setting DB access. |
| **V4** | **PASS** | Second connection and pinned boot chain, private AppState store, cached two-argument handoff: `main.rs:60-87`; `app_state.rs:34-55`; `tempus_deck_app.rs:57-76`. |
| **V5** | **PASS** | Pure 4×2 matrix and test: `exit_behavior.rs:43-53`; `exit_behavior_tests.rs:60-75`; gate log `:416`. |
| **V6** | **PASS** | Exact close request/CancelClose/authorized Close and idempotent prompt: `tempus_deck_app/exit.rs:19-65`, `:104-110`; `exit_confirm_dialog_state.rs:17-24`. Native delivery remains OP evidence. |
| **V7** | **PASS** | Real default Modal id/content/order, no substitute/extras: `exit_confirm_dialog.rs:24-49`. |
| **V8** | **PASS** | Sole spacing addition `style.rs:59-61`; no prior style/sizing/theme/navigation edits. |
| **V9** | **PASS** | Close mark/grant/deferred flag, no renderer command or timer mutation: `exit_confirm_dialog.rs:52-60`; `tempus_deck_app/exit.rs:87-97`; `tempus_deck_app.rs:147-162`. |
| **V10** | **PASS** | Close/dismissal/focus/reopen implementation and five state tests: `exit_confirm_dialog.rs:28-35`, `:63-72`; `exit_confirm_dialog_state_tests.rs:6-52`; gate log `:418-421`, `:425`. Real keyboard/focus behavior remains OP-T3-2/8. |
| **V11** | **PASS** | Independent global 300 ms gates and passing boundary/cross-independence tests: `debounce.rs:40-41`, `:156-180`; `debounce_exit_tests.rs:34-82`; automatic path marks none. |
| **V12** | **PASS** | RUNNING-only ascending-id Apply(Pause), deferred automatic Close: `tempus_deck_app/exit.rs:42-45`, `:63-83`; `persistence/statements.rs:16-17`; `tempus_deck_app.rs:147-162`. |
| **V13** | **PASS** | RUNNING-only Apply(Stop), untouched Paused/Stopped events and passing integration test: `tempus_deck_app/exit.rs:46-49`, `:73-82`; `action_drain_exit_tests.rs:9-56`; gate log `:319`. |
| **V14** | **PASS** | Existing rollback/reload/continue/OR path plus passing stale test; deferred Close still follows: `action_drain.rs:30-47`, `:66-75`, `:140-167`; `action_drain_exit_tests.rs:58-99`; gate log `:321`. |
| **V15** | **PASS** | Exact update order and sole post-drain Close, no manual `on_exit`: `tempus_deck_app.rs:119-174`; `tempus_deck_app/exit.rs:104-110`. |
| **V16** | **PASS** | Unchanged on-exit clear-before-geometry and sole production clear: `tempus_deck_app.rs:167-174`; `recovery.rs:44-49`; cancellation sets no close flag. Native process proof is OP-T3-9. |
| **V17** | **PASS** | Applies drain before clean-exit writes; no-RUNNING scheduling and crash skip preserved: `tempus_deck_app.rs:147-162`; `recovery.rs:35-41`. No forced-termination hook was added. |
| **V18** | **PASS** | Exactly two repaint sites (`tempus_deck_app.rs:152`, `:160`), no new close/dialog/store repaint/clock/thread/busy-loop/ordinary id allocation; R15. |
| **V19** | **PASS** | Boot-only setting DB plus existing timer/exit paths; exact existing error policy and no network/loading/new formatter/error UI: `exit_behavior.rs:74-98`; `action_drain.rs:66-75`; `recovery.rs:46-49`. |
| **V20** | **PASS** | Exit Modal last/topmost, wrapping row, no tab/info/session/resize/forced-kill changes: `tempus_deck_app.rs:143-147`; `exit_confirm_dialog.rs:40-49`; unchanged `tabs.rs`. Visual/modal regression proof remains OP-T3-8/10. |
| **V21** | **PASS** | Private ownership/module boundaries and sole boot re-export match contracts: `app_state.rs:34-55`; `app_state/exit_behavior.rs:8-12`; `tempus_deck_app.rs:39-54`; `app/mod.rs:30-32`, `:54`. |
| **V22** | **FAIL** | Caps/depth/privacy/frozen-file checks otherwise pass, but new `exit_behavior_tests.rs:21-25` violates the two-parameter maximum. Pre-existing three-parameter Pause-all fixture transition helpers were not introduced or redesigned by Task 3; the failure here is specifically the newly introduced exit-store helper. Fix Q-T3-01 required. |
| **V23** | **PASS** | Seven required real-SQLite enum/directive/store scenarios exist and pass: `exit_behavior_tests.rs:35-114`; gate log `:414-424`. |
| **V24** | **PASS** | Five dialog-state + three debounce + two drain scenarios exist and pass; renderers remain thin/untested by design: gate log `:319`, `:321`, `:397-399`, `:418-421`, `:425`. |
| **V25** | **PASS** | Full regression result is 302/302 (`dev-checks-20261216T155240Z.log:622`). Frozen debounce and Pause-all test diffs are empty; fixture changes preserve the existing suites and separate in-memory settings connections (`app_state_test_helpers.rs:24-50`). |
| **V26** | **PASS** | Current-HEAD VM/container gate exit 0 and all checks green; no host Cargo. §2. |
| **V27** | **PASS** | Architecture/conventions/structure carry the implemented final flow and module map; no Wave 5 UI or out-of-scope production work. R22 evidence. |
| **V28** | **PASS** | §7 carries OP-T3-1..10 explicitly as PENDING and this report makes no Windows GUI/process inference from container output. |

## 5. Front-end quality register

| Area | Status | Evidence / consequence |
|---|---|---|
| Dialog rendering and stacking | **STATIC PASS / GUI PENDING** | Real default Modal, exact labels/order, last Modal placement: `exit_confirm_dialog.rs:24-49`; `tempus_deck_app.rs:143-147`. Visual centering/backdrop/clipping require OP-T3-1/8/10. |
| Focus, keyboard, accessible names | **STATIC PASS / GUI PENDING** | One-shot Cancel focus and standard full-word buttons: `exit_confirm_dialog.rs:63-72`; state tests pass. Actual focus, Tab, Enter/Space, Escape and backdrop behavior require OP-T3-2/8. |
| Debounce correctness | **PASS** | Independent 300 ms gates and full automated cross-independence: `debounce.rs:156-180`; `debounce_exit_tests.rs:34-82`. |
| Style tokens / responsive composition | **STATIC PASS / GUI PENDING** | Only `EXIT_CONFIRM_DIALOG_SPACING = 8.0`; existing tokens frozen; wrapping row and no fixed dimensions: `style.rs:59-61`; `exit_confirm_dialog.rs:40-49`. Narrow-window visual proof is OP-T3-8. |
| Native close interception / CancelClose | **STATIC PASS / NATIVE PENDING** | Direct path sends no command; each intercepted request sends one CancelClose; authorized Close cannot be recancelled: `tempus_deck_app/exit.rs:19-65`, `:104-110`. OP-T3-1..6/9 must prove real native behavior. |
| Post-drain deferred Close | **STATIC PASS / NATIVE PENDING** | Drain, checkpoint scheduling, both repaint sites, then one Close: `tempus_deck_app.rs:147-162`. No second user request is coded. |
| Task 2 clean-exit boundary | **STATIC PASS / PROCESS PENDING** | Sole `on_exit` checkpoint clear precedes geometry; no new clear/write: `tempus_deck_app.rs:167-174`; `recovery.rs:44-49`. OP-T3-9 supplies DB/process proof. |
| **Q-T3-01 — new helper arity** | **FAIL — fix required** | `exit_behavior_tests.rs:21-25` introduces a three-parameter helper, contrary to R18/V22 and `.kilo/rules/max-arguments-per-method.md`. No runtime behavior is affected. |

## 6. Required fix steps (caller routes; not implemented here)

Only **Q-T3-01** requires a code correction.

1. In `src/app/exit_behavior_tests.rs:21-33`, reduce `assert_row_and_reconstruction` to at most two parameters by grouping `expected_text` and `expected` into one expectation tuple/parameter object. A minimal local approach is `(ExitBehavior, &str)` as the second argument, destructured inside the helper.
2. Update its four call sites at current lines `81`, `90`, `98`, and `113` to pass that single expectation value; in the all-option loop pass `(behavior, text)`. Preserve every real-SQLite assertion, all seven test scenarios, production code, and fixture behavior. Do not use the fix to redesign unrelated pre-existing Pause-all helpers.
3. Run `cargo fmt` only if needed inside the approved container workflow, then re-run the required gate through `alpine-vm_vm_status` followed by `docker compose -f /multi-time-counter/docker-compose.yml run --rm rust sh scripts/dev-checks.sh`. Require exit 0 and `ALL CHECKS PASSED`; host Cargo remains prohibited.
4. Re-check R18/V22 and record the new gate log. No additional functional fix is indicated by this verification.

## 7. Windows operator checklist — ALL PENDING

**Evidence rule:** these items were not executed in this Linux container verification. Back up the Windows operator database, use the Task 3 Windows executable, and record actual dialog/process/timer/checkpoint/geometry results. Useful SQL remains `SELECT key, value FROM settings WHERE key = 'exit.behavior';` and `SELECT COUNT(*) FROM checkpoint WHERE id = 1;`. Do not infer any PASS from source inspection or the green container gate.

- [ ] **OP-T3-1 — PENDING:** Missing-row materialization produces exactly `notify`; one native Close with a RUNNING timer shows one centered input-blocking Modal with exact content and no extras/auto-resize; Close exits without another request or lifecycle event; reopen recomputes RUNNING elapsed and shows no crash prompt.
- [ ] **OP-T3-2 — PENDING:** Cancel, Escape, and backdrop each dismiss only the Modal, preserve app/session/timer state, and allow a fresh later prompt; initial Cancel focus, Tab, Enter/Space and keyboard Close work; cancelled close performs no clean-exit checkpoint clear or geometry write.
- [ ] **OP-T3-3 — PENDING:** Persisted `close` with mixed RUNNING/Paused timers exits directly once with no Modal/actions/events; reopen preserves states, includes closed-gap RUNNING elapsed, and shows no crash prompt.
- [ ] **OP-T3-4 — PENDING:** Persisted `pause_all` automatically pauses exactly the request-time RUNNING timers on one Close; pre-Paused/Stopped rows gain nothing; ordering remains stable, no second request/Modal/crash prompt appears, and checkpoint count is zero.
- [ ] **OP-T3-5 — PENDING:** Persisted `stop_all` automatically stops exactly RUNNING timers on one Close; pre-Paused remains Paused and old History is unchanged; History ordering remains correct, no crash prompt appears, and checkpoint is clear.
- [ ] **OP-T3-6 — PENDING:** Empty, Paused-only, and stopped-only sessions close directly for every option (or the documented representative full matrix); `notify` does not prompt, `stop_all` does not stop Paused timers, and no state/event changes occur.
- [ ] **OP-T3-7 — PENDING:** Noncanonical `Notify` boots as Notify and repairs storage to exact `notify`; an external live DB edit does not change the current process's cached behavior, while relaunch applies the newly persisted valid value; restore `notify` afterward.
- [ ] **OP-T3-8 — PENDING:** Rapid Close/Cancel input consumes only one choice per opening with no stacked Modal/duplicate events; independent 300 ms gates and all existing gates behave independently; narrow widths preserve readable labels and unclipped wrapping without auto-resize; background input stays blocked.
- [ ] **OP-T3-9 — PENDING:** For direct, confirmed Notify, Pause-all, and Stop-all clean closes with a checkpoint and changed geometry, checkpoint count becomes zero and latest geometry restores; automatic transition commits are visible after reopen; no accepted clean close produces crash recovery; cancelled Notify makes no such writes.
- [ ] **OP-T3-10 — PENDING:** Ordinary lifecycle/create/tick/Pause-all/History/crash/info/ordering/geometry regressions pass; exit confirmation stacks above History and crash prompts and Cancel returns to them intact; Settings remains the Wave 5 placeholder and no portable settings file is introduced.

## 8. Completion boundary

This report completes **4.5a only**. No source file, TODO status, implementation plan, or commit was changed. The caller must route Q-T3-01 for correction and retain OP-T3-1..10 as pending Windows operator work; no 4.5b, 4.6, merge, push, or implementation step was performed.

## 9. Dated re-verification after Q-T3-01 fix — 2026-12-16

This section preserves and supersedes only the original R18/V22/Q-T3-01 verdicts and the overall verdict above. Re-verification was limited to the requested fix; no broader requirement or Windows operator item was re-executed.

- **Branch / verified HEAD:** `feat/wave4-persistence-recovery` / `35367c8` (`test(app): enforce two-parameter helper arity in exit behavior tests`), directly after original verified HEAD `b7bed47`.
- **Commit scope:** `git show 35367c8 -- src/app/exit_behavior_tests.rs` shows only the helper-arity correction and its call-site updates. Unscoped `git diff --name-status 35367c8^ 35367c8` lists only `M src/app/exit_behavior_tests.rs`; no production, fixture, frozen-test, dependency, or documentation file changed.

### 9.1 Updated overall verdict

**PASS — SPECIFICATION-COMPLETE.** Q-T3-01 is resolved: **R18 is now SATISFIED** and **V22 now PASSES**. Carrying forward the original unchanged verdicts gives **22/22 requirements SATISFIED** and **28/28 verification rows PASS** at the static/automated level. This is not Windows GUI/native-process acceptance: **OP-T3-1 through OP-T3-10 all remain PENDING**, exactly as listed in §7, and container success is not evidence for those items.

### 9.2 Focused verdicts and current file:line evidence

| Item | New verdict | Evidence |
|---|---|---|
| **R18 — privacy, limits, and implementation boundaries** | **SATISFIED** | `src/app/exit_behavior_tests.rs:21` now declares exactly two parameters: `store` and the expectation tuple `(ExitBehavior, &str)`; `:22` destructures that tuple locally. The persisted-row assertion remains at `:24-27`, reconstruction at `:28`, and reconstructed-behavior assertion at `:29`. All four call sites pass one expectation tuple at `:78`, `:87`, `:95`, and `:110`. The file is 111 lines and every helper/test body remains ≤50 lines with compliant depth/privacy. Because the fix commit touches no other file, the original R18 ownership, module extraction, two-argument constructor, other file caps, and frozen-file verdicts remain valid. No cap workaround or unrelated refactor was introduced. |
| **All R18/R19 scenarios preserved by the fix** | **PASS** | The same seven named scenarios remain at `exit_behavior_tests.rs:32-111`: default/codec `:33-39`, noncanonical rejection `:42-55`, full directive matrix `:58-72`, missing-row repair/reconstruction `:75-79`, malformed-row repair `:82-88`, every-option save/reconstruction `:91-97`, and cached-read isolation `:100-111`. Real in-memory SQLite remains at `:6`, `:10-12`; the four canonical behavior/text pairs remain at `:14-19`. The fix changes only how expected values are passed, not any scenario or assertion. |
| **V22 — source/test quality rules and scope** | **PASS** | The sole former failure is removed by the two-parameter helper at `exit_behavior_tests.rs:21-30`; all four call sites are updated without behavior changes (`:78`, `:87`, `:95`, `:110`). The one-file commit scope preserves every other previously passing V22 check, and the fix gate passes formatting, compilation, all 302 tests, and clippy (§9.3). No fixture behavior change or unrelated refactor appears in the patch. |
| **Q-T3-01 — new helper arity** | **RESOLVED** | The exact §6 remedy was applied: expected text and expected behavior are grouped into `(ExitBehavior, &str)`, destructured inside the helper, and supplied as one argument at every call site. No further Q-T3-01 correction is required. |

### 9.3 Fix-commit gate citation

The fix-step result reported the authoritative container command exit code **0**. Its persisted log is `logs/checks/dev-checks-20261216T155855Z.log` (host path `C:\repo\multi-time-counter\logs\checks\dev-checks-20261216T155855Z.log`):

| Check | Result | New log evidence |
|---|---|---|
| `fmt-check` | PASS, exit 0 | `dev-checks-20261216T155855Z.log:2` |
| Locked `check` | PASS, exit 0 | same log `:285` |
| Locked `test` | PASS, exit 0 | same log `:637` |
| Test count | **302 passed; 0 failed** | same log `:319`, `:623` |
| `clippy` | PASS, exit 0 | same log `:639` |
| Summary | **ALL CHECKS PASSED** | same log `:640` |

The seven exit-behavior scenarios pass in the new log at `:415-418`, `:421`, `:423`, and `:426`; the two exit-drain scenarios pass at `:321-322`, the three exit-debounce scenarios at `:398-400`, and the five exit-dialog-state scenarios at `:419-420`, `:422`, and `:424-425`.

### 9.4 Re-verification boundary

Only this existing report was updated. No source file, TODO status, implementation plan, project-context file, or commit was changed; no new gate was run and no 4.5b, 4.6, merge, push, implementation, or Windows operator step was performed.
