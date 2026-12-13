# Front-end Technical Specification — Wave 3 Task 4: Debounce & Lifecycle Action Wiring (4.1a)

> Source TODO: `.agent/todos/20261209/20261209-todo-5-wave3-timer-lifecycle-ui.md`,
> **Task 4 only**. Tasks 1–3 are DONE; Task 5 is out of scope.
> Baselines: `.kilo/plans/20261213-wave3-task1-backdating-frontend-spec.md`
> (V36–V55), `.kilo/plans/20261213-wave3-tasks23-info-window-frontend-spec.md`
> (V56–V84), the Wave 2 specification including its Follow-up Revision, and
> `docs/egui-ui-conventions.md` §§5–7.
> Framework: Rust 2021, eframe/egui **0.31.1**, SQLite through bundled rusqlite
> **0.37.0**. There is no TypeScript/web frontend, network API, new dependency,
> framework upgrade, or asynchronous service.
> This is a verification/polish specification and the normative Task 4 baseline for 4.5a.

## R22. Scope and current-implementation determination

Task 4 requires exactly this lifecycle guarantee:

- start with backdating, pause, resume, and stop reach the domain layer;
- each accepted lifecycle action is persisted immediately;
- each associated action control is disabled for 300 ms after an accepted click so an
  accidental double-click cannot queue a duplicate action;
- existing creation, OpenInfo, and SaveDetails gate conventions remain intact.

**Static-analysis result: the current implementation on
`feat/wave3-timer-lifecycle-ui` already fully satisfies Task 4's functional wiring,
immediate-persistence, and debounce requirements.** The complete paths and existing
source/test evidence are identified below. No production-code or new-test work is
specified, and none is authorized by this specification. The remaining Task 4 work is
to obtain and record the static, container, and Windows-operator evidence required by
V85–V101 during implementation verification.

This determination is based on source inspection, not a new test or GUI run. No build,
test, or operator validation was executed while producing this 4.1a specification.
Consequently, 4.5a must still prove that the inspected code compiles and its existing
tests pass, and must separately record operator-only visual/runtime evidence.

For this specification:

- **Accepted click** means an enabled egui control returns `clicked()` after its current
  `allow`/`allow_creation` predicate has been used to render it.
- **Immediate persistence** means the synchronous SQLite transaction commits before the
  corresponding `ActionDrain` handler returns; there is no delayed checkpoint, async
  task, optimistic-only update, or UI-owned SQL.
- **Disabled during debounce** means `ui.add_enabled(false, ...)` is used whenever the
  applicable gate is closed. A click-only filter without disabled rendering is not
  sufficient.

The implementation plan and implementer must treat this as a **no-change verification
cycle** while V85–V101 pass. If 4.5a finds a real discrepancy, it must report the exact
failed requirement and evidence; a junior implementer must not redesign the flow or
choose a repair without a Planner-led amendment.

## R23. Fixed component boundaries and contracts

No component, route, persistent entity, visual token, or public application API is added
or changed. The existing immediate-mode contracts are the required realization:

| File/component | Fixed responsibility and Task 4 evidence |
|---|---|
| `src/app/tabs.rs` — `TabView`, `TabAction` | Owns the one-per-frame creation-gate check. `New timer` queues `CreateTimer { initial_segments }` with a click-time copy. `TabAction::Apply { timer_id, action }` is the common Pause/Resume/Stop payload. Renderers only queue actions. |
| `src/app/initial_time_input.rs` — `InitialTimeInput` | Receives the same `creation_enabled` boolean as `New timer` and applies it to all three `DragValue` editors. Editing never marks a gate or accesses persistence. |
| `src/app/timer_card.rs` — `TimerCard` | Inputs remain `stored_timer`, frame `now`, shared `DebounceClock`, and the action queue. Exact state matching exposes Running: Pause/Stop/Info; Paused: Resume/Stop/Info; Stopped: Info only. Lifecycle clicks queue `Apply`; Info queues `OpenInfo`. |
| `src/app/debounce.rs` — `DebounceClock` | Owns only debounce state: `(timer_id, DebounceAction) -> Instant` plus an independent optional creation timestamp. `DebounceAction` is exactly `Transition(TimerAction)`, `OpenInfo`, or `SaveDetails`; `BUTTON_DEBOUNCE_MS` remains 300. Uses monotonic `Instant`, with an injectable test clock. |
| `src/app/tempus_deck_app.rs` — `TempusDeckApp` | Owns the shared debounce clock, creation draft, info sessions, and per-frame action vector. Preserves sizing → one display `now_unix()` → cards → info windows → one drain → running-only repaint order. |
| `src/app/action_drain.rs` — `ActionDrain` | Exhaustively dispatches queued actions in queue order. Create/Apply each read one drain-time `now_unix()` and synchronously call `AppState`; OpenInfo/SaveDetails retain their existing behavior. |
| `src/app/app_state.rs` — `AppState` | Egui-free application boundary. `create_timer` validates offset, starts, saves, and reloads. `apply` delegates to `TimerRepository::apply_transition` and reloads. No rendering code calls these operations inline. |
| `src/domain/timer.rs`, `timer_transitions.rs` | `Timer::start` constructs a Running timer with backdated `started_at` and Started event. Pause/Resume/Stop dispatch to the domain transition method that validates state/event order, appends one event, changes state, and records stop time where applicable. |
| `src/persistence/timer_repository.rs` | `save` commits timer plus events in one transaction. `apply_transition` loads the domain timer, invokes the matching domain method, inserts exactly one new event, updates lifecycle fields, and commits both changes in one transaction. |
| `src/app/info_window.rs` | Save uses the per-timer `SaveDetails` gate and queues a copied update. Close remains a non-persisted, non-lifecycle, intentionally non-debounced control under the existing R13 contract. |

