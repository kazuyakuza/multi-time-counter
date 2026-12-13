# Consolidated Front-end Technical Specification — Wave 3 Timer Lifecycle UI (4.1a)

> **Scope:** Cycle D, TODO Task 5 only; consolidation of Wave 3 Tasks 1–4.
> **Branch:** `feat/wave3-timer-lifecycle-ui`.
> **Source TODO:** `.agent/todos/20261209/20261209-todo-5-wave3-timer-lifecycle-ui.md`.
> **Purpose:** one wave-level traceability, architecture, operator-validation, and completion
> baseline for the later consolidated 4.5a report. This document does not replace the detailed
> per-task contracts and does not authorize application implementation.
> **Framework:** Rust 2021, eframe/egui 0.31.1, SQLite through bundled rusqlite 0.37.0. There
> is no TypeScript configuration, web frontend, routing framework, network API, asynchronous
> service, new dependency, or framework upgrade in this wave.

## 1. Normative artifact and requirement index

The detailed requirements remain in the following artifacts. Their verification and adherence
reports are part of the wave baseline because they record later fixes and accepted dispositions.

| TODO scope | Rules / acceptance IDs | 4.1a specification | 4.5a verification | 4.5b adherence |
|---|---|---|---|---|
| Task 1 — initial-time/backdating input | R0–R9; **V36–V55** (20 items) | `.kilo/plans/20261213-wave3-task1-backdating-frontend-spec.md` | `.kilo/plans/20261213-wave3-task1-frontend-verification.md` | `.kilo/plans/20261213-wave3-task1-adherence.md` |
| Tasks 2+3 — info window and visibility/editability | R10–R21; **V56–V84** (29 items) | `.kilo/plans/20261213-wave3-tasks23-info-window-frontend-spec.md` | `.kilo/plans/20261213-wave3-tasks23-frontend-verification.md` | `.kilo/plans/20261213-wave3-tasks23-adherence.md` |
| Task 4 — debounce and lifecycle wiring verification | R22–R29; **V85–V101** (17 items: V85–V97 no-GUI, V98–V101 operator) | `.kilo/plans/20261213-wave3-task4-debounce-wiring-frontend-spec.md` | `.kilo/plans/20261213-wave3-task4-frontend-verification.md` | `.kilo/plans/20261213-wave3-task4-adherence.md` |

**Coverage invariant:** V36 through V101 is continuous, with no omitted or duplicate requirement
numbers and no new wave-level V-numbers. R0 through R29 is likewise continuous. The consolidated
4.5a report must account for all **66** acceptance items by referencing these ranges rather than
inventing a parallel numbering scheme.

### Current recorded dispositions

- **Task 1:** its original V54 rustfmt failure was corrected by `4fc2c6c`; Task 1 adherence
  records a subsequent green gate with 172/172 tests. The malformed V47 sentence was repaired and
  is closed. FE-Q2 remains only an accepted, optional test-warning cleanup; it is not a Task 5
  source-change authorization.
- **Tasks 2+3:** FE-01 through FE-04 in the original FAIL report were resolved by `b93b04b`.
  In particular, the close-polarity, snapshot-cloning, lifecycle-sync coverage, and persistence
  matrix findings must not be reported as current unresolved failures. Task 2+3 adherence records
  a subsequent green gate with 211/211 tests.
- **Task 4:** V85–V96 passed with fresh static/container evidence. V97's sole production diff,
  making `BUTTON_DEBOUNCE_MS` private without changing its 300 ms value, was Planner-authorized
  through the simplification trace and accepted by Task 4 adherence. V98–V101 remain operator-only.
- **Latest recorded container evidence:** Task 4 verification at `2026-12-13T19:36:43Z`, exit 0,
  `ALL CHECKS PASSED`, 211/211 tests, log `logs/checks/dev-checks-20261213T193643Z.log`. This is
  historical input to consolidation, not a substitute for the fresh Task 5 gate required below.
- **Runtime evidence:** no per-task report supplies the deferred real Windows GUI/accessibility
  evidence. All checklist rows in section 4 remain pending until an operator records results.

## 2. Wave-level UI architecture decisions

