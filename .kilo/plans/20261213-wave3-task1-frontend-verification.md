# Front-end Implementation Verification — Wave 3 Task 1: Initial Time / Backdating (4.5a)

## Scope and verdict

- **Scope:** TODO Task 1 only, requirements **V36–V55** of
  `.kilo/plans/20261213-wave3-task1-backdating-frontend-spec.md`.
- **Implementation reviewed:** commits `f9c55f4`, `f5806b4`, and `1c31871`, plus
  the current working tree on `feat/wave3-timer-lifecycle-ui`.
- **Tracked worktree:** identical to `1c31871` during source review
  (`git diff --name-status` produced no output). No implementation files were
  changed by this verification.
- **Result:** **4.5a is not clear for closure.** The static/unit implementation
  matches the specified behavior, but **V54 fails** because the fresh container
  gate is red on `fmt-check`.

| Pass | Fail | Pending operator | Total |
|---:|---:|---:|---:|
| 7 | 1 | 12 | 20 |

`pending-operator` means the cited static and unit portions passed, but the
requirement also has a real Windows GUI/accessibility/regression portion that
was not executed. It is not an implementation failure.

## Verification evidence

### Source and commit evidence

- Inspected all Task 1 source paths, tests, styling, sizing, shell drain, and
  relevant unchanged support code.
- `git diff --name-status f9c55f4^..1c31871` shows changes limited to the
  creation path, its tests/test fixtures, and the assigned architecture,
  project-structure, and egui-conventions documentation.
- A scoped diff over `src/domain`, `src/persistence`, `src/app/timer_card.rs`,
  `src/app/debounce.rs`, `src/app/clock.rs`, `Cargo.toml`, and `Cargo.lock`
  produced no output. Domain algorithms, SQL/schema, card rendering, existing
  debounce implementation, clock source, and dependencies therefore remain
  unchanged across the three implementation commits.
- Existing create, ordering, and ticking tests retain their assertions and
  intent; their creation calls mechanically add `zero_segments()`. The shared
  `#[cfg(test)]` fixture extraction removes duplication and keeps every changed
  source/test file below 200 lines (largest: `app_state_tests.rs`, 185 lines).
- `git diff --check f9c55f4^..1c31871` exits 0. This whitespace check does not
  replace `cargo fmt --check`, which failed as recorded below.

### Fresh container gate

Alpine `vm_status` was called first and reported `running | sshReachable: true`.
The required command was then executed:

```text
docker compose -f /multi-time-counter/docker-compose.yml run --rm rust sh scripts/dev-checks.sh
```

Observed result:

```text
exit code: 1
FAIL fmt-check exit=1
PASS check exit=0
PASS test exit=0
PASS clippy exit=0
1 CHECK(S) FAILED
```

Evidence log: `logs/checks/dev-checks-20261213T175052Z.log`.

- `cargo test --locked`: **172 passed, 0 failed** (log lines 336–510), including
  all three new backdating tests, all twelve initial-time draft tests, and all
  window-sizing tests.
- `cargo check --locked` and the configured clippy command pass.
- `ALL CHECKS PASSED` is absent because `cargo fmt --check` reports a diff in
  `src/app/tabs.rs:37`: rustfmt requires the `CreateTimer` and `Apply` enum
  variants to use multiline struct-variant formatting (log lines 2–15).
- The test run emits three non-fatal warnings in
  `initial_time_draft.rs::tests::segments_returns_a_copy`: unnecessary `mut` on
  `draft`, unused `copied_segments`, and its unread assignment (log lines
  304–332). The configured clippy command does not lint all test targets; this
  remains the pre-existing documented harness gap and was not changed.

No Windows GUI or accessibility runtime was available or executed. No Windows
cross-build was run in this verification.

## Per-requirement results

### V36 — Placement/default: **pending-operator**

- **Static pass:** `tabs.rs:77–97` renders Running heading → initial-time input
  → 8 pt gap → `New timer`; `tabs.rs:80–82` then opens the existing vertical
  card `ScrollArea`. Creation controls are outside that area. History and
  Settings have no creation controls (`tabs.rs:129–143`).
- `initial_time_input.rs:43–74` uses `horizontal_wrapped` and the exact label /
  HH / editor / colon / MM / editor / colon / SS / editor order.
