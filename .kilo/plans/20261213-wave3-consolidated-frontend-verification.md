# Wave 3 Timer Lifecycle UI Consolidated Front-end Verification Report (4.5a — Tasks 1–4)

Contents: [Report header](#1-report-header) · [Final V36–V101 verdicts](#2-final-v36v101-verdicts) · [Per-task and post-fix summary](#3-per-task-and-post-fix-summary) · [Source and documentation audit](#4-source-and-documentation-audit) · [Issues register](#5-issues-register) · [Operator checklist](#6-consolidated-windows-operator-checklist) · [Disposition](#7-final-disposition)

## 1. Report header

- **Baseline:** `.kilo/plans/20261213-wave3-consolidated-frontend-spec.md` (R0–R29, V36–V101, OP-1–OP-11), including its canonical R19 sizing amendment and accepted cross-spec dispositions.
- **Method:** consolidated the three per-task 4.5a reports and three 4.5b adherence reports; re-verified the post-report fixes statically against the current tree. No Windows GUI or Windows cross-build was run.
- **Reviewed HEAD:** `b454f8e` on `feat/wave3-timer-lifecycle-ui`. `git diff --name-status 61af13c..HEAD -- src Cargo.toml Cargo.lock scripts/dev-checks.sh` produced no output, so the reviewed source/dependency/harness state is identical to Task 4's reviewed source state; later commits are documentation-only.
- **Source reports:** `.kilo/plans/20261213-wave3-task1-frontend-verification.md`, `20261213-wave3-tasks23-frontend-verification.md`, `20261213-wave3-task4-frontend-verification.md`.
- **Adherence reports:** `.kilo/plans/20261213-wave3-task1-adherence.md`, `20261213-wave3-tasks23-adherence.md`, `20261213-wave3-task4-adherence.md`.
- **Status semantics:** `PASS` means all non-operator evidence is compliant; `PENDING-OPERATOR` means the available static/unit/container evidence passes but Windows runtime, accessibility, cross-build, or restart evidence is still required. Pending operator evidence is not a failure and is never inferred from static evidence.

| PASS | FAIL | PENDING-OPERATOR | Total |
|---:|---:|---:|---:|
| 31 | 0 | 35 | 66 |

### Fresh container gate

Alpine `vm_status` was called first and reported `running | sshReachable: true`. The prescribed command was then run exactly:

```sh
docker compose -f /multi-time-counter/docker-compose.yml run --rm rust sh scripts/dev-checks.sh
```

| Evidence | Fresh result |
|---|---|
| Timestamp / log | `2026-12-13T19:56:44Z`; `logs/checks/dev-checks-20261213T195644Z.log` |
| Harness | **exit code 0; `ALL CHECKS PASSED`** (log line 548) |
| `cargo fmt --check` | PASS, exit 0 (log line 2) |
| `cargo check --locked` | PASS, exit 0 (log line 285) |
| `cargo test --locked` | PASS, exit 0; **211 passed, 0 failed** (log lines 531 and 545) |
| `cargo clippy --locked -- -D warnings` | PASS, exit 0 (log line 547) |
| Test warnings | Three non-fatal FE-Q2 warnings remain (log lines 286–314); see §5 |

This fresh gate supersedes the historical per-task gate results for V54, V83, and V96 container evidence. It does not satisfy their Windows runtime portions.

## 2. Final V36–V101 verdicts

File:line references were checked at the reviewed HEAD. Every requirement from V36 through V101 appears exactly once.

### 2.1 Task 1 — initial-time/backdating input (V36–V55)

| ID | Item | Final status | Consolidated evidence | Manual check |
|---|---|---|---|---|
| V36 | Placement/default | PENDING-OPERATOR | Running heading → creation controls → card `ScrollArea` at `src/app/tabs.rs:92-98`; input → 8 pt gap → New timer at `:103-122`; zero default at `src/app/initial_time_draft.rs:11-21`; no creation controls on History/Settings (`tabs.rs:144-158`) | OP-2 |
| V37 | Independent editing | PENDING-OPERATOR | Three distinct segment fields and pinned `DragValue` chain at `src/app/initial_time_input.rs:35-88`; typing/drag/keyboard/commit/Escape behavior requires Windows | OP-3 |
| V38 | Ranges | PENDING-OPERATOR | HH `0..=u32::MAX`, MM/SS `0..=59` at `initial_time_input.rs:13-18,45-72`; formatting retains hours above 99 at `initial_time_draft.rs:46-49,132-136` | OP-3 |
| V39 | Invalid/empty input | PENDING-OPERATOR | Trimmed `u32` parser returns `None` on invalid input (`initial_time_draft.rs:40-44`); deferred commit and custom parser at `initial_time_input.rs:80-88`; unit rejection/overflow cases at `initial_time_draft.rs:94-123` | OP-3 |
| V40 | Deferred copied action | PASS | `CreateTimer { initial_segments }` at `src/app/tabs.rs:37-42`; accepted click marks then queues a copied value at `:114-121`; sole post-render drain at `src/app/tempus_deck_app.rs:130-131` | — |
| V41 | Existing request/domain construction | PASS | Sole creation path validates `InitialOffset`, preserves `None` name/comment/rate and boot timezone, then saves/reloads at `src/app/app_state.rs:99-120` | — |
| V42 | Backdated persisted timestamps/event | PASS | Persisted 01:02:03 backdating, elapsed, one Started event, timezone, and MM/SS=60 rejection tests at `src/app/app_state_backdating_tests.rs:10-88`; included in fresh 211-test gate | — |
| V43 | Visible creation feedback | PENDING-OPERATOR | Card elapsed/Started rendering at `src/app/timer_card.rs:56-80`; newest-first persisted-id ordering at `src/app/app_state.rs:53-79`; V42 supplies value evidence | OP-4 |
| V44 | Successful reset/no offset reuse | PENDING-OPERATOR | Copied action payload plus reset only after full create/save/reload `Ok` at `src/app/action_drain.rs:45-55`; default/reset helpers tested | OP-4 |
| V45 | Draft preservation boundaries | PENDING-OPERATOR | Only successful Create resets (`action_drain.rs:48-55`); tab selection has no reset/storage work (`tabs.rs:71-90`); draft is shell-owned and constructed afresh (`tempus_deck_app.rs:37-46`) | OP-4 |
| V46 | Combined creation gate | PENDING-OPERATOR | One `allow_creation()` value feeds all three editors and New timer (`tabs.rs:103-121`; `initial_time_input.rs:78-88`); mark precedes queue; boundary/independence tests pass | OP-10 |
| V47 | Frame/DB/clock discipline | PASS | Update order and sole running-only 250 ms repaint at `tempus_deck_app.rs:108-137`; Create/Apply-only drain clocks at `action_drain.rs:48-67`; DB merge/sort only in `app_state.rs:53-62`; malformed V47 wording is repaired and Q1 receives no ad hoc fix | — |
| V48 | Visual hierarchy | PENDING-OPERATOR | Existing typography/card hierarchy retained (`style.rs:20-49`; `timer_card.rs:35-80`); creation renderer adds no card frame, custom color, icon, or inline text size | OP-2 |
| V49 | Responsive launch sizing | PENDING-OPERATOR | +40 pt before floor/cap at `src/app/window_sizing.rs:18-33`; final R19 expectations 320/392/612/832/1272/22172 plus cap cases all tested at `window_sizing_tests.rs:3-45`; one-shot fit at `tempus_deck_app.rs:49-75` | OP-2 |
| V50 | Accessible labels/navigation | PENDING-OPERATOR | Every HH/MM/SS label is linked with `labelled_by` (`initial_time_input.rs:78-88`); full-word controls, logical order, default focus/disabled visuals, no custom key handler | OP-10 |
| V51 | Pure draft/helper tests | PASS | Default/reset/copy/format/parse/range/overflow tests at `initial_time_draft.rs:51-136`; all pass; module remains egui-free. FE-Q2 warnings are non-blocking | — |
| V52 | Backdating AppState test placement | PASS | `#[path]` declaration at `src/app/app_state.rs:168-170`; three backdating/rejection tests at `app_state_backdating_tests.rs:10-88`; shared test-only fixtures preserve existing assertions | — |
| V53 | Persistence after reopen | PENDING-OPERATOR | Immediate save/reload and persisted backdated values are unit-proven; exact Started ISO, continuing elapsed, zero draft, and newest-first order after real restart remain operator-only | OP-4 |
| V54 | Regression/container gate | PENDING-OPERATOR | Original fmt failure resolved by `4fc2c6c`; fresh gate is exit 0, `ALL CHECKS PASSED`, 211/211. Windows cross-build and regression/restart evidence remain separate | OP-1, OP-11 |
| V55 | Scope/50% restriction guard | PASS | Task 1 adherence ACCEPT; scoped changes are creation path/tests/docs only, with accepted fixture extraction. No dependency/schema/domain redesign, info-window expansion, persisted draft, or Q1 repair | — |

### 2.2 Tasks 2+3 — info window and visibility/editability (V56–V84)

| ID | Item | Final status | Consolidated evidence | Manual check |
|---|---|---|---|---|
| V56 | Window realization | PENDING-OPERATOR | **FE-01 resolved:** stable in-app `egui::Window`, scroll/resize/default size at `src/app/info_window.rs:83-96`; normal-open now returns `!titlebar_open` at `:97`, with close predicate `:100-102`; no second native viewport | OP-5 |
| V57 | Info action on every card | PENDING-OPERATOR | Exact Running Pause/Stop/Info, Paused Resume/Stop/Info, Stopped Info ordering at `src/app/timer_card.rs:83-96`; OpenInfo allow → enabled → mark → queue at `:112-119` | OP-5 |
| V58 | Existing visibility preserved | PENDING-OPERATOR | Name plus Started always render; Stopped additionally renders Stopped with `-` fallback (`timer_card.rs:48-80`); existing card hierarchy and stable lists remain | OP-5 |
| V59 | Core details | PENDING-OPERATOR | Editable Name/Comment at `info_window.rs:115-126`; readonly Started/captured Timezone/rate/cost and stopped-only Stopped at `info_window_details.rs:36-64,86-94`; fixed UTC ISO text | OP-5 |
| V60 | Complete pause/resume history | PENDING-OPERATOR | All and only Paused/Resumed in source order at `info_window_state.rs:168-176`; no truncation/reorder and exact empty text at `info_window_details.rs:66-82`; derived tests pass | OP-7, OP-9 |
| V61 | Rate/cost contract | PENDING-OPERATOR | Optional rate and counted-seconds/3600 derivation at `info_window_state.rs:179-191`; two-decimal rows, no-rate absence, and `Cost: unavailable` at `info_window_details.rs:14-16,46-63`; derived tests pass | OP-8 |
| V62 | Editability and History rule | PENDING-OPERATOR | Name/Comment editors are not state-disabled; only Save is gated (`info_window.rs:115-166`); History reuses stopped cards with Info only and no inline editors (`tabs.rs:144-152`; `timer_card.rs:83-96`) | OP-6 |
| V63 | Explicit draft/save semantics | PENDING-OPERATOR | Draft-only editors, dirty+gate Save, copied click-time update, and local Close at `info_window.rs:115-166`; deferred Save at `action_drain.rs:78-96`; domain normalization covered in every state | OP-6 |
| V64 | Successful persistence/reconciliation | PENDING-OPERATOR | Successful `update_details` reloads once (`app_state.rs:145-153`); drain syncs then canonicalizes saved drafts (`action_drain.rs:84-95`; `info_window_state.rs:83-92`); persistence tests pass | OP-6 |
| V65 | Save error surface | PASS | Full error recording, one defensive reload, snapshot sync without draft/error loss, and success-only clearing at `action_drain.rs:78-103`; inline row at `info_window.rs:168-174`; session tests pass | — |
| V66 | Multiplicity/idempotence | PENDING-OPERATOR | **FE-01 resolved:** BTreeMap one-session-per-id and idempotent `entry/or_insert_with` at `info_window_state.rs:15-20,33-58`; unknown-id in-memory no-op at `action_drain.rs:69-76`; normal windows are no longer removed after one frame | OP-7 |
| V67 | Lifecycle while open | PENDING-OPERATOR | **FE-01/FE-03 resolved:** Apply reload/sync at `action_drain.rs:57-67,106-126`; active ∪ stopped prevents Running→History absence; real pause/resume/stop dirty-draft/error/session tests at `info_window_lifecycle_tests.rs:46-76`, fresh log lines 368–370 | OP-7 |
| V68 | Debounce keys | PENDING-OPERATOR | `(timer_id, DebounceAction)` Transition/OpenInfo/SaveDetails keys plus separate creation storage; 299/300 ms and cross-key tests all pass in the fresh gate | OP-10 |
| V69 | Deferred action contract | PASS | OpenInfo and copied SaveTimerDetails variants at `tabs.rs:35-57`; exhaustive queue-order drain at `action_drain.rs:22-43`; renderers contain no repository/domain mutation or Save clock call | — |
| V70 | Persistence boundary | PASS | Transactional load → `rename`/`set_comment` → name/comment-only update/commit; named SQL and repository tests pass. No event/schema/lifecycle-field write | — |
| V71 | Existing domain sources/no duplicate model | PASS | Details/events/cost consume Timer/TimerEvent/HourlyRate, `elapsed_seconds`, `SECONDS_PER_HOUR`, and `format_iso_utc`; no UI-owned duplicate detail model or persisted cost | — |
| V72 | Snapshot synchronization/no frame I/O | PASS | Open/action-boundary session sync at `info_window_state.rs:33-100` and `action_drain.rs:106-126`; dirty drafts/errors survive; rendering performs no AppState scan, SQL, sort, or bulk clone | — |
| V73 | Visual hierarchy/style | PENDING-OPERATOR | Canonical 420/300/8/4 info metrics and existing text/theme values at `style.rs:20-63`; available-width editors and full-word controls; money precision remains private in details renderer | OP-2 |
| V74 | Launch sizing amendment | PENDING-OPERATOR | `CARD_HEIGHT_ESTIMATE = 208.0` at `style.rs:40-42`; all canonical R19 values and cap precedence at `window_sizing_tests.rs:3-45`; first-frame-only fit remains | OP-2 |
| V75 | Responsive details | PENDING-OPERATOR | Available-width editors, wrapped Save/Close row, resizable/vscroll window at `info_window.rs:83-95,115-133`; long-content/final-event reachability needs Windows | OP-9 |
| V76 | Accessible names/navigation | PENDING-OPERATOR | Name/Comment `labelled_by`, Name → Comment → Save changes → Close order, stable id independent of rename, default visuals at `info_window.rs:83-95,107-156` | OP-10 |
| V77 | Clock/repaint discipline | PASS | One display `now` shared by cards/windows, then drain and sole running-only repaint (`tempus_deck_app.rs:108-137`); Create/Apply clocks only, OpenInfo/Save none (`action_drain.rs:1-5,48-96`) | — |
| V78 | Egui-free session tests | PASS | **FE-03 resolved:** nested lifecycle module declared at `info_window_state_tests.rs:4-6`; pause/resume/stop tests assert state/events/Stopped plus byte-for-byte drafts/error and retained session (`info_window_lifecycle_tests.rs:26-76`); all pass | — |
| V79 | Persistence edit tests | PASS | **FE-04 resolved:** blank normalization/ISO fallback in Running/Paused/Stopped at `timer_details_update_tests.rs:83-122`; full domain equality plus multi-cycle/rate/event preservation at `:124-182`; fresh log lines 470–475 | — |
| V80 | AppState/debounce tests and file limits | PASS | Details lookup/update tests, moved debounce tests, backdating/ordering tests all pass; fresh `wc -l` sweep found every `src/` file ≤200 lines (maximum 199) | — |
| V81 | Performance/loading budget | PASS | **FE-02 resolved:** synchronization checks `is_open` before the sole snapshot clone at `action_drain.rs:111-125`; complete id set still drives `close_absent`; unaffected/non-open timers are not cloned and ordinary frames do no DB work | — |
| V82 | End-to-end operator flow | PENDING-OPERATOR | Static/unit prerequisites now pass and FE-01 no longer blocks interaction; create/edit/two-cycle/stop-open/History-edit/concurrent-window/restart flow remains unexecuted | OP-7, OP-11 |
| V83 | Regression/container gate | PENDING-OPERATOR | Fresh gate exit 0, `ALL CHECKS PASSED`, 211/211; scope/static regressions pass. Windows cross-build, GUI regression, and restart evidence remain pending | OP-1, OP-11 |
| V84 | Scope/50% restriction guard | PASS | Tasks 2+3 adherence ACCEPT; only sanctioned info/edit/visibility/tests/docs changes. Details-renderer split and nested lifecycle test module are explicitly accepted; no dependency/schema/Q1/settings/rate-editor expansion | — |

### 2.3 Task 4 — debounce and lifecycle wiring (V85–V101)

| ID | Item | Final status | Consolidated evidence | Manual check |
|---|---|---|---|---|
| V85 | Start-with-backdating deferred wiring | PASS | Copied segments and combined gate at `tabs.rs:103-121`; one Create drain clock and success-only reset at `action_drain.rs:48-55`; validated immediate save/reload at `app_state.rs:103-120` | — |
| V86 | Pause/Resume/Stop deferred wiring | PASS | Exact state-valid Transition actions at `timer_card.rs:83-109`; exhaustive Apply drain and one timestamp at `action_drain.rs:26-43,59-67`; repository transition/reload at `app_state.rs:125-129` | — |
| V87 | Domain lifecycle correctness | PASS | Named start/backdating, transition, repeated-cycle, and invalid-input tests remain present and pass in the fresh 211-test gate | — |
| V88 | Immediate atomic persistence | PASS | Save/apply transaction boundaries, event insertion, commit/rollback behavior, and repository round-trip/invalid/out-of-order tests remain unchanged and green | — |
| V89 | Lifecycle debounce mechanics | PASS | Private `BUTTON_DEBOUNCE_MS = 300`, monotonic saturating `>=` gate, common allow → enabled → mark → queue path; 299/300 ms test passes | — |
| V90 | Creation gate | PASS | One shared enabled value feeds HH/MM/SS/New timer; editing never marks; accepted click marks before queueing; creation boundary and independence tests pass | — |
| V91 | Disabled rendering | PASS | New timer, lifecycle, Info, Save, and HH/MM/SS all use `ui.add_enabled`; only intentional non-debounced Close uses plain `ui.button`; default visuals remain | — |
| V92 | Gate-key independence | PASS | Exactly Transition/OpenInfo/SaveDetails keyed per timer/action plus separate creation storage; all cross-key tests pass; domain TimerAction remains Pause/Resume/Stop only | — |
| V93 | OpenInfo/SaveDetails conventions | PASS | Info and Save mark before queueing; Save copies both drafts and keeps typing enabled; OpenInfo is memory-only; Close remains non-debounced/non-persisted | — |
| V94 | Frame order, repaint, and clock discipline | PASS | One-shot sizing → one display now → cards → windows → one drain → sole running-only 250 ms repaint at `tempus_deck_app.rs:108-137`; no Q1 workaround | — |
| V95 | Error, DB, and performance boundaries | PASS | One defensive reload on error at `action_drain.rs:98-104`; writes reload through AppState; rendering has no DB/sort/rebuild; snapshot clones only at open/action boundaries and only for open sessions | — |
| V96 | Existing automated evidence/container gate | PASS | Fresh prescribed gate at reviewed HEAD: exit 0, fmt/check/test/clippy PASS, `ALL CHECKS PASSED`, 211/211; log `dev-checks-20261213T195644Z.log` | — |
| V97 | Scope, quality, and 50% restriction guard | PASS | Task 4 adherence ACCEPT; sole `pub const` → private `const` diff in `61af13c` is Planner-authorized and behavior-free; no other production diff or unauthorized structure | — |
| V98 | Backdated creation/double-click | PENDING-OPERATOR | Static/unit wiring and fresh gate pass; actual Windows creation, visible offset, one-effect debounce, reset, and restart evidence unrun | OP-4 |
| V99 | Lifecycle effects/immediate durability | PENDING-OPERATOR | Static/domain/repository evidence passes; rapid activation, exact one effect/event, History movement, and persisted restart observations unrun | OP-7, OP-11 |
| V100 | Disabled visuals/keyboard/independence | PENDING-OPERATOR | Static enabled rendering and unit gate independence pass; real disabled mouse/keyboard rejection, enabled keyboard activation, focus visuals, and two-timer independence unrun | OP-10 |
| V101 | Info/Save gate convention smoke | PENDING-OPERATOR | Static wiring and unit boundary tests pass; at-most-one window, one saved result, typing-during-gate, Close, and keyboard/focus behavior unrun | OP-10 |

## 3. Per-task and post-fix summary

| Scope | Original 4.5a outcome | Adherence / post-report disposition | Consolidated outcome |
|---|---|---|---|
| Task 1 | 7 PASS, 1 FAIL (V54 fmt), 12 PENDING-OPERATOR | `4fc2c6c` contains only canonical rustfmt; Task 1 adherence ACCEPT; D1 sizing arithmetic and D2 shared test fixtures accepted; V47 editorial defect repaired; FE-Q2 deferred | **7 PASS, 0 FAIL, 13 PENDING-OPERATOR**; V54 container half now green |
| Tasks 2+3 | 8 PASS, 6 FAIL, 15 PENDING-OPERATOR | `b93b04b` resolves FE-01..FE-04; adherence ACCEPT; private details-renderer split and nested lifecycle tests sanctioned | **11 PASS, 0 FAIL, 18 PENDING-OPERATOR** |
| Task 4 | V85–V96 PASS; V97 PASS WITH DOCUMENTED DIFF; V98–V101 pending | Task 4 adherence ACCEPT; existing simplification trace fully authorizes private 300 ms constant, closing D-01 without code repair | **13 PASS, 0 FAIL, 4 PENDING-OPERATOR** |

### Post-fix static re-verification

| Finding | Current evidence | Status |
|---|---|---|
| FE-01 close polarity | `info_window.rs:80-102` now distinguishes `titlebar_open` from `titlebar_closed`; ordinary open windows are retained, titlebar/Close still discard | RESOLVED; V56/V66/V67 static portions pass |
| FE-02 bulk clone | `action_drain.rs:119-123` guards `timer().clone()` with `is_open(id)` | RESOLVED; V81 PASS |
| FE-03 lifecycle coverage | Three actual pause/resume/stop tests at `info_window_lifecycle_tests.rs:46-76`; fresh log lines 368–370 report `ok` | RESOLVED; V78 PASS |
| FE-04 persistence matrix | All-state blank normalization and comprehensive multi-event/rate equality at `timer_details_update_tests.rs:83-182`; fresh log lines 470–475 report `ok` | RESOLVED; V79 PASS |
| Task 1 FE-Q1 fmt | Fresh fmt-check PASS and complete gate exit 0 | RESOLVED; V54 no longer FAIL |
| Task 4 D-01 visibility | `61af13c` is authorized by the simplification trace and accepted by adherence; value/behavior remain 300 ms | CLOSED; V97 PASS |

No unresolved application spec-to-implementation difference was found. The accepted `info_window_details.rs` split, `ActionDrain` extraction, shared test fixtures, nested lifecycle test module, and private debounce constant are recorded implementation boundaries, not open defects.

## 4. Source and documentation audit

### 4.1 Source line-count audit

A fresh VM `find ... -exec wc -l {} +` sweep covered every Rust file under `src/`: **all files are ≤200 lines**, with `src/app/info_window_state.rs` the largest at **199**. Wave-owned/high-risk files include:

| File | Lines | File | Lines |
|---|---:|---|---:|
| `src/app/info_window_state.rs` | 199 | `src/persistence/tests/timer_details_update_tests.rs` | 196 |
| `src/app/app_state_tests.rs` | 185 | `src/app/info_window_state_tests.rs` | 183 |
| `src/app/app_state.rs` | 178 | `src/app/info_window.rs` | 175 |
| `src/app/tabs.rs` | 159 | `src/app/tempus_deck_app.rs` | 139 |
| `src/app/initial_time_draft.rs` | 137 | `src/app/timer_card.rs` | 129 |
| `src/app/action_drain.rs` | 127 | `src/app/info_window_derived_tests.rs` | 123 |
| `src/app/debounce_tests.rs` | 99 | `src/app/info_window_details.rs` | 94 |
| `src/app/style.rs` | 91 | `src/app/initial_time_input.rs` | 89 |
| `src/app/app_state_backdating_tests.rs` | 88 | `src/app/debounce.rs` | 86 |
| `src/app/info_window_lifecycle_tests.rs` | 76 | `src/app/window_sizing.rs` | 58 |
| `src/app/window_sizing_tests.rs` | 45 | `src/app/app_state_details_tests.rs` | 93 |

### 4.2 Documentation currency

| Artifact | Result | Evidence |
|---|---|---|
| `.agent/project-structure.md` | CURRENT | Backdating, info state/renderers/details, nested `info_window_lifecycle_tests.rs`, `ActionDrain`, generalized debounce/tests, details-update persistence, final style/sizing, and frame/clock boundaries are all listed (notably lines 8–35 and 61–83) |
| `.agent/project-info/architecture.md` | MOSTLY CURRENT; DOC-01/DOC-02 | Module/data-flow/style/sizing/repaint boundaries are current at lines 50–105 and 150–170. The test enumeration omits the new lifecycle/debounce test modules, and line 170 overgeneralizes drain clock reads |
| `docs/egui-ui-conventions.md` | MOSTLY CURRENT; DOC-01/DOC-02 | Creation, card, debounce, info-window, style, sizing, Save, and performance conventions match the implementation. The test examples omit the nested lifecycle test module, and lines 143–144 overgeneralize drain clock reads |

The two documentation corrections below are reported only; no documentation or source fix was applied in this verification step.

## 5. Issues register

| ID | Origin | Summary | Status | Fix / disposition |
|---|---|---|---|---|
| DOC-01 | Consolidated spec §6.4; Tasks 2+3 adherence §6.1 | `.agent/project-info/architecture.md:145-147` does not enumerate the new info-window lifecycle tests or `debounce_tests.rs`; `docs/egui-ui-conventions.md:172-180` omits nested `info_window_lifecycle_tests.rs`. Project structure is already correct. | **OPEN — minor docs follow-up** | In a later authorized docs edit, add `info_window_lifecycle_tests.rs` as the nested `#[path]` child of `info_window_state_tests.rs`, and name `debounce_tests.rs` beside the generalized debounce keys in architecture. Add the lifecycle module to conventions §8 examples. Do not change code or module ownership. |
| DOC-02 | Consolidated spec §2.3/§6.4 | `architecture.md:170` and `docs/egui-ui-conventions.md:143-144` say one clock read per drained action, but OpenInfo/Save intentionally read none. | **OPEN — minor docs wording diff** | Replace both phrases with “one display `now_unix()` per frame, plus one per drained Create/Apply; OpenInfo/Save read no clock,” matching `action_drain.rs:1-5,48-96`. No behavior change. |
| FE-Q2 | Task 1 4.5a/4.5b | Fresh test run still emits three warnings from `initial_time_draft.rs:69-74`: unnecessary `mut draft` and unread `copied_segments` mutation. | **OPEN — accepted optional cleanup, non-blocking** | Later authorized test tidy: make `draft` immutable, assert `copied_segments.hours == 9` after mutation while retaining the original-draft assertion, then rerun the full gate. Do not broaden into harness redesign. |
| Q1 | Wave 2 carried escalation | Paused-only stale-frame hypothesis remains neither runtime-reproduced nor repaired. | **OPEN — ESCALATED; do not fix** | Record actual behavior separately during OP-11. Any repair needs a Planner-approved repaint amendment and full gate; no ad hoc repaint is permitted. |
| Clippy `--all-targets` | Wave tooling | Harness clippy does not lint `#[cfg(test)]` targets; FE-Q2 warnings demonstrate the known limitation but do not fail the configured gate. | **OPEN — known harness gap; do not fix here** | Preserve conventions §9. Harness redesign is outside this task. |
| Sizing/monitor risks | Wave 2 carried risks | Real card-height drift, native-chrome/work-area allowance, and first-frame monitor-`None` behavior still require runtime observation under the final R19 estimates. | **PENDING-OPERATOR / accepted risk** | OP-2 records fit/cap/wrapping results. Escalate observed drift for a spec amendment; never tune constants locally or add monitor polling. |

No FE-01..FE-04 item remains open. No implementation fix is requested by this report; DOC-01/DOC-02 are the only remaining spec/documentation differences found.

## 6. Consolidated Windows operator checklist

**Overall status: PENDING.** Execute on the produced Windows executable, not in the Linux container. Static/unit/container evidence does not replace these observations. Record a pass/fail/result note and evidence for every row. Do not add debug UI, instrumentation, rate-entry UI, or fixtures solely to force a check.

**Run identity (complete during OP-1):**

- Windows cross-build outcome: `PENDING — ______________________________`
- Executable path/build or hash: `PENDING — ______________________________`
- Operator and test date: `PENDING — ______________________________`

- [ ] **OP-1 — Build/evidence identity — PENDING**  
  **Requirements:** V54, V83; evidence preamble for V98–V101. Record the Windows cross-build outcome separately from the Linux harness, identify the exact executable/build and test date used for OP-2–OP-11, and preserve the results. A missing GUI run remains pending, not passed.  
  **Result/evidence:** ______________________________

- [ ] **OP-2 — Fresh launch, layout, hierarchy, sizing — PENDING**  
  **Requirements:** V36, V48, V49, V73, V74. Fresh launch shows Running heading → labelled initial-time row → gap → New timer → list, default `00:00:00`, and no creation controls on History/Settings. Creation controls have no card frame; cards retain primary elapsed, secondary name/dates, tertiary buttons; info UI retains existing typography/default theme. Confirm one-row input at normal width, reachable wrapping when narrowed, unchanged floor/monitor-cap behavior under the final 208 pt card estimate, and no action-triggered main-window auto-fit, including info open/edit/close. Record any estimate/chrome/monitor-`None` drift separately under §5.  
  **Result/evidence:** ______________________________

- [ ] **OP-3 — Backdating editor behavior — PENDING**  
  **Requirements:** V37, V38, V39. Independently click-to-type, drag, and use Up/Down on HH/MM/SS. Confirm integer/minimum-two-digit display, HH above 99 remains visible, MM/SS clamp to 59 without carry, Enter/focus loss commits, and Escape cancels. Try empty, alphabetic, negative, fractional, nonnumeric, and `u32`-overflowing input; confirm last-valid restoration, no error UI/draft corruption, and creation never uses stale partial text. Valid MM/SS text above 59 clamps visibly.  
  **Result/evidence:** ______________________________

- [ ] **OP-4 — Creation feedback, draft, persistence, and creation debounce — PENDING**  
  **Requirements:** V43, V44, V45, V53, V98. Create with `00:02:05`; exactly one newest-first card appears with Started shifted back 125 seconds and elapsed at that offset plus normal runtime. Rapidly activate New timer twice and confirm one creation plus combined disabled controls. Confirm success resets the draft, a second unedited creation starts at zero/non-backdated, editing alone does not gate, tab switches preserve an uncreated draft, and restart returns a fresh zero draft. After close/reopen, the exact backdated Started value persists, elapsed continues correctly, and active order remains newest-first.  
  **Result/evidence:** ______________________________

- [ ] **OP-5 — Info realization and visible data — PENDING**  
  **Requirements:** V56, V57, V58, V59. Open Running, Paused, and Stopped Info windows. Confirm movable/resizable/non-modal in-app windows persist across frames, stable title/id behavior, scrolling and close controls, and exact button orders Running Pause/Stop/Info, Paused Resume/Stop/Info, Stopped Info only. Every active card shows name + Started ISO; every stopped card shows Started + Stopped ISO. Info contains editable Name/Comment, readonly Started/captured Timezone, Stopped only when stopped, and fixed UTC ISO text.  
  **Result/evidence:** ______________________________

- [ ] **OP-6 — Explicit editing and durable Save — PENDING**  
  **Requirements:** V62, V63, V64. In every state, including History, edit through Info only. Verify typing/focus loss/Enter do not autosave, Comment Enter inserts a newline, Save commits both fields, blank/whitespace values normalize with ISO name fallback, and Close discards unsaved drafts without persistence. Successful Save updates card/title and canonical trimmed drafts, and saved running/paused/stopped values survive restart without changes to other data.  
  **Result/evidence:** ______________________________

- [ ] **OP-7 — Multi-window lifecycle/event end-to-end flow — PENDING**  
  **Requirements:** V60, V66, V67, V82, V99. Create/open/edit a timer, exercise at least two pause/resume cycles, and verify all and only Paused/Resumed events in original ISO order with no duplication of Started/Stopped. Stop while Info remains open; readonly snapshot/events and Stopped appear without overwriting dirty drafts, then edit again from History. Open another timer's Info concurrently and confirm repeated Info is idempotent and tab switches close nothing. Rapid lifecycle activation yields one effect/event per accepted action, correct freeze/continue/stop/History behavior, and exact persisted state/timestamps/events after restart.  
  **Result/evidence:** ______________________________

- [ ] **OP-8 — Rate and cost, conditional data — PENDING**  
  **Requirements:** V61. **Only with preexisting rate-bearing data:** verify no-rate hides both money rows, zero rate shows `0.00` rows, nonzero cost equals rate × counted seconds/3600 at two decimals, running cost follows the live frame, paused/stopped values freeze, and any elapsed error shows `Cost: unavailable` while rate remains visible. Do not add rate-fixture creation UI or a currency/rate editor. If no suitable preexisting data exists, record `BLOCKED-DATA`, not PASS.  
  **Result/evidence:** ______________________________

- [ ] **OP-9 — Responsive info content — PENDING**  
  **Requirements:** V75 and the scroll portion of V60. At default and narrow/monitor-capped sizes, test available-width editors, a long comment/labels, wrapping Save/Close, and enough pause/resume cycles to scroll to the final event. Resize Info without resizing the main window; unrelated controls must remain reachable and unclipped.  
  **Result/evidence:** ______________________________

- [ ] **OP-10 — Debounce, disabled visuals, keyboard, accessibility, independence — PENDING**  
  **Requirements:** V46, V50, V68, V76, V100, V101. Rapidly activate New timer, Info, Save, and lifecycle controls. Confirm combined creation controls disable for 300 ms and only one timer is created; at most one Info window per timer opens; Save produces one saved result while typing stays enabled. On controls that remain rendered, observe default disabled/focus visuals, reject disabled mouse/keyboard activation, and verify enabled keyboard activation produces one action. Use two timers to show timer/action/creation/Info/Save independence. Keyboard-only traverse creation controls and Name → Comment → Save changes → Close; smoke-test accessible names and stable focus across rename. Close remains non-debounced/non-persisted.  
  **Result/evidence:** ______________________________

- [ ] **OP-11 — Final regression/restart pass — PENDING**  
  **Requirements:** V54, V82, V83, V99. Regression-check ordinary zero-offset creation, backdating, pause/resume/stop, card dates, stable ordering, History/Settings, 300 ms debounce, launch fit once, saved details, and close/reopen durability. Record no duplicate events and no unintended UI/schema/settings changes. Preserve and separately record Q1 behavior rather than claiming a fix.  
  **Result/evidence:** ______________________________

Operator notes:

- Evaluate debounce on frames egui normally supplies. Do not demand a new periodic repaint for paused/stopped-only sessions or reclassify a disappearing state-valid control without recording the precise observation.
- V45 failure-branch draft preservation and V65 Save-error behavior already have static/unit evidence; the operator need not induce storage failures or add failure instrumentation.
- The checklist covers all 35 PENDING-OPERATOR requirements; duplicate requirement mappings are intentional end-to-end/regression coverage, not additional requirements.

## 7. Final disposition

- **Static/unit/container implementation:** PASS. All 66 V-items are accounted for: **31 PASS, 0 FAIL, 35 PENDING-OPERATOR**.
- **Fresh gate:** PASS at reviewed HEAD `b454f8e`, exit 0, `ALL CHECKS PASSED`, **211/211 tests**, log `logs/checks/dev-checks-20261213T195644Z.log`.
- **Post-report fixes:** V54 fmt failure and FE-01..FE-04 are resolved and statically re-verified; Task 4's visibility-only diff is accepted and closed.
- **Remaining differences:** no application implementation diff. DOC-01/DOC-02 are minor documentation follow-ups with exact corrections in §5; FE-Q2, Q1, the clippy target gap, and sizing/monitor risks retain their recorded dispositions.
- **Runtime acceptance:** OPEN until OP-1–OP-11 record real Windows build/GUI/accessibility/restart results. No pending item is promoted by this report.
- **Scope:** verification only. No application or documentation fix, new dependency, schema change, Q1 repair, harness redesign, host Cargo command, global install, TODO marking, 4.5b step, commit, merge, or push was performed. The only deliberate deliverable is this report; the harness produced its normal gitignored log.