### 2.1 Composition and navigation

- The application retains the single native eframe viewport and the existing Running, History,
  and Settings tabs. There is no route or navigation redesign.
- Running keeps one stable newest-first active list; History keeps stopped cards. Pause/resume
  does not reorder active cards, and Stop moves a timer to History through persisted reload.
- The Running creation composition is heading → backdating input row → spacing → `New timer` →
  dynamic card `ScrollArea`. Creation controls stay outside the card scroll region and do not
  appear on History or Settings.
- The brief's “second window” is realized as a non-modal, movable, resizable, scrolling
  **in-app `egui::Window`** in the existing native viewport. Multiple timers may have windows open
  simultaneously, with at most one stable `("timer_info", timer_id)` window per timer. A second
  native viewport, `show_viewport_*`, or a modal dialog is prohibited.

### 2.2 Canonical component boundaries and contracts

This table records the integrated wave ownership. Detailed widget behavior and method-level
contracts remain in the referenced per-task specs.

| Boundary | Owned state / inputs | Outputs and forbidden coupling |
|---|---|---|
| `InitialTimeDraft` / `initial_time_input.rs` | One shell-owned, egui-free, transient `OffsetSegments` draft; renderer receives the draft and shared creation-enabled value through a parameter object. | Renderer mutates only the draft. It performs no DB, clock, domain construction, action drain, or button creation. Draft is never persisted and resets only after complete creation success. |
| `TabView` / `TabAction` | Tab state, draft, shared `DebounceClock`, and action queue. | Queues copied `CreateTimer { initial_segments }`, plus `Apply`, `OpenInfo`, and copied `SaveTimerDetails`; no renderer-owned repository or domain mutation. |
| `TimerCard` | Stored timer, one frame `now`, shared debounce clock, action queue. | Exact state-valid lifecycle buttons plus Info; queues `Apply`/`OpenInfo` after mark-before-queue gating. Name/comment editing is not inline on cards. |
| `InfoWindows` / `InfoWindowSession` | `BTreeMap` sessions keyed by timer id; read-only `Timer` snapshot, raw name/comment drafts, optional inline save error. | Idempotent open, close discard, action-boundary snapshot synchronization, dirty-draft/error preservation, successful-save canonical reconciliation, ordered pause/resume filtering, and pure optional cost derivation. No egui, SQL, repository, or wall-clock access in session logic. |
| `InfoWindowView` / `info_window.rs` | Sessions, the same frame `now`, shared debounce clock, and action queue. | Stable per-timer windows; explicit Save queues copied details, Close is local/non-debounced. No direct `AppState`, repository, domain mutation, SQL, or save-time clock call. |
| `info_window_details.rs` | Readonly snapshot details and the session's filtered event/cost data. | Thin readonly rendering only. This accepted private split preserves R14 body order and owns the private money-precision formatting constant. |
| `ActionDrain` | Parameter object over `AppState`, `InitialTimeDraft`, `InfoWindows`, and the queued actions. | Exhaustive queue-order dispatch after rendering. Create/Apply each read one drain-time `now`; OpenInfo/Save read none. Create/Apply/Save outcomes synchronize open snapshots and close genuinely absent sessions. |
| `AppState` | Egui-free in-memory lists and repository boundary. | `create_timer`, `apply`, `update_details`, and in-memory `stored_timer_by_id`; successful writes reload once. No rendering calls these operations inline and no frame performs DB reads. |
| `TimerDetailsUpdate` / repository update | Raw editor name/comment strings plus timer id. | One transactional load → domain `rename`/`set_comment` → name/comment-only update. Blank normalization stays in domain methods; no event, state, rate, timezone, or timestamp writes and no schema change. |

### 2.3 Debounce, action drain, frame, clock, and error discipline

- App-level `DebounceAction` is exactly `Transition(TimerAction)`, `OpenInfo`, or `SaveDetails`,
  keyed by `(timer_id, DebounceAction)`. Creation has separate gate storage. Info/Save never enter
  the domain `TimerAction`, its transition table, or persistence transitions.