- `InitialTimeDraft::default` is all zero and is constructed in `with_state`
  (`initial_time_draft.rs:11–21`, `tempus_deck_app.rs:35–41`).
- **Pending:** visual sequence, initial `00:00:00`, normal/narrow-window layout,
  and absence of controls on other tabs in Windows.

### V37 — Independent editing: **pending-operator**

- Static wiring gives each editor a distinct `u32` field and the pinned
  `DragValue` configuration (`initial_time_input.rs:37–73`, `78–88`).
- Click-to-type, dragging, keyboard Up/Down, Enter/deselection commit, Escape
  cancellation, and visible two-digit behavior cannot be exercised here.

### V38 — Ranges: **pending-operator**

- **Static pass:** HH uses `0..=u32::MAX`; MM and SS use
  `0..=MAX_MINUTE_OR_SECOND` with `MAX_MINUTE_OR_SECOND = 59`
  (`initial_time_input.rs:13–18`, `45–72`). No carry, day rollover, hour cap, or
  fixed editor width is introduced. `format_segment` retains digits above 99.
- **Pending:** actual drag/typed clamping, MM/SS=60 behavior without carry, and
  visible HH values above 99.

### V39 — Invalid/empty input: **pending-operator**

- **Static pass:** `parse_segment` uses trimmed `u32` parsing and returns `None`
  on parse failure (`initial_time_draft.rs:40–44`). The custom parser delegates
  to it, and `.update_while_editing(false)` is set
  (`initial_time_input.rs:80–88`). No error dialog, toast, inline error label,
  invalid-disabled state, or alternate partial-value creation route exists.
- Unit evidence covers empty/whitespace, negative, fractional, alphabetic, and
  overflowing text rejection, plus `u32::MAX` acceptance.
- **Pending:** edit-buffer restoration on commit/focus loss, valid MM/SS values
  above 59 clamping visibly, Escape/focus behavior, and proof through the GUI
  that stale partial/empty text is not used for creation.

### V40 — Deferred copied action: **pass**

- `TabAction::CreateTimer` carries `initial_segments: OffsetSegments`
  (`tabs.rs:37–42`).
- Accepted click order is exactly `mark_creation_used()` then copied
  `initial_time_draft.segments()` in the queued payload (`tabs.rs:99–106`).
- The input renderer has no `AppState`, timer lifecycle, repository, or SQLite
  access. `TempusDeckApp` drains actions only after CentralPanel rendering
  (`tempus_deck_app.rs:111–139`).

### V41 — Existing request fields/domain construction: **pass**

- The only production creation path is
  `AppState::create_timer(now, initial_segments)`
  (`app_state.rs:100–117`). It calls `InitialOffset::from_segments`, then
  `Timer::start`, repository save, and one reload.
- `TimerStartRequest` keeps `name: None`, `comment: None`,
  `hourly_rate: None`, and clones the boot-held machine timezone
  (`app_state.rs:106–112`). No second production route hardcodes zero.
- Backdating tests confirm the reloaded timezone and unset optional fields;
  existing zero-offset creation tests pass.

### V42 — Backdated persisted timestamps/event: **pass**

- `app_state_backdating_tests.rs:10–44` uses `T = 1_700_000_000` and `01:02:03`.
  Against the reloaded Running timer it asserts `created_at = T`,
  `started_at = 1_699_996_277` (`T - 3_723`), elapsed `3_723` at `T`, exactly one
  Started event at `started_at`, and a persisted created-minus-started offset of
  `3_723`.
- The test passes in the 172-test container run. The assertions run after
  `create_timer` reloads repository state, so they exercise the existing storage
  encoding/rehydration path rather than only the pre-save object.
- Domain backdating/elapsed files, persistence code, SQL, and schema are absent
  from the implementation diff.

### V43 — Visible feedback: **pending-operator**

- Static support remains present: the unchanged card renders live elapsed from
  `elapsed_seconds` and Started via `format_iso_utc(timer.started_at())`
  (`timer_card.rs:51–75`); active ordering is newest first
  (`app_state.rs:50–59`).
- V42 supplies unit evidence for the underlying backdated values.
- **Pending:** create `00:02:05` in Windows and confirm first-card placement,
  shifted Started ISO, and initial elapsed allowing ordinary runtime advancement;
  also confirm unchanged zero-offset creation.

