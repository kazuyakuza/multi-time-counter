# Task 5 Front-end Technical Specification — Pause all in the Running List

- **Workflow step:** 4.1a only
- **Date:** 2026-12-14
- **Authority:** `.agent/todos/20261214/20261214-todo-1.md`, Task 5 only
- **Related decision:** `.kilo/plans/20261214-operator-feedback-batch.md`, decision 6 and the Q1 risk note
- **Status:** normative implementation specification, including the user-approved full Q1 amendment in R17–R24
- **Amendment approved:** 2026-12-14 — rework `update()` so every accepted timer/list mutation classified in R18 receives an immediate follow-up render

## Amendment precedence

The user approved the **full Q1 fix**, superseding Q1-A1. R17–R24, V27–V36 and OP-T5-9 below supersede every conflicting Q1-A1 reference in the earlier sections, including the two production-file rows that originally prohibited dispatcher/shell changes, the Q1-specific parts of R10–R11 and R14–R16, V14–V15/V26, and OP-T5-7. R1–R16, V1–V26 and OP-T5-1..8 are otherwise retained unchanged for audit; their Pause-all requirements remain binding. The original Q1-A1 text is historical and MUST NOT be implemented.

## 1. Scope and technical baseline

Task 5 adds one always-present `Pause all` button to the Running tab. An accepted click pauses every timer that is RUNNING in the click-time in-memory snapshot. Paused and stopped timers are not targeted.

| Concern | Fixed baseline |
|---|---|
| Application | TempusDeck, native Windows desktop; no web frontend |
| Language | Rust 1.99.1, edition 2021 |
| GUI | `eframe`/`egui` 0.31.1, immediate mode |
| Persistence | Existing SQLite `TimerRepository::apply_transition`; no schema or SQL change |
| TypeScript/CSS/routing/network API | Not applicable |
| State/rendering | egui-free `AppState` and `ActionDrain`; thin egui renderers; deferred `TabAction`s |
| Styling | Existing Button text style, default egui colors/fonts/theme, existing spacing tokens |
| Validation | Container-only formatter/compiler/tests/clippy after implementation; Windows GUI checks are operator-run |

The following existing behavior remains binding except for an expressly approved Q1-A1 amendment:

- The Running tab renders one merged running-plus-paused list, newest creation id first. Pause/resume never reorders cards.
- UI actions are queued and drained after cards, info windows, and the History restore modal. Renderers never mutate `AppState` or the repository directly.
- Every `Apply` reads its own drain-time `now_unix()`, performs its own persisted transition, reloads state, and synchronizes info windows.
- The sole periodic repaint remains the post-drain 250 ms `request_repaint_after`, guarded by `has_running_timers()`.
- Window geometry, native resizing, orientation, frozen sizing constants, and all unrelated tabs remain unchanged.

## 2. Fixed design decisions

1. **Use the existing RUNNING-only source:** `AppState::running_timers()` already returns only RUNNING timers. Do not add an accessor and do not filter the merged active view.
2. **Reuse the existing action path:** queue one existing `TabAction::Apply { timer_id, action: TimerAction::Pause }` per captured RUNNING id. Do not add `PauseAll`, a bulk repository method, or a bulk transaction.
3. **Deterministic queue order:** queue ids in `running_timers()` slice order. The current repository query is `ORDER BY id`, so this is ascending persisted creation id, not the visual newest-first card order. Action order does not reorder cards.
4. **Independent global debounce:** add a dedicated optional-instant Pause-all gate beside creation and the two History Restore gates. Do not use a sentinel timer id and do not mark each timer's transition gate.
5. **Thin-button extraction:** put the new renderer in `pause_all_button.rs`. This avoids pushing the current 178-line `tabs.rs` over the 200-line cap and keeps `app_state.rs` untouched at 199 lines.
6. **Q1 is explicit:** Pause all reaches the same last-RUNNING-to-no-RUNNING post-drain path as Q1. R10 proposes the smallest coherent update-arrangement amendment; no local or silent repaint workaround is permitted.

## 3. Component and module contracts

### 3.1 Production file responsibilities

| File | Required responsibility |
|---|---|
| `src/app/pause_all_button.rs` **new** | Thin egui renderer and click-time id capture. Own no persisted/session state, repository, clock, or domain mutation. |
| `src/app/tabs.rs` | Place `New timer` then `Pause all` in one wrapping action row after the initial-time input and before the Running scroll area. Keep `TabAction` unchanged. |
| `src/app/debounce.rs` | Add the independent Pause-all global 300 ms gate using the existing injected `Instant` clock and `DEBOUNCE_WINDOW`. |
| `src/app/action_drain.rs` | No production dispatcher change. Declare the new Pause-all drain integration test module only. |
| `src/app/tempus_deck_app.rs` | No change in the baseline. If and only if Q1-A1 is planner-approved, add the exact immediate follow-up repaint in R10. |
| `src/app/mod.rs` | Privately declare `mod pause_all_button;`; do not publicly re-export it. |
| `src/app/app_state.rs` | Unchanged. Reuse `running_timers()` and `has_running_timers()` as already defined. |
| `src/app/style.rs` | Unchanged. No new style token is needed or allowed. |
| Domain/persistence/boot/window modules | Unchanged. |

### 3.2 `PauseAllButton` parameter object

Create a `PauseAllButton<'a>` parameter object containing exactly:

- `running_timers: &'a [StoredTimer]` — the existing RUNNING-only in-memory slice;
- `debounce: &'a mut DebounceClock`;
- `actions: &'a mut Vec<TabAction>`.