Internal debounce state is session-only and is never persisted. Outputs are queued
`TabAction` values, not direct domain or repository calls from renderers. There is no
routing/navigation change: Running, History, Settings, and floating info windows retain
their existing composition.

## R24. Required lifecycle and persistence data paths

### Start with backdating

The required path already exists and must remain exactly:

1. `TabView::show_creation_controls` evaluates `debounce.allow_creation()` once and
   supplies that boolean to the three editors and `New timer`.
2. An accepted `New timer` click calls `mark_creation_used()` first, then queues
   `TabAction::CreateTimer { initial_segments: self.initial_time_draft.segments() }`.
   The payload is an `OffsetSegments` copy; later editing/reset cannot alter it.
3. Post-render `ActionDrain::drain_create` reads `now_unix()` once and calls
   `AppState::create_timer(now, initial_segments)`.
4. `AppState::create_timer` validates through `InitialOffset::from_segments`, builds the
   existing `TimerStartRequest`, and invokes `Timer::start(request, now)`.
5. `Timer::start` sets `created_at = now`, `started_at = now - initial_offset`, state to
   Running, and the sole Started event timestamp to the same backdated `started_at`.
6. `TimerRepository::save(&timer)` inserts the timer row and its event row in one
   transaction and commits immediately. `AppState` then reloads its in-memory lists once.
7. Only complete create/save/reload success resets the draft to 00:00:00. Failure keeps
   the draft and follows the existing defensive-reload policy; the accepted click stays
   debounced either way.

### Pause, Resume, and Stop

The required common path already exists and must remain exactly:

1. `TimerCard::render_action_button` checks
   `allow(timer_id, DebounceAction::Transition(action))` and renders the full-word button
   through `ui.add_enabled`.
2. An accepted click marks that same key first, then queues
   `TabAction::Apply { timer_id, action }`. No domain or storage mutation occurs in the
   renderer.
3. `ActionDrain::drain_apply` constructs one `TimerTransition` containing the id, action,
   and one drain-time `now_unix()` value, then calls `AppState::apply`.
4. `AppState::apply` immediately invokes `TimerRepository::apply_transition`.
5. Inside one SQLite transaction, the repository loads the domain timer and
   `dispatch_action` invokes `Timer::pause`, `Timer::resume`, or `Timer::stop`.
6. The domain transition validates the state table and event ordering, appends exactly
   one Paused/Resumed/Stopped event, updates state, and sets `stopped_at` for Stop.
7. The repository inserts that event row and updates state/stop timestamp in the same
   transaction, then commits. Only after the write returns does `AppState` reload its
   lists once. Pause/Resume therefore preserve stable active-card order and Stop moves
   the persisted timer to History without any optimistic UI-only transition.

Domain rejection or storage failure cannot partially commit a transition. The drain
retains the existing no-op-plus-one-defensive-reload behavior. No new error dialog,
spinner, toast, retry loop, or asynchronous loading state is part of Task 4.

## R25. Debounce, disabled rendering, repaint, and performance contract