### V44 — Successful reset/no offset reuse: **pending-operator**

- **Static pass:** reset occurs only when `AppState::create_timer` returns `Ok`
  after its save/reload path (`tempus_deck_app.rs:98–107`). The action owns a
  copied payload, so reset cannot mutate the timer being created.
- Existing zero-segment creation tests pass and default/reset helper tests pass.
- **Pending:** visually confirm reset after a successful backdated creation and
  a subsequent unedited timer starting at zero/non-backdated Started time.

### V45 — Draft preservation boundaries: **pending-operator**

- **Static pass:** the only production draft reset is the successful-create
  branch at `tempus_deck_app.rs:103–105`. Tab selection does not reset it or
  reload storage (`tabs.rs:56–75`). Errors take the defensive reload path at
  `tempus_deck_app.rs:76–91` without reset.
- The draft is owned only by the shell/view/input, initialized afresh in
  `with_state`, and has no persistence/domain storage representation.
- **Pending:** switch Running ↔ History ↔ Settings with an uncreated draft and
  confirm preservation; restart and confirm `00:00:00`.

### V46 — Combined creation gate: **pending-operator**

- **Static pass:** `allow_creation()` is evaluated once per Running frame and the
  same boolean reaches all three editors and `New timer` (`tabs.rs:88–100`).
  Only the button calls `mark_creation_used`, before queueing.
- Existing `BUTTON_DEBOUNCE_MS = 300`, independent per-timer keys, and independent
  creation storage remain unchanged (`debounce.rs:10–19`, `46–70`). Existing
  299/300 ms and independence tests pass.
- **Pending:** immediate disabling of all four controls, rapid double-click
  yielding one timer, no edits during the gate, per-timer independence, and no
  gate triggered by editing alone.

### V47 — Frame/DB/clock discipline: **pass**

- The sole `request_repaint_after` remains post-drain at 250 ms and guarded by
  `has_running_timers()` (`tempus_deck_app.rs:133–139`). No blanket repaint or Q1
  repair is added.
- One display `now_unix()` is read per update; creation and Apply actions read
  their own timestamps only in their drain branches
  (`tempus_deck_app.rs:77–86`, `98–103`, `111–115`). `clock.rs` remains the sole
  `SystemTime::now()` call site.
- Repository list reads and newest-first sorting remain only in
  `AppState::reload_from_db`; reload call sites remain boot/create/apply and the
  shell defensive-error path. Segment rendering and tab switching add no DB read,
  merge, sort, or timer persistence work.
- Spec editorial note: V47’s final clause is malformed in the source spec (see
  “Spec issue” below); the explicit R0/R6 prohibition on a Q1 ad hoc repaint fix
  is independently satisfied.

### V48 — Visual hierarchy: **pending-operator**

- **Static pass:** the style diff adds only
  `INITIAL_TIME_ACTION_SPACING = 8.0` and
  `INITIAL_TIME_INPUT_HEIGHT_ESTIMATE = 32.0`. Existing Body 18, Monospace 18,
  Button 16, card metrics, and one-shot `style::apply` are unchanged.
- The new renderer has no inline font size, color, theme, icon, fixed width, or
  card frame. `timer_card.rs` is unchanged and retains primary elapsed,
  secondary name/timestamps, and tertiary buttons.
- **Pending:** actual Windows visual hierarchy, default contrast/focus/disabled
  appearance, and absence of unintended card-like styling.

### V49 — Responsive launch sizing: **pending-operator**

- **Unit/static pass:** `window_sizing.rs:25–33` adds 32 + 8 = 40 pt to
  `WINDOW_FIXED_HEIGHT` before the existing floor and final monitor cap. Width
  and other metrics are unchanged.
- Passing tests confirm `(560,320)` empty, `(560,736)` for `(1,3,None)`, stable
  width, `(400,300)` tiny-screen cap precedence, and the unchanged 900 pt cap.
- `apply_initial_window_size_once` still guards fitting with `size_applied`; no
  create/edit/tab action calls another fit (`tempus_deck_app.rs:44–70`).
- **Pending:** one-row fit at normal launch width, reachable wrapping on narrow
  windows, separate button placement, and no action-triggered auto-resize.

### V50 — Accessible labels/navigation: **pending-operator**