Expose only a renderer entry point such as `show(&mut self, ui: &mut egui::Ui)`. Local helper names are flexible only where behavior is unchanged. Do not grow `TabView` or pass additional positional state through the shell.

A named two-argument helper must compute the compound enabled predicate from `has_running_timers` and `pause_all_gate_open`; do not embed a multi-section boolean condition in an `if` statement.

## 4. Normative requirements

### R1 — Exact Running-tab placement and presence

- Keep the initial-time input row first, followed by the existing `INITIAL_TIME_ACTION_SPACING` vertical gap.
- Replace the standalone New-timer placement with one `ui.horizontal_wrapped` action row containing `New timer` first and `Pause all` second.
- Keep that entire action row outside the Running card `ScrollArea`; only cards and the exact `No active timers.` empty label remain inside it.
- Render `Pause all` whenever the Running tab is rendered, including empty and paused-only sessions. Lack of RUNNING timers disables it; it never hides it.
- History and Settings receive no Pause-all control. No inner heading, confirmation dialog, count label, progress label, or new empty-state text is added.

### R2 — Button label, enabled state, and accessibility

- Use an ordinary full-word `egui::Button::new("Pause all")` with exact visible text `Pause all`.
- Compute `has_running_timers` as `!running_timers.is_empty()` and `pause_all_gate_open` as `debounce.allow_pause_all()`.
- Render through `ui.add_enabled(pause_all_enabled(...), button)`. The button is enabled only when both inputs are true.
- Disabled visuals are the default `add_enabled` visuals: no custom color, opacity, frame, font, tooltip-only explanation, or hand-drawn disabled state.
- The visible full-word label is the accessible name. Retain standard egui Tab focus and Enter/Space activation. Do not add an icon-only variant or a required tooltip.
- On an accepted click, call `mark_pause_all_used()` before queueing actions, matching the established allow → render → mark → queue order.

### R3 — Click-time RUNNING snapshot and exact queued actions

- Construct `PauseAllButton` from `app_state.running_timers()`, never `active_timers_newest_first()`, `paused_timers()`, or `stopped_timers()`.
- Perform no id collection or allocation on ordinary frames. On an accepted click only, copy the ids from the RUNNING slice into a click-local `Vec<i64>` in slice order.
- Append exactly one `TabAction::Apply { timer_id, action: TimerAction::Pause }` per copied id, preserving that order. Extend the existing queue at the button's click point; do not sort the queue afterward.
- Already-paused and stopped ids are absent from the source slice and therefore receive no queued action, transition timestamp, state update, or new event from Pause all. Existing per-Apply canonical reloads may refresh their in-memory snapshots as usual; “untouched” means no lifecycle mutation.
- A timer created by an earlier queued Create action in the same frame is not in the pre-render click snapshot and is not included. This follows the requirement to pause timers RUNNING at click time.
- Do not introduce a `TabAction::PauseAll` variant, store `StoredTimer` clones in actions, capture a drain-time id list, or derive the list after earlier actions have mutated state.

### R4 — Queue interaction and stale-action behavior

- Pause-all actions retain normal queue order relative to other actions. Because Running creation controls render before cards, its actions precede card actions queued later in that frame.
- Each `Apply` is independent. A later per-card action for the same id can therefore encounter a state changed by an earlier Pause-all action; no extra cross-gate or deduplication mechanism is added.
- The current drain does **not** silently no-op an unknown or invalid transition. `TimerRepository::apply_transition` loads the timer and dispatches the domain transition inside a transaction. Unknown ids and Paused/Stopped + Pause return an error and roll back that timer's transaction.
- For such an error, the existing `ActionDrain::drain_apply` performs one defensive reload and info-window synchronization, then the outer drain loop continues with subsequent actions. Preserve this behavior.
- Consequently, if a timer was stopped or paused between click and its turn in the drain, the stale Pause records no Pause event and does not prevent later valid Pause actions from running. There is no all-or-nothing bulk rollback and no new error widget.
- Successful timers keep their earlier successful pauses even if another id fails. Do not turn this into a new bulk atomicity contract.

### R5 — Per-timer persistence and state/list behavior

- Reuse `ActionDrain::drain_apply` unchanged for every queued action.
- Each successful Pause reads one drain-time `now_unix()`, calls `AppState::apply`, persists the state update and one Paused event in the existing transaction, and reloads the canonical lists before the next action.
- Pause timestamps are per-action drain timestamps; do not invent one shared Pause-all timestamp or move clock reads into the renderer.
- Already-paused timers retain their complete prior event list and persisted values. Every newly paused timer has exactly one new Paused event for the accepted batch unless a separate user action is also queued.
- Open info windows refresh through the existing per-Apply synchronization and remain open with dirty drafts preserved.
- The merged active list remains creation-id descending and retains every still-active card in place. Pause all must not sort, rebuild, clone, or merge lists in the renderer.

### R6 — AppState accessor decision and line-cap strategy

- `running_timers()` is the authoritative accessor for this feature. It is backed by `TimerRepository::list_by_state(TimerState::Running)` and the running/paused SQL query `ORDER BY id`.
- `StoredTimer::timer().state()` could filter the merged view, but that alternative is rejected: it adds unnecessary per-click filtering and makes the source less explicit.
- Add no AppState method, field, test declaration, import, or documentation edit in production code. The 199-line `app_state.rs` therefore remains unchanged and below the cap.
- Put all new egui rendering in the new private `pause_all_button.rs`; `tabs.rs` receives only its import, the wrapping-row composition, and the parameter-object construction.
- Do not extract AppState, alter field visibility, compress unrelated code, or add a `running_count` cache.

### R7 — Independent Pause-all debounce gate