- `BUTTON_DEBOUNCE_MS` remains a private 300 ms constant using monotonic `Instant`; gates open at
  exactly 300 ms. Every persisted/opening action follows allow → `ui.add_enabled` → accepted-click
  mark → queue. Creation's one per-frame gate value disables HH, MM, SS, and `New timer` together.
  Save's named predicate additionally requires dirty drafts; Save gating never disables typing.
  Close and tab selection receive no new gate.
- `TempusDeckApp::update` order is fixed: one-shot initial sizing → one display `now_unix()` →
  cards → all open info windows using that same `now` → one `ActionDrain` pass → the sole
  running-only 250 ms repaint request.
- Create and lifecycle Apply persist synchronously before their drain handler returns. Creation
  resets the draft only after create/save/reload success. Save success alone canonicalizes drafts;
  Save failure preserves raw drafts and shows the inline update error after one defensive reload.
  Existing Create/Apply error behavior remains no UI error plus one defensive reload.
- No blanket repaint, paused/stopped periodic repaint, or Q1 stale-frame workaround is introduced.
  `clock.rs` remains the sole `SystemTime::now()` call site; `debounce.rs`'s monotonic clock is the
  sanctioned independent click-gate mechanism.

## 3. Canonical style, sizing, responsive, accessibility, and performance contracts

### 3.1 Wave-owned constants

All visual metrics remain centralized in private `app/style.rs`; default egui fonts, colors, theme,
focus, contrast, and disabled visuals remain unchanged. Existing Body 18, Heading 24, Button 16,
Small 14, Monospace 18, Elapsed 32, card spacing, and fixed window metrics are preserved except for
the single explicit card-height amendment below.

| Constant | Canonical value | Origin / use |
|---|---:|---|
| `INITIAL_TIME_ACTION_SPACING` | `8.0` | Task 1 R7; gap between input row and New timer. |
| `INITIAL_TIME_INPUT_HEIGHT_ESTIMATE` | `32.0` | Task 1 R7; launch-size input-row allowance. |
| `INFO_WINDOW_DEFAULT_WIDTH` | `420.0` | Tasks 2+3 R19; initial info-window width. |
| `INFO_WINDOW_DEFAULT_HEIGHT` | `300.0` | Tasks 2+3 R19; initial height, with vertical scrolling for overflow. |
| `INFO_WINDOW_SECTION_SPACING` | `8.0` | Tasks 2+3 R19; info section spacing. |
| `INFO_COMMENT_ROWS` | `4` | Tasks 2+3 R19; visible multiline comment rows. |
| `CARD_HEIGHT_ESTIMATE` | **amended to `208.0`** | Tasks 2+3 R19; universal allowance now that stopped cards also have Info. |

`MONEY_DECIMAL_PLACES = 2` is a private formatting-behavior constant in
`info_window_details.rs`, not an additional visual token. Task 4 adds no style constants.

### 3.2 Final sizing precedence

The creation-row allowance of 40 pt remains in the height formula before floor/monitor cap, and
R19's 208 pt universal card estimate supersedes earlier Task 1 numeric expectations affected by
the card-height change. The canonical uncapped results are:

| Active / stopped cards | Canonical `(width, height)` |
|---|---|
| `(0,0)` | `(560,320)` — floor |
| `(1,0)` | `(560,392)` |
| `(2,0)` | `(560,612)` |
| `(1,3)` | `(560,832)` |
| `(2,5)` and `(5,0)` | `(560,1272)` |
| 100 cards, no monitor cap | width 560, height `22172` |

The 900 pt monitor cap and tiny-screen `(400,300)` result remain unchanged; monitor cap is last
and wins over the floor. Main-window fitting still occurs only at launch/first frame. Creating,
editing, tab switching, and opening/closing/resizing info windows never trigger another main-window
fit.

### 3.3 Responsive, accessibility, integration, and budget

- There are no web breakpoints. `horizontal_wrapped`, available-width editors, resizable info
  windows, and vertical scrolling provide the responsive contract. The creation row fits at the
  normal launch width and wraps without losing controls on narrow windows. Info content must keep
  long comments/labels and the complete event list reachable without resizing the main window.