- **Static pass:** every HH/MM/SS label response is captured and its following
  editor receives `.labelled_by(label.id)` (`initial_time_input.rs:78–88`). The
  controls use full text labels, render in logical order, and add no custom key
  handler, focus trap, or alternate disabled/focus visuals.
- **Pending:** keyboard-only navigation/creation and accessibility-name smoke
  validation on Windows, including native focus and disabled behavior.

### V51 — Pure draft/helper tests: **pass**

- Inline tests cover all-zero default, reset from nonzero values, copy behavior,
  minimum two-digit formatting, digits above 99, trimmed integer parsing,
  `u32::MAX`, and rejection of empty, negative, fractional, nonnumeric, and
  overflowing text (`initial_time_draft.rs:63–136`).
- All these tests pass in the container. Neither `initial_time_draft.rs` nor
  `app_state.rs` imports egui/eframe; the only egui occurrence in AppState is the
  “egui-free” module documentation.
- Non-blocking warning cleanup is listed under quality issue FE-Q2.

### V52 — Backdating AppState test placement: **pass**

- `app_state_backdating_tests.rs` exists and is included from `app_state.rs` with
  `#[cfg(test)] #[path = "app_state_backdating_tests.rs"]`
  (`app_state.rs:141–143`).
- It covers V42 and separately proves MM=60 and SS=60 return the exact
  `TimerUpdateError::Domain(DomainError::InvalidOffsetSegment { segment })`
  variants without adding a timer (`app_state_backdating_tests.rs:46–88`). All
  three tests pass.
- Existing tests add zero segments without changing their intent. All changed
  source/test files respect the 200-line limit; the new shared fixture module is
  test-only and supports that limit without changing production boundaries.

### V53 — Persistence after reopen: **pending-operator**

- Unit/static evidence establishes immediate save/reload and unchanged persisted
  timestamps/order logic, but V53 is explicitly an operator requirement.
- **Pending:** close/reopen after nonzero backdated creation; confirm identical
  Started ISO, correctly continuing elapsed, fresh zero draft, and stable
  newest-first running/paused order.

### V54 — Regression/container gate: **fail**

- **Failure:** the required fresh container command exits **1** because
  `fmt-check` fails in `src/app/tabs.rs`; therefore it does not emit
  `ALL CHECKS PASSED`. This contradicts the supplied “container gate green”
  context and is the blocking V54 deviation. Fresh evidence above takes
  precedence for this report.
- **Passing portions:** `check`, `test` (172/172), and configured `clippy` pass.
  Static diffs show no redesign of pause/resume/stop, cards, list ordering,
  History/Settings, existing debounce duration, first-frame fit, domain,
  persistence, or Q1 behavior.
- **Still pending:** Windows regression GUI checks and a separately recorded
  Windows cross-build. These pending checks do not replace or excuse the current
  hard gate failure.

### V55 — Scope guard: **pass**

- The three commits change only the R1 creation path, directly affected tests
  and test fixtures, and assigned Task 1 documentation. No new dependency,
  crate/API upgrade, domain/schema redesign, timer-card redesign, info window,
  lifecycle polish, persisted draft, settings/rate UI, calendar control, Q1 fix,
  or Tasks 2–5 feature appears.
- The test-fixture extraction in `f5806b4` is limited to existing AppState test
  modules and the new backdating tests; it preserves assertions and resolves the
  Task 1 test-file line-limit overrun. No unrelated production file is changed.
- The implementer did not make an unauthorized structural or scope decision
  detectable in the reviewed diff.

## Diffs and quality issues with concrete fixes

### FE-Q1 — Blocking: Task 1 tree is not rustfmt-clean (V54)

**Diff from spec:** V54 requires the complete gate to exit 0 with
`ALL CHECKS PASSED`; the actual tree exits 1. This is a formatting/gate
nonconformance, not a detected behavioral difference in creation.

**Required fix steps (for a later implementation step, not executed here):**

1. Apply canonical rustfmt to `src/app/tabs.rs`. The logged formatter diff keeps
   the existing variant documentation but expands both `CreateTimer` and `Apply`
   struct variants across multiple lines; no action fields or behavior change is
   needed.
2. Review the resulting diff to ensure it contains only that formatting change.
3. Rerun the exact required container gate and require exit 0 plus
   `ALL CHECKS PASSED`; attach the new log/result to verification.