- Add `pause_all_last_used: Option<Instant>` to `DebounceClock`, initialized to `None` in both `new()` and the test-only `with_now_fn()`.
- Add `allow_pause_all(&self) -> bool` and `mark_pause_all_used(&mut self)` using the existing `gate_open` and injected `now_fn` pattern.
- Keep `BUTTON_DEBOUNCE_MS` private and exactly 300 ms; reuse `DEBOUNCE_WINDOW` for Pause all.
- This is a new global optional-instant gate, not a new `DebounceAction` variant and not `(0, Transition(Pause))` or another sentinel key.
- Marking Pause all must not close the creation, History Restore prompt, History Restore confirm, per-timer Transition, OpenInfo, SaveDetails, or RemoveHistoryTimer gates. Marking any of those must not close Pause all.
- Do not mark each paused timer's per-timer Transition gate. Their independent behavior remains as before.

### R8 — Styling, responsive behavior, and native layout

- Use the existing Button text style (16 points), default egui theme/colors/fonts, and default wrapping-row item spacing.
- Reuse the existing vertical `INITIAL_TIME_ACTION_SPACING`; do not reuse the History-specific token and do not add a Pause-all spacing constant.
- At normal width, New timer and Pause all share one row. At constrained width, `horizontal_wrapped` may place Pause all on the next line; no custom breakpoint or fixed button width is introduced.
- Long Running lists keep the action row reachable outside the scroll region. Pause all causes no native auto-resize and no change to window-size estimates or minimums.
- No web breakpoints, CSS, routing, async loading state, spinner, toast, network call, or new error surface applies.

### R9 — Q1 evidence, observed-status limit, and Pause-all impact

The source and issue register establish the following, and the implementation plan must preserve these distinctions:

1. **Documented Q1 symptom:** the Wave 2 consolidated verification records that paused-only → Stop once → idle **may** leave the stopped card visible until another interaction. It is explicitly **NOT runtime-reproduced** and remains OPEN/ESCALATED. It must not be described as confirmed observed runtime behavior.
2. **Static frame order:** `TempusDeckApp::update` renders tabs and info windows before draining actions. Therefore the click frame has already rendered the pre-click state when Stop or Pause all is drained.
3. **Static cadence:** after the drain, `request_repaint_after(250 ms)` runs only if `has_running_timers()` is true. Paused-only Stop starts and ends with no RUNNING timers, so that click frame adds no periodic follow-up. Pause all on a running-only session ends with no RUNNING timers and likewise adds no periodic follow-up.
4. **Next-frame rendering:** if egui supplies another frame for any reason, it reads the already-reloaded `AppState` and renders the new Paused/Stopped membership. Static inspection does not establish that mutating `AppState` after rendering, by itself, guarantees such a frame.
5. **Pause-all conclusion:** Pause all is exposed to the same potential stale-frame path whenever no previously scheduled/input-driven frame follows. A previously running session normally has repaint cadence before the click, but this static review cannot prove that an outstanding request always survives and produces the required follow-up. Runtime confirmation remains necessary.
6. **Scope limit:** this 4.1a step runs no Windows GUI test and does not fix Q1. It records the direct interaction and proposes Q1-A1 below for planner adjudication.

### R10 — Q1-A1 proposed minimal planner-approved repaint amendment

**Recommended disposition:** planner should explicitly approve this amendment in the Task 5 4.1b plan, because the required N-`Apply` design intentionally has no Pause-all variant to special-case and otherwise the new button inherits the Q1 visual risk.

If approved, implement exactly this update-arrangement change and no broader repaint redesign:

1. Before moving the frame's action vector into `drain_actions`, compute whether it contains at least one `TabAction::Apply` using a read-only iterator/`matches!` predicate.
2. Drain the actions unchanged.
3. Immediately after the drain, if that captured predicate is true, call `ctx.request_repaint()` exactly once.
4. Then execute the existing `has_running_timers()` → `request_repaint_after(250 ms)` block unchanged.

This is one immediate follow-up request for a frame containing any lifecycle Apply, not a periodic repaint. It covers Pause all and ordinary Pause/Resume/Stop, including the documented paused-only Stop Q1 path and stale/defensive-reload outcomes. It deliberately does not broaden to Create, OpenInfo, SaveDetails, History Remove/Restore, a blanket every-frame repaint, a timer/thread, or a new paused-only cadence.

Approval consequences and boundaries:

- The 4.1b plan must name Q1-A1 as an approved amendment to the prior “no Q1 fix” constraint; otherwise its inclusion is prohibited.
- Without approval, leave `tempus_deck_app.rs` unchanged and do not substitute `ui.ctx().request_repaint()`, a Pause-all-only flag, a new TabAction, a changed drain return type, or any other workaround.
- Without Q1-A1, persistence tests may pass, but OP-T5-7 remains a possible stale-frame failure and Task 5 must not claim that visual acceptance item as satisfied.
- With Q1-A1, Q1 may be reported only as “amendment implemented; Windows operator verification pending” until OP-T5-7 actually runs. Do not claim runtime resolution from static analysis or container tests.

### R11 — Repaint and debounce-expiry invariants

- Apart from an approved Q1-A1 immediate request, add no repaint call and change no repaint interval or guard.
- Keep exactly one periodic `request_repaint_after` call site after the drain.
- Do not add periodic repaints merely to show Pause-all debounce expiry. In a paused-only/empty session, gate expiry becomes visible on a later supplied frame, consistent with existing policy.
- Q1-A1 requests one follow-up for lifecycle correctness; it does not schedule a 300 ms gate-animation repaint and does not make paused/stopped sessions self-scheduling.