- HH/MM/SS and Name/Comment visible labels use `labelled_by`. Controls have full-word text and
  native keyboard behavior; focus order follows visual order. No custom focus trap, global Enter/
  Escape handler, icon-only action, alternate contrast, or web ARIA layer is added.
- Integration is synchronous local persistence, not HTTP. There is no request/response schema,
  spinner, optimistic entity, toast, asynchronous loading state, or event pagination.
- Ordinary frame work remains O(cards + open windows + their displayed pause/resume events), with
  no DB reads, bulk timer clones, active-list rebuild/sort, or per-window AppState scans. Snapshot
  clones occur only for open sessions at open/action boundaries; repository I/O remains boot and
  Create/Apply/Save/defensive reload only. Every `src/` file remains within the 200-line rule.

## 4. Consolidated Windows operator-validation checklist

**Status for every row: PENDING.** Execute on the produced Windows executable, not in the Linux
container. Record the Windows cross-build result, tested executable/build identity, test date, and
a pass/fail/result note for each applicable requirement. Static/unit evidence already cited by the
per-task reports remains necessary but cannot replace these observations. Do not create new debug
UI, instrumentation, rate-entry UI, or fixtures solely to force a check.

| Run | Requirements | Operator actions and required observable evidence |
|---|---|---|
| OP-1 Build/evidence identity | V54, V83; evidence preamble for V98–V101 | Record the Windows cross-build outcome separately from the Linux harness. Identify the produced executable/build and test date used for all following rows. A missing GUI run stays pending, not passed. |
| OP-2 Fresh launch, layout, hierarchy, sizing | V36, V48, V49, V73, V74 | Fresh launch shows Running heading → labelled initial-time row → gap → New timer → list, default `00:00:00`, and no creation controls on History/Settings. Creation controls have no card frame; cards retain primary elapsed, secondary name/dates, tertiary buttons; info UI retains existing typography/default theme. Confirm one-row input at normal width, reachable wrapping when narrowed, unchanged floor/monitor-cap behavior, and no action-triggered main-window auto-fit, including info open/edit/close. |
| OP-3 Backdating editor behavior | V37, V38, V39 | Independently click-to-type, drag, and use Up/Down on HH/MM/SS. Confirm integer/minimum-two-digit display, HH above 99 remains visible, MM/SS clamp to 59 without carry, Enter/focus loss commits, and Escape cancels. Try empty, alphabetic, negative, fractional, nonnumeric, and `u32`-overflowing input; confirm last-valid restoration, no error UI/draft corruption, and creation never uses stale partial text. Valid MM/SS text above 59 clamps visibly. |
| OP-4 Creation feedback, draft, and persistence | V43, V44, V45, V53, V98 | Create with `00:02:05`; exactly one newest-first card appears with Started shifted back 125 seconds and elapsed at that offset plus normal runtime. Confirm success resets the draft, a second unedited creation starts at zero/non-backdated, tab switches preserve an uncreated draft, and restart returns a fresh zero draft. After close/reopen, the exact backdated Started value persists, elapsed continues correctly, and active order remains newest-first. |
| OP-5 Info realization and visible data | V56, V57, V58, V59 | Open Running, Paused, and Stopped Info windows. Confirm movable/resizable/non-modal in-app windows persist across frames, stable title/id behavior, scrolling and close controls, and exact button orders Running Pause/Stop/Info, Paused Resume/Stop/Info, Stopped Info only. Every active card shows name + Started ISO; every stopped card shows Started + Stopped ISO. Info contains editable Name/Comment, readonly Started/captured Timezone, Stopped only when stopped, and fixed UTC ISO text. |
| OP-6 Explicit editing and durable Save | V62, V63, V64 | In every state, including History, edit through Info only. Verify typing/focus loss/Enter do not autosave, Comment Enter inserts a newline, Save commits both fields, blank/whitespace values normalize with ISO name fallback, and Close discards unsaved drafts without persistence. Successful Save updates card/title and canonical trimmed drafts, and saved running/paused/stopped values survive restart without changes to other data. |
| OP-7 Multi-window lifecycle/event end-to-end flow | V60, V66, V67, V82, V99 | Create/open/edit a timer, exercise at least two pause/resume cycles, and verify all and only Paused/Resumed events in original ISO order with no duplication of Started/Stopped. Stop while Info remains open; readonly snapshot/events and Stopped appear without overwriting dirty drafts, then edit again from History. Open another timer's Info concurrently and confirm repeated Info is idempotent and tab switches close nothing. Rapid lifecycle activation yields one effect/event per accepted action, correct freeze/continue/stop/History behavior, and exact persisted state/timestamps/events after restart. |
| OP-8 Rate and cost, conditional data | V61 | **Only with preexisting rate-bearing data:** verify no-rate hides both money rows, zero rate shows `0.00` rows, nonzero cost equals rate × counted seconds/3600 at two decimals, running cost follows the live frame, paused/stopped values freeze, and any elapsed error shows `Cost: unavailable` while rate remains visible. Do not add rate-fixture creation UI or a currency/rate editor. |
| OP-9 Responsive info content | V75; scroll portion of V60 | At default and narrow/monitor-capped sizes, test available-width editors, a long comment/labels, wrapping Save/Close, and enough pause/resume cycles to scroll to the final event. Resize Info without resizing the main window; unrelated controls must remain reachable and unclipped. |
| OP-10 Debounce, disabled visuals, keyboard, independence | V46, V50, V68, V76, V100, V101 | Rapidly activate New timer, Info, Save, and lifecycle controls. Confirm combined creation controls disable for 300 ms and only one timer is created; at most one Info window per timer opens; Save produces one saved result while typing stays enabled. On controls that remain rendered, observe default disabled/focus visuals, reject disabled mouse/keyboard activation, and verify enabled keyboard activation produces one action. Use two timers to show timer/action/creation/Info/Save independence. Keyboard-only traverse creation controls and Name → Comment → Save changes → Close; smoke-test accessible names and stable focus across rename. Close remains non-debounced/non-persisted. |
| OP-11 Final regression/restart pass | V54, V82, V83, V99 | Regression-check ordinary zero-offset creation, backdating, pause/resume/stop, card dates, stable ordering, History/Settings, 300 ms debounce, launch fit once, saved details, and close/reopen durability. Record no duplicate events and no unintended UI/schema/settings changes. Preserve and separately record Q1 behavior rather than claiming a fix. |