- `BUTTON_DEBOUNCE_MS = 300` defines one `Duration`. `allow`/`allow_creation` return
  false before 300 ms have elapsed and true at exactly 300 ms, using saturating monotonic
  elapsed time. An accepted click records `Instant` before queueing, including when the
  subsequent domain/storage operation fails.
- Every Pause, Resume, and Stop button follows **allow → `ui.add_enabled` → on click
  `mark_used` → queue `Apply`**. Creation follows the equivalent independent
  **allow_creation → render combined controls → mark_creation_used → queue CreateTimer**
  pattern. Segment edits alone never start the creation gate.
- Timer gates are keyed per timer and per action kind. Different timers and different
  `Transition` variants do not block one another. Creation never blocks timer actions and
  timer actions never block creation.
- `OpenInfo` and `SaveDetails` remain app-level keys, not domain `TimerAction` variants.
  Info follows allow → disabled rendering → mark → queue. Save is enabled only while
  dirty and allowed through the named `save_changes_enabled` helper, then marks and queues
  a copied update; Save debounce never disables typing. Info, Save, lifecycle, and
  creation gates remain independent. Close and tab selectors are not lifecycle/persisted
  actions and receive no new gate.
- Whenever egui renders a control during its closed gate, that control must use egui's
  disabled state and default disabled visuals. No custom debounce color, countdown,
  tooltip, animation, or replacement widget is introduced.
- The sole post-drain `request_repaint_after(Duration::from_millis(250))` remains guarded
  by in-memory `has_running_timers()`. It supplies frames for running timers, including
  after successful creation/resume. Paused/stopped/empty sessions remain input-driven;
  gate predicates are still correct on every frame that occurs. **No periodic repaint is
  added merely to animate gate expiry, and Q1 receives no stale-frame repair.**
- Clock discipline remains one display `now_unix()` per frame plus one per drained
  Create/Apply. `debounce.rs`'s monotonic `Instant` is the sanctioned click-gate clock.
  `clock.rs` remains the sole `SystemTime::now()` call site.
- There are no per-frame DB reads, renderer-owned writes, new active-list sorts/rebuilds,
  or debounce-related clones. Frame and performance budgets remain unchanged. All source
  files retain the existing 200-line and code-style limits.

Styling, responsive behavior, and accessibility are preservation requirements, not new
work: full-word native egui buttons, existing text styles/colors/focus/disabled visuals,
logical keyboard traversal, current wrapping/scrolling, stable card order, and existing
window sizing remain unchanged. No design tokens, breakpoints, alternate layout, custom
ARIA equivalent, or web accessibility layer is added. Keyboard activation of an enabled
native button follows the same clicked/gate/queue path; while disabled it cannot activate.

## R26. No-GUI verification requirements for 4.5a (V85–V97)

“Static” means source/diff inspection. “Unit/container” means the existing tests and
harness running in the Linux container; neither requires a Windows GUI. Each requirement
below is a verification item, **not a request to add duplicate implementation or tests**.

85. **V85 Start-with-backdating deferred wiring (static):** trace the exact R24 path from
    the copied initial-time input through `TabAction::CreateTimer`, `ActionDrain`,
    `AppState::create_timer`, `Timer::start`, and immediate `TimerRepository::save`.
    Confirm mark-before-queue, one drain-time clock read, success-only draft reset, and
    no renderer-owned domain/repository call.
86. **V86 Pause/Resume/Stop deferred wiring (static):** all three card actions use the
    common `Transition(action)` gate and `TabAction::Apply`; the exhaustive drain creates
    a `TimerTransition`, calls `AppState::apply`, and the repository dispatches to the
    matching domain method. No action is applied inline or omitted from the match.
87. **V87 Domain lifecycle correctness (static + unit):** existing domain tests
    `start_validates_inputs_and_backdates`, `lifecycle_enforces_transitions_and_records_events`,
    and `pause_resume_cycles_record_exact_event_timestamps` prove Running creation,
    backdated Started timestamps, valid/invalid transitions, event ordering, and stop-time
    recording. `app_state_backdating_tests.rs` additionally proves 01:02:03 becomes 3,723
    seconds with the same persisted start/event instant and rejects MM/SS=60 without
    creating a timer.
88. **V88 Immediate atomic persistence (static + unit):** `save` commits timer plus event
    rows before returning; `apply_transition` commits exactly one new event row together
    with lifecycle state/stop fields in one transaction. Existing
    `repository_transitions_match_in_memory_domain_timer`,
    `lifecycle_timer_round_trips_every_field`, invalid-transition, and out-of-order tests
    prove reload equality and rollback/no-partial-write behavior. No delayed checkpoint
    or async write satisfies or replaces this path.