### R12 — Required egui-free Pause-all drain integration tests

Add `src/app/action_drain_pause_all_tests.rs` and `src/app/action_drain_pause_all_test_helpers.rs` through separate `#[cfg(test)] #[path]` declarations from `action_drain.rs`. The helper module owns the local in-memory repository/sources/state fixtures plus small create/transition/event lookup helpers; the test module imports those helpers and owns only the scenarios/assertions. Use real in-memory SQLite and real `AppState`, `InfoWindows`, `InitialTimeDraft`, and `HistoryRestoreDialogState`, following the existing drain History fixture pattern without modifying those History tests. Both new files must stay at or below 200 lines and every test/helper body at or below 50 lines. Add these scenarios:

1. **`pause_all_batch_pauses_only_running_and_persists_each_pause`** — create three timers in ascending id order; pause the middle one before the batch; save its event list and the merged active-id order. Build the action vector from the pre-drain `running_timers()` ids in slice order exactly as R3 requires, then drain it. Assert no RUNNING timers remain, all three ids are Paused, the pre-paused timer's events are exactly unchanged, each newly paused timer has one appended Paused event in its reloaded state, `has_running_timers()` is false, and active order is unchanged newest-first.
2. **`empty_pause_all_batch_is_noop`** — with no RUNNING timers but at least one already-paused and one stopped timer, capture active/stopped ids and all event lists, drain an empty action vector, and assert identical ids/events and zero RUNNING timers. Also cover the completely empty state without adding a second large test.
3. **`stale_pause_after_stop_reloads_and_batch_continues`** — create two RUNNING timers; drain Stop(A), Pause(A), Pause(B), Pause(B) in that order to model stale and duplicate actions. Assert A is Stopped with no Paused event, B is Paused with exactly one Paused event, and processing continued after both invalid Pause attempts. This verifies the established error/reload behavior rather than asserting a silent no-op.

The first test's action construction proves the drain contract for the R3 batch; static verification must separately prove that the actual button builds the same actions. Renderer pixels and real click delivery remain operator evidence.

### R13 — Required debounce tests

Extend `src/app/debounce_tests.rs` with the existing fake `Instant` clock:

1. **`pause_all_gate_has_the_same_300ms_window`** — initially open; after `mark_pause_all_used`, closed at 299 ms and open at 300 ms.
2. **`pause_all_gate_is_independent_of_other_gates`** — marking Pause all leaves creation, both Restore gates, Transition(Pause), OpenInfo, SaveDetails, and RemoveHistoryTimer open. Then iterate an array of marking closures for each of those seven other gates with a fresh fake clock per closure and assert Pause all remains open after every mark. This fixed closure-array structure keeps the test below 50 lines and `debounce_tests.rs` below 200 lines.

All existing debounce and ticking tests remain unchanged and must pass. The existing paused ticking test already confirms that paused timers do not satisfy `has_running_timers()`; the new drain test adds the all-paused batch assertion.

### R14 — Performance, file limits, and automated gate

- Ordinary frames add only an emptiness check and one gate predicate. No per-frame id vector, DB query, timer clone, filter, sort, or list rebuild is introduced.
- An accepted click is O(R) in the number of RUNNING timers for id/action capture. Drain cost intentionally reuses R independent existing Apply/reload cycles; do not optimize it into a bulk SQL operation in this task.
- `tabs.rs`, `debounce.rs`, `action_drain.rs`, and an amended `tempus_deck_app.rs` must remain at or below 200 lines. Every new source/test file and every other touched source file must also satisfy the cap.
- Every function/test body stays at or below 50 lines; nesting follows the max-depth rule; parameter objects prevent argument growth; private-by-default visibility is preserved.
- No dependency, schema, SQL statement, settings record, checkpoint, boot, shutdown, or version change is introduced.
- After implementation, run the complete existing gate inside the Alpine VM, calling `vm_status` first:

```text
docker compose -f /multi-time-counter/docker-compose.yml run --rm rust sh scripts/dev-checks.sh
```

Required result: exit code 0 and `ALL CHECKS PASSED`. The host must not run Cargo. No gate is run during this 4.1a specification step.

### R15 — Documentation and scope boundaries

During the later documentation step, update only directly affected material:

- `docs/egui-ui-conventions.md`: Pause-all placement, RUNNING-only click snapshot and ascending-id action order, independent gate, per-Apply persistence/stale behavior, test placements, and either unchanged Q1 status or the expressly approved Q1-A1 semantics.
- `.agent/project-structure.md`: new button renderer and drain tests, changed Running action row, and new gate.
- `.agent/project-info/architecture.md`: the same data-flow/repaint facts, without presenting operator-pending GUI behavior as proven.

Do not implement or modify History Remove/Restore behavior, window sizing, card restyle, titles/order, Settings, orientation, close/crash Pause-all behavior, checkpointing, version policy, roadmap/brief/product content, dependencies, or unrelated TODO tasks. Do not fix Q1 beyond the exact planner-approved Q1-A1 scope.

### R16 — Operator evidence is mandatory for visual claims

- Add OP-T5-1 through OP-T5-8 from section 6 to the Task 5 verification report with initial status PENDING.
- Container success is evidence for logic/compilation only, never for button placement, disabled visuals, keyboard behavior, immediate frame delivery, or Q1 resolution.
- Record Q1-A1 approval status and actual observed Pause-all/Stop follow-up behavior explicitly; do not hide a reproduced stale frame or patch it during validation.

## 5. Verification matrix

The 4.5a verifier must record PASS/FAIL with file/line or test-log evidence. GUI-only items remain operator evidence.