Operator notes:

- Evaluate debounce behavior on frames egui normally supplies. Do not demand a new periodic repaint
  for paused/stopped-only sessions or reclassify a disappearing state-valid control as a wiring
  defect without recording the precise observation.
- The already escalated **Q1 paused-only stale-frame hypothesis remains open and out of scope**.
  Record it separately; do not repair it during operator validation or this consolidation cycle.
- V45 failure-branch draft preservation and V65 Save-error behavior already have static/unit
  evidence; the operator is not required to induce storage failures or add failure instrumentation.

## 5. Cross-spec reconciliation register

| ID | Finding | Wave-level resolution / status |
|---|---|---|
| C-01 | Requirement/rule numbering could drift across three artifacts. | No gap or contradiction found: R0–R29 and V36–V101 are continuous. Keep original IDs; this spec adds none. |
| C-02 | Task 1 V49's `(1,3) = (560,736)` and its then-current card metrics are affected by Tasks 2+3's new stopped-card Info row. | Tasks 2+3 R19/V74 explicitly supersede affected earlier numbers through `CARD_HEIGHT_ESTIMATE = 208`. Section 3.2 is the sole canonical wave sizing table; `(1,3)` is now `(560,832)`. |
| C-03 | Task 1 adherence D1 records an implementation-plan single-card arithmetic inconsistency (320 versus the then-correct 360). | That was a plan-table issue, not a surviving UI rule. With the later 208 pt card estimate, the final single-card value is **392**, as listed in section 3.2. No further correction is open. |
| C-04 | Task 1 initially describes shell `drain_actions`; Tasks 2+3 extract `action_drain.rs`. | Final ownership is the shell delegating one post-render pass to egui-free `ActionDrain`; this preserves, rather than contradicts, the original deferred-action contract. |
| C-05 | Tasks 2+3 R12 initially places all info rendering and money precision in `info_window.rs`; implementation adds `info_window_details.rs`. | The private details-renderer split and moved `MONEY_DECIMAL_PLACES` were sanctioned by review/simplification and accepted by adherence to satisfy the 200-line rule. Section 2.2 records the canonical boundary. |
| C-06 | Tasks 2+3's later lifecycle tests use a nested `#[path]` file not named by the original spec; adherence flags a docs follow-up. | `info_window_lifecycle_tests.rs` is an accepted nested child of `info_window_state_tests.rs`, keeping state logic egui-free and files within limits. The current `.agent/project-structure.md` includes it; wave-end verification must keep both structure and architecture docs accurate. |
| C-07 | Task 1's original V47 text was malformed. | Already repaired to “Q1 receives no ad hoc repaint fix.” and closed by Task 1 adherence. No behavior or numbering change remains. |
| C-08 | Task 4 R22 expects no production diff, while `61af13c` changes `pub const` to private `const`. | Task 4 adherence accepts the existing Planner-authorized simplification trace. The canonical value/behavior is unchanged at 300 ms; V97 is closed as PASS with the visibility-only diff recorded. |
| C-09 | Task 1 FE-Q2 test warnings remain as a recorded optional deferral. | Non-blocking quality carry-over only. Task 5 performs no opportunistic source cleanup; any later change requires its own authorized step. |