89. **V89 Lifecycle debounce mechanics (static + unit):** `BUTTON_DEBOUNCE_MS` is 300;
    every lifecycle call site follows allow → add_enabled → mark_used → queue. Existing
    fake-`Instant` tests prove closed at 299 ms/open at 300 ms for the generic Transition
    gate. The same generic `render_action_button` covers Pause, Resume, and Stop; duplicate
    per-variant gate implementations or redundant new tests are not required.
90. **V90 Creation gate (static + unit):** one per-frame `allow_creation` value disables
    HH, MM, SS, and New timer together; only an accepted New timer click calls
    `mark_creation_used`, before queueing the copied segments. Existing 299/300 ms and
    creation-versus-timer independence tests pass. Editing a segment neither marks the
    gate nor performs I/O.
91. **V91 Disabled rendering (static):** New timer, all three lifecycle actions, Info,
    and Save changes are rendered with `ui.add_enabled` driven by their applicable gate
    (Save also requires dirty). The three initial-time editors use the shared creation
    boolean. There is no lifecycle button rendered with unconditional `ui.button`, and
    no click-only debounce substitute.
92. **V92 Gate-key independence (static + unit):** keys are `(i64, DebounceAction)` with
    `Transition(TimerAction)`, `OpenInfo`, and `SaveDetails`; creation storage is separate.
    Existing tests prove different timers, Transition variants, Transition/OpenInfo/
    SaveDetails, and OpenInfo/SaveDetails do not block one another. Domain `TimerAction`,
    its transition table, and persistence DTOs contain no Info/Save addition.
93. **V93 OpenInfo/SaveDetails convention preservation (static + unit):** Info and Save
    mark their respective per-timer key before queueing; Save's dirty-and-allowed compound
    predicate stays behind `save_changes_enabled`, typing remains enabled, and Close stays
    intentionally non-debounced. Existing OpenInfo/SaveDetails 299/300 ms and cross-key
    tests pass. Neither key enters domain transitions or lifecycle persistence.
94. **V94 Frame order, repaint, and clock discipline (static):** `TempusDeckApp::update`
    retains one-shot sizing → one display now → cards → info windows with the same now →
    one action drain → the sole running-only 250 ms repaint request. Create/Apply each
    read one additional now; OpenInfo/Save read none. There is no blanket repaint, Q1
    workaround, second `SystemTime::now()` site, or renderer action drain.
95. **V95 Error, DB, and performance boundaries (static + unit):** lifecycle failures keep
    the accepted-click debounce, perform no partial write, and use the established single
    defensive reload without new UI. Ordinary rendering has no DB read; reloads occur at
    boot and after create/apply/save or error recovery only. Existing invalid-transition
    tests and AppState pause/resume/stop tests pass, stable newest-first behavior remains,
    and no per-frame sort/rebuild/clone or direct UI SQL is introduced.
96. **V96 Existing automated evidence and container gate (container):** confirm the tests
    named in V87–V95 remain present and pass, including `app_state_tests` create/apply
    coverage and all `debounce_tests`. Run Alpine `vm_status` first, then exactly:

    ```sh
    docker compose -f /multi-time-counter/docker-compose.yml run --rm rust sh scripts/dev-checks.sh
    ```

    Record exit code 0 and `ALL CHECKS PASSED`; exit code is authoritative if cargo stderr
    is incomplete. A source-only spec analysis or prior-wave green run is not substitute
    evidence for this Task 4 verification.
97. **V97 Scope, quality, and 50% restriction guard (static/diff):** because R22 finds the
    implementation already compliant, Task 4 requires no production/test diff. Any source
    change must be tied to a reported V85–V96 failure and a Planner-approved amendment;
    otherwise it is scope violation. Confirm no R28 non-goal, new dependency, architecture
    redesign, unrelated file change, style/token change, or Task 1–3/5 behavior expansion.
    Existing full-word buttons, default disabled/focus visuals, file limits, and code rules
    remain intact.

## R27. Operator-only verification requirements for 4.5a (V98–V101)

These checks require the produced Windows executable and cannot be replaced by static or
container evidence. Record the tested build/date and a pass/fail/result note for each.
They are validation steps, not requests to add instrumentation or debug UI.