| ID | Requirement | Acceptance evidence |
|---|---|---|
| V1 | R1 | Running layout is initial-time row → existing gap → wrapping `New timer`, `Pause all` row → scroll list; control is always present and outside scrolling. |
| V2 | R2 | Exact `Pause all` label, ordinary Button style, named compound enabled predicate, `add_enabled`, default disabled visuals, and standard keyboard/accessibility behavior are present. |
| V3 | R3, R6 | Button reads existing `running_timers()` only; no merged-view filter, new AppState accessor, or AppState production edit exists. |
| V4 | R3 | Ids are copied only on accepted click and queued in RUNNING slice order as exactly one Apply(Pause) per id; no PauseAll variant or StoredTimer payload exists. |
| V5 | R3–R4 | Paused/stopped timers receive no batch action; same-frame creation is excluded; actions extend the queue without later sorting or deduplication. |
| V6 | R4–R5 | Existing drain/repository error and continue behavior is unchanged; stale actions record no event and successful earlier actions are not rolled back. |
| V7 | R5 | Each success uses one drain-time clock read and existing persisted Apply/reload/info synchronization; no shared timestamp or bulk persistence path exists. |
| V8 | R5, R12 | Mixed-state integration test proves only RUNNING ids pause, pre-paused events remain unchanged, each target gains one persisted Paused event, and active order is stable. |
| V9 | R6 | `app_state.rs` remains unchanged at ≤200 lines; thin-button extraction keeps `tabs.rs` ≤200 lines without visibility/cap workarounds. |
| V10 | R7, R13 | Dedicated optional-instant Pause-all gate has 299/300 ms coverage, uses no sentinel, and is independent of every existing global/timer gate. |
| V11 | R2, R7 | Accepted click follows allow → render → mark global gate → queue; Pause all does not mark per-timer Transition gates. |
| V12 | R8 | No new style token or frozen sizing change exists; existing Button/spacing/theme are used and narrow layout wraps without auto-resize. |
| V13 | R9 | Spec/plan/report distinguishes the unreproduced Q1 hypothesis from static facts and identifies Pause-all's equivalent no-running post-drain path honestly. |
| V14 | R10 | Q1-A1 appears only with explicit planner approval and matches the exact pre-drain Apply predicate → drain → one immediate repaint → existing running-only cadence arrangement. |
| V15 | R10–R11 | No unapproved/local repaint workaround or broader action/repaint redesign exists; no new periodic paused/stopped repaint or gate-expiry timer exists. |
| V16 | R12 | Empty-batch test proves no state/event change with paused/stopped rows and with a completely empty state. |
| V17 | R12 | Stale-after-stop/duplicate integration test proves rollback/no extra events and continuation to later valid actions. |
| V18 | R12 | New drain tests use real in-memory SQLite without an egui context; actual renderer action construction is also statically checked against R3. |
| V19 | R13 | Both named debounce scenarios and every pre-existing debounce/ticking test pass. |
| V20 | R14 | Ordinary frames perform no new allocation/DB read/clone/sort; click capture is O(R), and drain reuses the existing per-Apply path. |
| V21 | R14 | Every touched/new source file is ≤200 lines, methods/tests ≤50 lines, and depth/argument/privacy rules hold. |
| V22 | R14 | Container gate exits 0 with `ALL CHECKS PASSED`; no host Cargo command was used. |
| V23 | R14–R15 | No dependency/schema/SQL/settings/boot/exit/version or unrelated task change appears. |
| V24 | R15 | Only directly affected conventions, structure, and architecture documentation change during the documentation step. |
| V25 | R1–R8 | OP-T5-1 through OP-T5-6 and OP-T5-8 are carried with honest PENDING/results, not inferred from container success. |
| V26 | R9–R11, R16 | OP-T5-7 records Q1-A1 approval and actual Pause-all plus paused-only Stop immediate-follow-up results without claiming unverified resolution. |

## 6. Operator checklist additions

All items are **PENDING** by definition in this specification and require a real Windows GUI pass.

### OP-T5-1 — Placement, presence, and disabled state

Open Running with no timers and with only paused timers. Confirm the initial-time row remains first, then one action row has `New timer` before `Pause all`, above the card scroll region. Confirm `Pause all` remains visible but uses normal disabled visuals in both cases and cannot be clicked. Confirm History and Settings have no Pause-all button.

### OP-T5-2 — Mixed-state bulk behavior and existing paused timers

Create at least three timers and pause one, noting its pause/resume event history in Info. Click `Pause all`. Confirm every previously RUNNING card becomes Paused, the already-paused card remains Paused without a duplicate/new Pause event, stopped cards remain only in History, and no confirmation or extra dialog appears.

### OP-T5-3 — Per-timer persistence and restart durability

With several RUNNING timers, click `Pause all`, inspect each timer's Info event list, and confirm one Paused event per previously RUNNING timer with valid timestamps. Close and reopen the app. Confirm all timers remain Paused, their event histories remain correct, and no already-paused/stopped timer gained an event.

### OP-T5-4 — Debounce and duplicate prevention

Rapidly double-click `Pause all` in separate trials. Confirm only one batch is accepted and no timer receives duplicate Pause events. Confirm the button renders disabled during its established 300 ms gate on supplied frames. In the resulting paused-only session, do not demand periodic re-enable animation; use a later normal interaction/frame and confirm the gate predicate has reopened.

### OP-T5-5 — Gate independence

Immediately after Pause all, confirm creation, per-timer Resume/Stop/Info, and History Restore are not blocked beyond their own independent gates. Repeat in reverse: use New timer, a per-timer action, and History Restore gates separately and confirm each does not independently trigger the Pause-all gate. Check that Pause all does not disable all per-timer buttons as a side effect.