**Unresolved contradictions between the per-task specifications: none after the explicit
supersessions and accepted dispositions above.** Q1, the optional FE-Q2 cleanup, and the documented
clippy `--all-targets` harness limitation are known carry-overs, not contradictory UI contracts.

## 6. Task 5 consolidated verification and completion criteria

The later Cycle D sub-step **4.5a** must produce
`.kilo/plans/20261213-wave3-consolidated-frontend-verification.md` and must:

1. Index V36–V101 against the three per-task reports, incorporate all three adherence
   dispositions, and avoid presenting already resolved Task 1/Task 2+3 failures as current.
2. Report any actual consolidated spec-to-implementation difference with exact evidence. It must
   not silently repair a discrepancy or broaden Task 5 into application implementation.
3. Run a **fresh** container gate, after Alpine `vm_status`, exactly:

   ```sh
   docker compose -f /multi-time-counter/docker-compose.yml run --rm rust sh scripts/dev-checks.sh
   ```

   Completion requires exit code **0** and `ALL CHECKS PASSED`; record the test count and log path.
   Exit code is authoritative if cargo stderr capture is incomplete. Do not run host-side Cargo.
4. Verify documentation is current: `.agent/project-structure.md` and
   `.agent/project-info/architecture.md` must reflect the backdating modules, info window/state/
   details/lifecycle-test modules, `ActionDrain`, generalized debounce keys/tests, details-update
   persistence path, final style/sizing decisions, frame/repaint/clock rules, and accepted module
   boundaries. `docs/egui-ui-conventions.md` must remain consistent with them. Update documentation
   only where that check finds staleness; no preemptive rewrite is authorized by this spec.
5. Include section 4 as the consolidated pending-operator register and keep Windows cross-build,
   GUI, accessibility, and restart evidence separate from static/container evidence. Overall
   runtime acceptance remains open until those items have recorded operator results; lack of a GUI
   run must not be reported as a pass.
6. Confirm Task 5 stays within specification/verification/documentation scope: no application
   behavior change, new dependency, schema migration, Q1 repair, harness redesign, global install,
   TODO completion marking, merge, or push is performed by the front-end specialist.

### Completion gate summary

- **Traceability:** all 66 V-items and all accepted amendments/dispositions indexed.
- **Container:** fresh prescribed harness exits 0 with `ALL CHECKS PASSED`.
- **Docs:** project structure, architecture, and egui conventions accurately describe the final wave.
- **Operator evidence:** one deduplicated checklist with explicit pending/recorded results; no
  static/container substitution for Windows runtime acceptance.
- **Scope:** this 4.1a step creates only this consolidated specification. The consolidated 4.5a
  report, any necessary docs updates, harness execution, operator validation, and later workflow
  steps remain separate assigned work.