98. **V98 Backdated creation and creation double-click (operator):** enter a recognizable
    nonzero offset such as 00:02:05 and rapidly activate New timer twice. Exactly one new
    Running timer is created; its Started ISO is shifted back by the entered offset and
    elapsed begins at that offset plus ordinary runtime. During the short closed gate,
    New timer and HH/MM/SS render disabled; a segment edit alone does not disable them.
    After successful creation the draft resets to 00:00:00. Close/reopen and confirm the
    same backdated Started value persists and elapsed continues from stored timestamps.
99. **V99 Pause/Resume/Stop effects and immediate durability (operator):** exercise Pause,
    Resume (including repeated cycles if practical), and Stop with rapid double activation.
    Each accepted activation produces one lifecycle effect/event only; buttons remain
    state-valid (Running Pause/Stop, Paused Resume/Stop, Stopped no lifecycle button).
    Pause freezes elapsed, Resume continues it, Stop records the end ISO and places the
    timer in History. Close/reopen after the transitions and confirm state, timestamps,
    and ordered events match the pre-restart values with no duplicate transition event.
    Do not reclassify the already-escalated Q1 paused-only stale-frame hypothesis as a
    Task 4 wiring failure or repair it during this check.
100. **V100 Disabled visuals, keyboard activation, and independence (operator/accessibility
     smoke):** on controls that remain rendered after activation, observe egui's disabled
     visual state during the debounce window and confirm disabled controls cannot be
     reactivated by mouse or keyboard. Keyboard activation of an enabled full-word button
     has the same single-action behavior. Using two timers, confirm gating one timer/action
     does not disable the other timer or unrelated creation/Info/Save actions. Do not demand
     a new periodic repaint in paused/stopped-only sessions; evaluate gate behavior on the
     frames egui normally supplies.
101. **V101 Info/Save gate convention smoke (operator):** rapidly activate Info and confirm
     at most one window per timer opens. With dirty details, rapidly activate Save changes
     twice and confirm one saved result with no duplicate/error behavior; Save is disabled
     during its closed gate while Name/Comment typing remains enabled. Info, Save, and a
     lifecycle action on the same timer remain independent, and Close continues to close
     without persistence or a newly added debounce. Keyboard focus order and default
     disabled/focus visuals remain usable.

If an operator-only item cannot be observed because a state-valid control disappears or
the existing input-driven repaint policy supplies no further frame, record that fact
precisely. Static gate/add_enabled evidence plus persistence/restart evidence remains
required; the operator must not invent a Q1 fix or broaden Task 4 to force a visual result.

## R28. Explicit non-goals

- No new feature, behavior redesign, additional lifecycle action, pre-start state,
  existing-timer backdating, timer deletion, settings control, or Wave 5 layout work.
- **No Q1 stale-frame fix**, blanket repaint, paused/stopped periodic repaint, repaint
  cadence change, or update-order workaround. Q1 remains an escalated Wave 2 item.
- **No Wave 4 dialogs**, exit confirmation, crash-restore prompt, checkpoint scheduling,
  close confirmation, or checkpoint-based substitute for immediate lifecycle writes.
- No domain state-machine rewrite, SQL/schema migration, new persistence DTO, new event
  kind, transaction redesign, error-policy redesign, or change to stable list ordering.
- No global/shared gate that blocks unrelated timers/actions, no extra debounce duration,
  no gate on typing, Close, or tab selection, and no Info/Save pollution of `TimerAction`.
- No new styling, design tokens, fonts, colors, icons, countdown/disabled animation,
  responsive redesign, window resizing, toast, spinner, async task, network/API integration,
  or loading state.
- No Tasks 1–3 rework, Task 5 consolidation/documentation work, dev-check harness repair,
  dependency/version change, global installation, or duplicate tests invented solely to
  create implementation work when the existing evidence passes.
- No application implementation in this 4.1a step and no host-side Cargo execution.

## R29. Verification report requirements and open questions

The 4.5a report must map every V85–V101 item to evidence and a clear result, cite the
relevant source/test anchors, include the V96 container outcome, and keep V98–V101
operator evidence separate from no-GUI evidence. It must explicitly state whether the
expected no-production-diff outcome held. Any discrepancy must include the actual versus
required path/behavior and a proposed next decision, without silently implementing a fix.

**Open questions for the Planner: none.** Current source and conventions completely define
the lifecycle paths, 300 ms gate semantics, transaction boundaries, frame order, and
verification split. The only pending items are evidence collection, not design decisions.