### OP-T5-6 — Stable order, info windows, and responsive reachability

Use a long mixed list with an open Info window containing unsaved name/comment edits. Confirm Pause all keeps every active card in its previous newest-first position, leaves the Info window open with drafts intact, and refreshes its state/event snapshot. Narrow the window so the action row wraps, scroll the long list, and confirm both creation controls remain reachable outside it and the native window does not auto-resize.

### OP-T5-7 — Q1-A1 immediate follow-up verification

Record whether Q1-A1 was explicitly planner-approved. With only RUNNING timers, click `Pause all` once and leave the app completely idle: every card must show Paused on the immediate follow-up render without another mouse/keyboard interaction. Then reproduce the carried Q1 case with a paused-only session: click Stop once and leave idle; the card must disappear from Running without another interaction. Repeat after pausing the last RUNNING timer individually. If any stale frame reproduces, record it and do not patch during validation. Without Q1-A1 approval, report the known risk rather than claiming this item passed.

### OP-T5-8 — Regression and accessibility

Navigate to `Pause all` with Tab and activate it with Enter and Space in separate trials. Confirm the accessible/visible name is the full label and focus/disabled behavior matches other standard buttons. Recheck ordinary New timer creation, individual Pause/Resume/Stop, History Remove/Restore, stable ordering, exact empty labels, and running-only ticking for regressions.

## 7. Approved full Q1 amendment

### R17 — Root cause, egui 0.31.1 semantics, and selected approach

The root cause is the current frame arrangement, not timer persistence:

1. `update` renders the CentralPanel/cards, then the currently open info windows, then the History restore modal. All three can append to one frame-local action vector.
2. Only after those renderers finish does `ActionDrain::drain` mutate/reload `AppState` or UI-session state. The click frame therefore paints pre-drain timer/list state.
3. The only application-scheduled follow-up is the post-drain `request_repaint_after(250 ms)`, guarded by post-drain `has_running_timers()`. A paused-only Stop and a Pause-all batch that pauses the last RUNNING timer both leave that predicate false.
4. Another input, platform paint event, animation, or previously outstanding egui request may supply a later frame, but none is guaranteed by this app arrangement. If none arrives, the drained state remains invisible despite being persisted/reloaded.