4. Keep the pending Windows regression and cross-build checks separate; do not
   mark them complete from container evidence.

### FE-Q2 — Non-blocking: draft copy test emits three warnings

**Quality issue:** `initial_time_draft.rs:70–72` unnecessarily declares `draft`
mutable and mutates `copied_segments` without ever reading that variable. The
source-level copy assertion is valid and the test passes, but the warnings add
noise and weaken the test’s explicit demonstration of the copied value.

**Suggested fix steps:**

1. In `segments_returns_a_copy`, change `let mut draft` to `let draft`.
2. After `copied_segments.hours = 9`, assert that
   `copied_segments.hours == 9`, then retain the existing assertion that
   `draft.segments()` is still all zero. This reads the copied value and makes
   both sides of the copy semantics explicit.
3. Rerun the full container gate after FE-Q1; confirm the three warnings are
   gone and all 172 tests still pass. Do not broaden this into a harness/clippy
   redesign.

### Spec issue — V47 final clause is malformed

The binding spec at line 355 ends V47 with the literal text
`Q1 receives no ad: 48.` before the separately numbered V48 entry. This is an
editorial defect in the spec, not an implementation mismatch. R0 and R6 already
state the binding behavior clearly: Q1 receives no ad hoc repaint repair and no
blanket repaint is added.

**Caller/Planner fix:** repair only that malformed V47 sentence to the R0/R6
wording (`Q1 receives no ad hoc repaint fix.`), preserving V48 numbering and the
rest of the acceptance text. No code change is needed for this item.

No other static R0–R7 implementation deviations were identified.

## Pending Windows/operator checklist

The following must be recorded separately after FE-Q1 is fixed and the gate is
green. Container/static evidence must not be substituted for these checks.

| Requirements | Operator action and expected evidence |
|---|---|
| V36, V48 | Launch fresh. Confirm Running order (heading, labelled input, gap, New timer, list), `00:00:00`, no input on History/Settings, no card frame around creation controls, and unchanged card typography/hierarchy/default visuals. |
| V37, V38 | Independently click-to-type, drag, and use Up/Down on HH/MM/SS. Verify integer/two-digit display, HH above 99 remains visible, MM/SS clamp to 59 without carry, Enter/focus loss commits, and Escape cancels. |
| V39 | Try empty, letters, negative, fractional, nonnumeric, and `u32`-overflowing text. Confirm no draft corruption/error UI and last-valid restoration. Create after invalid/partial editing and confirm only the last valid committed value is used; verify valid MM/SS input above 59 clamps. |
| V43, V44 | Create with `00:02:05`. Confirm newest-first card, Started shifted by 125 seconds, elapsed starting at that offset plus normal runtime, then draft reset. Create again without editing and confirm zero/non-backdated start. |
| V45 | Edit without creating, switch through Running/History/Settings, and confirm preservation. Restart and confirm a fresh zero draft. Failure preservation is already established statically at the only reset branch. |
| V46 | Attempt rapid double creation and immediate segment edits. Confirm all four controls disable for 300 ms, one timer only is created, per-timer actions remain independent, and editing alone does not start the gate. |
| V49 | Confirm one-row input at normal 560 pt content-derived launch width; shrink to force wrapping while retaining every control and a separate New timer row. Verify create/edit/wrap/tab actions never trigger another auto-fit. |
| V50 | Navigate and create using keyboard only. Run accessibility smoke to confirm HH/MM/SS accessible names and logical focus order; observe default focus/disabled visuals. |
| V53 | Close/reopen after nonzero backdated creation. Compare the exact Started ISO, confirm elapsed continues from persisted timestamps, draft is zero, and running/paused order remains newest-first by creation id. |
| V54 | Record a Windows cross-build result separately. On Windows, regression-check pause/resume/stop, card dates, list ordering, History/Settings, debounce, initial fit once, and Q1 behavior without claiming a Q1 fix. |

## Not performed in this 4.5a step

- No source-code or documentation fixes were implemented.
- No TODO task was marked done and no step 4.5b/4.6 work was performed.
- No Tasks 2–5 files or behavior were reviewed or changed.
- No Windows GUI, accessibility runtime, or Windows cross-build was executed.
- The only deliberate deliverable created is this report; the container harness
  also produced its normal gitignored evidence log.