The exact egui 0.31.1 contract is normative evidence: [`Context::request_repaint`](https://docs.rs/egui/0.31.1/egui/struct.Context.html#method.request_repaint) issues another frame right after the current one when called at least once in that frame; repeated calls still issue only one repaint. [`request_repaint_after`](https://docs.rs/egui/0.31.1/egui/struct.Context.html#method.request_repaint_after) requests a frame after at most the supplied delay, may run sooner, and uses the smallest requested delay.

Evaluate and fix the approaches as follows:

- **(a) Repaint for any drained action — REJECTED.** It would repaint for unknown/idempotent/no-op actions and for the expressly excluded OpenInfo/SaveDetails actions, violating R18/R20.
- **(b) Return an accepted-change flag from the drain — SELECTED.** It keeps the existing single post-render drain and queue semantics, adds one guarded immediate request, distinguishes accepted mutations from no-ops, and cannot self-sustain a repaint loop.
- **(c) Move the whole drain before rendering — REJECTED.** The current vector is created and populated during that same render. Draining it earlier would require a cross-frame queue, delay current click actions, and still need a scheduled frame; it does not solve the visibility guarantee by itself.
- **(d) Hybrid/reordered/multiple drains — REJECTED.** Splitting rendering and draining could make some session windows visible earlier, but it is a broader immediate-mode restructure and still cannot render post-render SaveDetails results in the same pass without changing renderer mutation semantics. It is outside this Task 5 amendment.

### R18 — `ActionDrain` accepted-change result contract

Change `ActionDrain::drain` to return a `bool` named `repaint_required` at call sites, and propagate it from `TempusDeckApp::drain_actions`. Accumulate the per-action results with logical OR in queue order; never short-circuit the drain and never pre-scan action variants. An empty vector returns `false`.

The flag is a **repaint-classification result**, not a claim that no excluded UI-session state changed. Its exact matrix is:

| Drained action/outcome | Contribution |
|---|---|
| `CreateTimer` whose existing create/save/reload operation returns `Ok(())` | `true` |
| Rejected/failed `CreateTimer` | `false` |
| `Apply` whose existing transition/reload operation returns `Ok(())` | `true` |
| Unknown, stale, invalid, or otherwise failed `Apply` | `false` |
| `RemoveHistoryTimer` when `remove_history_timer` returns `true` because a visible row moved | `true` |
| Repeated/unknown/no-row-moved `RemoveHistoryTimer` | `false` |
| `RestoreRemovedHistoryTimers` when the pre-drain removed count is nonzero | `true`, even if the existing ignored reconciliation reload fails after the in-memory restore |
| Empty-temp `RestoreRemovedHistoryTimers` | `false` |
| `OpenInfo`, whether accepted, idempotent, or unknown-id | Always `false` |
| `SaveTimerDetails`, whether success or failure | Always `false` |
| `OpenHistoryRestoreDialog`, whether it opens, is already open, or rejects zero count | Always `false` |

Create/Apply acceptance is determined from their existing `Result` after the established synchronization/defensive-error behavior; do not change persistence error handling to infer a different flag. Remove acceptance reuses its existing returned `bool`. Restore acceptance reads `removed_history_timer_count()` immediately before dismissal/restore. Every existing action still executes, existing info synchronization remains in the same order, and no `TabAction`, `AppState`, repository, SQL, or clock contract changes.

### R19 — Exact shell wiring and formally amended repaint call-site rule

Keep the render → one drain order unchanged. Replace the unit-returning shell drain call with this exact policy sequence:

1. Capture `repaint_required` from the completed drain.
2. If `repaint_required` is true, call `ctx.request_repaint()` exactly once.
3. Then run the existing independent `has_running_timers()` → `request_repaint_after(Duration::from_millis(TICK_INTERVAL_MS))` block unchanged.

This formally amends the former one-call-site rule. The shell now has exactly TWO application repaint call sites, both post-drain: one immediate request guarded only by the R18 result and one periodic request guarded only by RUNNING timers. Renderers and `ActionDrain` remain egui-free and request no repaint. Do not use `request_discard`, a timer/thread, an unconditional request, a Pause-all-only predicate, or an action-variant pre-scan.

### R20 — Mandatory exclusions and precise info/modal visibility facts

The no-repaint exclusions are deliberate and must not be “fixed” locally:

- `OpenInfo` is drained only after `show_info_windows` has iterated the previously open sessions. A newly opened info session is therefore **NOT rendered in the click update**. With no RUNNING timer and no other egui-supplied frame, this amendment does not guarantee when that new window becomes visible.
- `SaveTimerDetails` is queued while an info window renders and is drained after that render. Its post-drain canonical drafts, persisted card/title values, snapshot, or inline failure are not repainted by this amendment merely because Save ran; a later supplied frame presents them.
- `OpenHistoryRestoreDialog` likewise opens shell dialog state after the modal renderer has already skipped a closed dialog. It contributes no immediate repaint, including the nonzero-count case.

These exclusions do not set the R18 flag even when they mutate session/persisted details state. The immediate-visibility claim and Q1 closure apply only to the four accepted timer/list classes in R18, not to OpenInfo, SaveDetails, or dialog-opening behavior. Do not reorder info windows/modal, add a second drain, or document these excluded actions as same-frame rendered.

### R21 — No-busy-loop, cadence, clock, and performance proof

- An accepted R18 action in frame N requests one immediate frame N+1. With no new input, N+1 starts with a new empty action vector, so its drain returns `false` and cannot request another immediate frame.
- If N+1 has no RUNNING timers, it also requests no periodic repaint. A paused/stopped/empty idle frame with no input therefore requests ZERO application repaints.
- If RUNNING timers remain, N+1 requests only the established 250 ms cadence. The immediate request does not replace or multiply that cadence.
- Excluded/no-op actions never request an immediate repaint; when RUNNING timers exist, the independent periodic request still occurs as before.
- Add no periodic repaint for debounce expiry and no repaint in ordinary empty/action-free frames.
- Preserve exactly one display `now_unix()` per frame plus one per drained Create/Apply. The flag adds only in-memory outcome reads/boolean OR operations and no DB query, timer clone, allocation over timer ids, or additional clock read.

### R22 — Required egui-free accepted-change test matrix

Add `src/app/action_drain_repaint_tests.rs` through a `#[cfg(test)] #[path]` declaration from `action_drain.rs`. Put reusable local in-memory fixtures in `src/app/action_drain_repaint_test_helpers.rs`, declared as a nested `#[path]` test helper from the repaint test file. Use real `AppState`, SQLite, `InfoWindows`, `InitialTimeDraft`, and `HistoryRestoreDialogState`; no egui context. Keep the R12 Pause-all test/helper modules and every pre-existing drain test unchanged except for compatibility with the new returned value.

Cover at least these scenarios, with each test/helper body ≤50 lines and each new file ≤200 lines:

1. `accepted_create_and_apply_require_repaint`: successful Create and successful Pause each return `true` and perform their existing persisted mutation.
2. `rejected_create_and_stale_apply_do_not_require_repaint`: invalid Create segments and a duplicate/stale Pause each return `false`; no unintended event is recorded.
3. `remove_and_restore_report_actual_acceptance`: first Remove is `true`, repeated Remove is `false`, nonempty Restore is `true`, and a second empty Restore is `false`.
4. `open_info_never_requires_repaint`: a known id returns `false` while asserting that its session did open; unknown and idempotent opens also return `false`.
5. `save_details_never_requires_repaint`: both a successful details update and a failed update return `false`, while their established state/error behavior remains intact.
6. `open_restore_dialog_never_requires_repaint`: nonzero-count open returns `false` while asserting the dialog opened; zero-count open returns `false` and stays closed.
7. `empty_and_mixed_drains_combine_acceptance`: empty input returns `false`; a batch containing only excluded/no-op actions returns `false`; adding one accepted R18 action makes the batch result `true` without preventing later actions from draining. A following empty drain returns `false`, providing the drain-level no-self-loop witness.

Shell request delivery, actual frame visibility, and idle behavior remain operator/static-wiring evidence; these tests must not claim to run eframe.

### R23 — Required conventions, architecture, and Q1 closure text

During Task 5 documentation, replace `docs/egui-ui-conventions.md` §6's former running-only/one-call-site rule with this normative substance, and align §7's update-order example:

> - Keep the single post-render action drain. `ActionDrain::drain` returns `repaint_required`, true iff at least one accepted Create/Apply, row-moving History Remove, or nonempty History Restore ran; all excluded/no-op outcomes are false.
> - Immediately after the drain, call `ctx.request_repaint()` exactly once iff `repaint_required` is true. This supplies one follow-up frame for state drained after rendering.
> - Keep the separate sole `request_repaint_after(TICK_INTERVAL_MS)` call site after that immediate request, guarded by `AppState::has_running_timers()`.
> - Never request an immediate repaint for OpenInfo, SaveTimerDetails, OpenHistoryRestoreDialog, rejected/stale/no-op actions, or an empty drain. Never add an unconditional per-frame repaint or a paused/stopped/empty periodic cadence.
> - A follow-up frame with an empty queue and no RUNNING timers requests no repaint, so the immediate request cannot busy-loop. Clock discipline remains one display read plus one per drained Create/Apply.

Update `.agent/project-info/architecture.md` Data Flow and Working Notes with the same two-call-site arrangement, the R18 action classification, and the no-busy-loop invariant. Do not retain text saying paused/stopped frames never request repaint without qualifying the accepted-change immediate request.

Q1 documentation has two gates:

- After implementation but before Windows evidence, describe Q1 only as **“full amendment implemented; operator confirmation pending”**. Keep it OPEN in `context.md`; container tests are not runtime proof.
- Only after OP-T5-9 passes, mark the Q1 known-open item CLOSED with the confirmation date and OP-T5-9 evidence, and record the implemented guarantee in `architecture.md`. If any required idle case remains stale, keep Q1 OPEN, record the failure, and do not patch during verification. Do not rewrite history by claiming the former symptom was runtime-reproduced before this amendment.

### R24 — Amendment boundaries, file caps, and evidence

- The production diff is limited to the existing `action_drain.rs` dispatcher/handlers and `tempus_deck_app.rs` shell drain/repaint wiring, plus the already specified Pause-all production files. `app_state.rs`, `tabs.rs` action definitions, domain, persistence, window helpers, dependencies, and styling remain unchanged by this amendment.
- Implement the bool results with compact match-arm expressions and existing handler outcomes; `action_drain.rs` must remain ≤200 lines after the R12 declarations and the new R22 test declaration. The implementation plan must check this budget before coding. If the exact design cannot fit, STOP and return to the planner rather than extracting/compressing code locally.
- R1–R16 Pause-all behavior, its tests, styling, debounce, and container gate remain binding. V27–V36 and OP-T5-9 supplement the earlier verification; conflicting Q1-A1 rows are superseded only as stated in Amendment precedence.
- Q1 may be reported closed only from actual Windows OP-T5-9 evidence. Static analysis and egui-free tests prove classification/wiring, not frame delivery.

## 8. Verification matrix additions

| ID | Requirement | Acceptance evidence |
|---|---|---|
| V27 | R17 | Report traces render → drain → no guaranteed no-RUNNING follow-up, cites egui 0.31.1 semantics accurately, and implements approach (b), not a pre-drain queue or broader hybrid. |
| V28 | R18 | Create/Apply return `true` only on their defined accepted outcomes; rejected/stale operations return `false`; queue order and existing error/synchronization behavior are unchanged. |
| V29 | R18 | Remove uses its actual moved-row result; Restore uses the pre-action nonzero removed count; repeated Remove and empty Restore are false. |
| V30 | R18, R20 | OpenInfo, SaveTimerDetails, and OpenHistoryRestoreDialog always contribute false, with tests proving accepted session changes do not alter that exclusion; no same-frame visibility is falsely claimed for them. |
| V31 | R19 | Exactly two shell repaint call sites exist post-drain in the required order: guarded immediate `request_repaint`, then unchanged RUNNING-only 250 ms `request_repaint_after`; no renderer/drain repaint exists. |
| V32 | R21 | Static frame trace proves an empty follow-up with no RUNNING timers requests zero repaints; no unconditional/per-frame/paused cadence or self-sustaining immediate loop exists. |
| V33 | R21 | Clock reads and per-frame allocation/DB behavior are unchanged apart from boolean outcome handling; Create/Apply retain one drain-time clock read each. |
| V34 | R22 | All seven named egui-free scenarios pass with real in-memory SQLite, including accepted/excluded/no-op/mixed cases and the following-empty-drain witness. |
| V35 | R23, R24 | Conventions/architecture carry the amended two-site rule and exclusions; context keeps Q1 OPEN until OP-T5-9 passes and closes it only with dated Windows evidence. |
| V36 | R19–R24 | OP-T5-9 records actual immediate visibility and idle behavior; touched files meet caps/rules, the existing container gate passes, and no out-of-scope restructure or runtime-resolution claim appears. |

## 9. Operator checklist amendment

### OP-T5-9 — Full accepted-change follow-up and idle verification

This PENDING Windows check replaces the superseded Q1-A1 procedure in OP-T5-7 while retaining its required cases. For each case, perform exactly one described click, then leave mouse and keyboard idle:

1. Paused-only session: click Stop once; the card must disappear from Running without another interaction. This is the carried Q1 acceptance case.
2. RUNNING-only session: click Pause all once; every card must render Paused on the follow-up frame without another interaction. Repeat with an individual Pause of the last RUNNING timer and with Stop of the last active timer.
3. Empty session: create one timer; the new card must appear without a second interaction. With no RUNNING timers, Remove a History card and later confirm Restore; each accepted list change must render on its follow-up frame without another interaction.
4. After each resulting paused/stopped/empty follow-up frame, remain idle and confirm there is no continuing self-requested repaint activity/busy-loop; running timers must still tick at the established cadence in the separate running case.
5. Record actual frame behavior, not merely persistence. Do not require immediate OpenInfo/SaveDetails/dialog-opening rendering from this amendment, and do not treat their R20 exclusions as failures of the four R18 classes. If an R18 case stays stale or a no-RUNNING idle loop occurs, fail this item, keep Q1 OPEN, and make no validation-time patch.
