# Front-end Technical Specification — Wave 3 Task 1: Initial Time / Backdating (4.1a)

> Source TODO: `.agent/todos/20261209/20261209-todo-5-wave3-timer-lifecycle-ui.md`,
> **Task 1 only**.
> Baseline: Wave 2 and UI-polish specification
> `.kilo/plans/20261209-wave2-app-shell-tabs-frontend-spec.md`, including its
> Follow-up Revision. Produced before implementation; this is the baseline for 4.5a.
> Framework: Rust 2021, eframe/egui **0.31.1**; no TypeScript, web frontend, network
> API, new dependency, or framework upgrade is involved.

## R0. Scope, authority, and preserved behavior

This specification covers only creating a **new** timer with a user-entered initial
HH/MM/SS offset. Creation remains start: there is no intermediate pre-start timer.

The following remain fixed unless this document explicitly amends them:

- The Running tab is one stable, newest-first list of running and paused timers.
- Creation is queued as `TabAction` and drained after rendering. The UI never writes
  SQLite directly and rendering performs no per-frame DB reads.
- `Timer::start`, `InitialOffset`, elapsed computation, timer events, persistence
  schema/repositories, and timer-card rendering stay framework-boundary compliant.
- Existing cards retain primary 32 px elapsed text, secondary strong 24 px name plus
  separators and 18 px Body timestamps, and tertiary 16 px action buttons.
- Existing lifecycle actions, stable order, empty texts, tabs, first-frame-only fit,
  running-only 250 ms repaint cadence, clock discipline, and defensive error reloads
  are preserved. Q1 is not fixed or otherwise changed by this task.
- All `src/` files remain within the 200-line limit and existing code-style rules
  (private by default, short methods, shallow nesting, parameter objects where
  needed) remain binding.

## R1. Component boundaries and ownership

Add two private `app` modules and alter only the existing creation data path:

| File | Required responsibility |
|---|---|
| `src/app/initial_time_draft.rs` | Egui-free transient draft state plus pure segment text parsing/formatting helpers. Owns an `OffsetSegments` value privately; no DB, clock, timer lifecycle, or persistence logic. Inline unit tests prove default/reset and text-helper behavior. |
| `src/app/initial_time_input.rs` | Thin egui renderer for the label, HH/MM/SS labels/editors, and colon separators. Uses `DragValue`; no action draining, domain construction, repository access, or button creation. |
| `src/app/tabs.rs` | Places the input immediately above `New timer`, owns the creation-gate check for the combined controls, and queues `TabAction::CreateTimer { initial_segments }`. |
| `src/app/tempus_deck_app.rs` | Owns the draft across immediate-mode frames, passes it through `TabView`, drains the copied segment payload, and resets the draft only after a successful create. |
| `src/app/app_state.rs` | Converts `OffsetSegments` to validated `InitialOffset`, builds the existing `TimerStartRequest`, starts/saves/reloads, and remains egui-free. |
| `src/app/style.rs`, `src/app/window_sizing.rs` | Own the new visual metrics and account for the additional creation-input row. |
| `src/app/mod.rs` | Declares the two modules privately. Do not publicly re-export them from the crate. |

### Draft contract

`InitialTimeDraft` has a private `segments: OffsetSegments` field and these exact
behaviors (minor helper naming inside the file is not otherwise open):

- `Default` produces `{ hours: 0, minutes: 0, seconds: 0 }`.
- `segments(&self) -> OffsetSegments` returns a copy for the action payload.
- `segments_mut(&mut self) -> &mut OffsetSegments` is used only by the input renderer.
- `reset(&mut self)` assigns the same all-zero value as `Default`.
- Pure `parse_segment` accepts an optionally whitespace-padded base-10 `u32` and
  returns `None` for empty, signed-negative, fractional, nonnumeric, or overflowing
  text. Pure `format_segment` renders at least two digits with leading zeroes and
  does not truncate hours above 99.

`TempusDeckApp` owns exactly one `InitialTimeDraft`, initialized to default in
`with_state`. `TabView` gains `initial_time_draft: &'a mut InitialTimeDraft`. The
input renderer receives that mutable draft and the current creation-enabled boolean
through a small parameter object, not an expanding free-function argument list.

The draft is UI-session state only. It is not added to `AppState`, SQLite, settings,
`TimerStartRequest`, or any stored domain object. Only the validated offset enters
the creation request.

## R2. Exact UI placement and flow

On **Running only**, replace the current heading → button → list arrangement with:

1. `Running` heading, unchanged.
2. Initial-time input row, using `ui.horizontal_wrapped`.
3. `ui.add_space(style::INITIAL_TIME_ACTION_SPACING)`.
4. Existing full-word `New timer` button, now passed the same creation-enabled value
   used by the three inputs.
5. Existing vertical `ScrollArea`, unchanged.

The visual order of the input row is exactly:

`Initial time:` → `HH` → hours editor → `:` → `MM` → minutes editor → `:` → `SS`
→ seconds editor.

At default state the editors display zero-padded values equivalent to
`HH 00 : MM 00 : SS 00`. The group label uses ordinary Body text; segment labels and
colons use the existing Monospace text style. No frame/group is added around these
controls, because they are creation controls, not a timer card.

The initial input, spacing, and `New timer` button are all **outside** the dynamic
card `ScrollArea`. History and Settings get no initial-time controls. The existing
empty-state and card list remain directly inside the Running `ScrollArea`.

The input row may wrap on narrow windows. At the normal 560 pt content-derived launch
width it must fit on one row. The separate `New timer` row prevents the button from
being pushed off-screen when segment editors or labels wrap.

## R3. Segment interaction and validation

Each segment independently uses `egui::DragValue` over its `u32` draft field with:

- `.speed(1.0)`;
- `.fixed_decimals(0)`;
- `.update_while_editing(false)`;
- `.custom_formatter` delegating to `format_segment`;
- `.custom_parser` delegating to `parse_segment` and mapping a valid `u32` to `f64`;
- the exact range in the table below;
- `ui.add_enabled(creation_enabled, ...)`, exactly like the creation button.

| Segment | Range | Display | Commit behavior |
|---|---|---|---|
| HH | `0..=u32::MAX` | Minimum two digits; three or more digits remain visible | Any valid `u32` is accepted; there is no invented hour cap or day rollover. |
| MM | `0..=59` | Exactly two digits for `0..=59` | Valid integers commit and clamp to this range. |
| SS | `0..=59` | Exactly two digits for `0..=59` | Valid integers commit and clamp to this range. |

The private renderer constants for `59`, drag speed `1.0`, and decimal count `0` are
named, not repeated magic values. These are behavioral constants, not visual style
constants.

Interaction follows the pinned egui 0.31.1 `DragValue` behavior:

- Dragging changes only the dragged segment and clamps to its range.
- Clicking a value enters text editing. Keyboard Up/Down adjusts by one while the
  editor has keyboard focus, also clamped to the range.
- Enter or deselection/focus loss commits text. Clicking `New timer` deselects an
  active editor before the action snapshot is taken, so its last valid committed
  value is used.
- Escape cancels the in-progress text edit and leaves the last committed value.
- There is no carry from SS=60 to MM or from MM=60 to HH. Typed numeric text above
  59 in MM/SS commits as 59; typed hour values are not wrapped into days.

Invalid/empty handling is deliberately value-safe, not a new error-message UI:

- While a user types, the visible edit buffer may temporarily be empty or invalid,
  but the draft itself remains the last valid value.
- Empty text, letters, negative numbers, fractional numbers, or text outside `u32`
  parsing range do not alter the draft. On commit/focus loss, the editor displays
  the last valid value again; no timer is created from partial text and no error
  dialog, toast, inline error label, or disabled-invalid state is introduced.
- A syntactically valid nonnegative integer beyond MM/SS=59 is range-clamped rather
  than rejected. Dragging below/above any range likewise clamps.
- Since the draft is always three `u32` values and MM/SS are clamped, `New timer`
  stays enabled except during creation debounce. Domain validation remains the
  mandatory second line of defense.

No combined single text field, slider, spinner buttons, separate Set/Apply action,
initial-time reset button, or calendar picker is introduced.

## R4. Action, creation, persistence, and reset data flow

### Required action/signature changes

- Change `TabAction::CreateTimer` to
  `TabAction::CreateTimer { initial_segments: OffsetSegments }`.
- Change `AppState::create_timer` to accept exactly two explicit arguments:
  `now: UnixSeconds` and `initial_segments: OffsetSegments`, returning the existing
  `Result<(), TimerUpdateError>`.
- Existing production/test callers not exercising an offset pass an all-zero
  `OffsetSegments`; preserve their existing behavior and assertions. Do not retain
  a second production creation path that silently forces zero.

### Exact successful path

1. The renderer checks `creation_enabled = debounce.allow_creation()` once for the
   combined input/button controls.
2. On an accepted `New timer` click, call `mark_creation_used()` first, copy
   `initial_time_draft.segments()`, and queue
   `CreateTimer { initial_segments: <copy> }`. Do not call `AppState` inline.
3. Post-render `drain_actions` reads `now_unix()` once for that action and calls
   `app_state.create_timer(now, initial_segments)`.
4. `AppState::create_timer` calls `InitialOffset::from_segments(initial_segments)?`.
   Its existing `From<DomainError>` conversion produces `TimerUpdateError::Domain`
   on rejected input.
5. It builds `TimerStartRequest` with `name: None`, `comment: None`, the boot-captured
   machine timezone, `hourly_rate: None`, and the validated `initial_offset`.
6. Existing `Timer::start(request, now)` computes `created_at = now`,
   `started_at = now - offset`, creates a Running timer, and gives its sole `Started`
   event the same backdated timestamp.
7. Existing `TimerRepository::save(&timer)` persists the timer and event immediately.
   It already stores `initial_offset_seconds = created_at - started_at`; no SQL or
   schema change is needed. `reload_from_db()` then rebuilds the in-memory lists and
   stable newest-first active view once.
8. Only after that complete create/save/reload path returns `Ok(())`, the shell calls
   `initial_time_draft.reset()` so every subsequent new-timer draft starts at
   00:00:00. The action owns a copy, so resetting the editor cannot alter the timer
   being created.

### Preservation/error semantics

- Switching Running ↔ History ↔ Settings without creating preserves the draft;
  changing tabs does not reset it and does not reload the DB.
- Closing/reopening the app naturally starts a fresh 00:00:00 draft. The draft itself
  is not restored.
- Any create/domain/storage/reload error follows the existing common outcome path:
  no UI error surface plus one defensive `reload_from_db()` attempt. In that `Err`
  case, do **not** reset the draft; the user's entered values remain intact.
- Debounce is still marked on the accepted click even if creation later fails.
- No loading spinner, asynchronous API state, optimistic card, or success toast is
  added. SQLite creation remains synchronous and the reloaded card is the feedback.

## R5. Visible backdated result

Task 1 does not change `timer_card.rs`; the existing card already supplies both
required pieces of feedback:

- **Elapsed:** immediately after creation the Running card's live elapsed readout is
  derived from `now - backdated started_at`, so it begins at the entered offset and
  then advances. At the drained creation instant, `elapsed_seconds(timer, now)` is
  exactly `hours × 3600 + minutes × 60 + seconds`; a later rendered frame may show
  that value plus ordinary elapsed runtime.
- **Started date:** the `Started:` Body line contains
  `format_iso_utc(timer.started_at())`, visibly shifted backward from the creation
  moment by the same offset at one-second precision.

For example, creating at drain time `T` with `01:02:03` must yield
`started_at = T - 3,723 seconds`, a Started event at that same instant, and elapsed
`01:02:03` at `T`. `created_at` remains `T`; existing default-name behavior based on
`display_name()` is not altered.

After close/reopen, the timer retains the backdated Started timestamp/offset and its
elapsed time continues from persisted timestamps as before. Creating later with the
reset 00:00:00 draft produces a normal non-backdated timer; the prior offset is never
reused automatically.

## R6. Creation debounce, repaint, and performance

- Reuse `DebounceClock::allow_creation` / `mark_creation_used` and the existing
  `BUTTON_DEBOUNCE_MS = 300`; add no second creation gate and change no timer-keyed
  gate.
- The same per-frame creation-enabled boolean drives **all three** DragValues and the
  `New timer` button through `ui.add_enabled`. For 300 ms after an accepted click,
  all four controls render disabled: no segment editing/dragging and no duplicate
  creation click is accepted.
- Editing a segment does not call `mark_creation_used`; only `New timer` does, once
  and before queueing the copied action.
- Keep the sole post-drain `request_repaint_after(250 ms)` guarded by
  `has_running_timers()`. Successful creation of a Running timer therefore makes the
  reset and gate re-enable observable through the existing cadence. Do not add a
  blanket repaint for failed creation, paused-only sessions, or Q1.
- Frame work for the draft is O(1). Existing card work remains O(timers). No DB query
  occurs while dragging/typing, switching tabs, or rendering; repository reads remain
  boot/create/apply/defensive-reload only.
- `clock.rs` remains the sole wall-clock source. Rendering still takes one display
  `now`; creation takes its own timestamp only when drained. No timer or DB reads are
  embedded in the text parser/formatter.

## R7. Visual, responsive, accessibility, and integration requirements

### Style constants and hierarchy

The input and button keep default egui colors, theme, and bundled fonts. Body text is
18 px, Monospace text is 18 px, and the button is 16 px through the existing one-shot
`style::apply`; there are no inline font sizes in the new renderer. Segment editors
size to content so large HH values are not given an arbitrary fixed-width cap.

Add exactly these new constants to `app/style.rs`:

| Constant | Value | Use |
|---|---:|---|
| `INITIAL_TIME_ACTION_SPACING` | `8.0` | Logical-point vertical gap between the initial-time input row and `New timer`. |
| `INITIAL_TIME_INPUT_HEIGHT_ESTIMATE` | `32.0` | Conservative single-row allowance added by launch window estimation. |

No new color, icon, fixed editor-width, or card-specific constant is allowed.

### Window sizing amendment

Leave existing `WINDOW_FIXED_HEIGHT = 144.0`, card metrics, width formula, floor, and
monitor-cap order unchanged. Amend only the height formula so it adds
`INITIAL_TIME_INPUT_HEIGHT_ESTIMATE + INITIAL_TIME_ACTION_SPACING` = **40.0** to the
existing `WINDOW_FIXED_HEIGHT` before the usual floor/cap.

Consequences for existing verification:

- `content_size(0, 0, None)` remains `(560.0, 320.0)` because the 232 pt estimate is
  still raised to the existing 320 pt minimum.
- **This supersedes the numeric expectation in Wave 2 V31**:
  `content_size(1, 3, None)` is now `(560.0, 736.0)` rather than `(560.0, 696.0)`.
- The 100-card 900 pt monitor cap and tiny-screen `(400.0, 300.0)` cap expectations
  remain unchanged; monitor cap still happens last and wins over the floor.
- Launch/first-frame fitting still runs once. Creating, editing, wrapping after a
  manual resize, and switching tabs never invoke another auto-fit.

### Accessibility and responsive behavior

- Capture each `HH`, `MM`, and `SS` label response and connect its following editor
  with `Response::labelled_by(label.id)` in the pinned egui API. Do not rely on the
  numeric value alone as an accessible name.
- Visual and keyboard order is Initial time label → HH → MM → SS → New timer. Text
  editing, Enter/Escape/focus behavior, and keyboard Up/Down use DragValue's native
  behavior; no custom key handler or focus trap is added.
- All controls have textual labels/full words, no icon-only meaning, and retain
  default egui contrast/focus/disabled visuals.
- `horizontal_wrapped` keeps controls reachable on narrow or monitor-capped windows;
  only dynamic cards are in the vertical ScrollArea. No horizontal orientation
  setting or alternate tab renderer is added.

There is no HTTP/API integration or request/response schema. The integration contract
is the local synchronous creation/persistence flow in R4, with its existing error
policy and no loading state.

## R8. Acceptance requirements for 4.5a

Static means source inspection, unit means container tests, and operator means the
real Windows GUI. Container/static evidence does not replace operator visual checks.

36. **V36 Placement/default (static + operator):** Running renders the exact R2
    sequence: heading, labelled HH/MM/SS input, 8 pt gap, New timer, then the existing
    card ScrollArea. Both controls are outside the list; History and Settings do not
    contain them. Initial display is 00:00:00 on every fresh app session.
37. **V37 Independent editing (operator):** HH, MM, and SS each accept click-to-type,
    dragging, and keyboard Up/Down without changing another segment. Values display
    at least two digits, integer-only, and Enter/deselection commits while Escape
    cancels.
38. **V38 Ranges (static + operator):** HH accepts the full `u32` nonnegative range;
    MM and SS clamp to `0..=59`. MM/SS=60 does not roll into the next segment and HH
    above 99 is not capped to two digits or converted to days.
39. **V39 Invalid/empty input (static + operator):** empty, alphabetic, negative,
    fractional, nonnumeric, and `u32`-overflowing typed text cannot enter the draft;
    commit/focus loss restores the last valid value. Valid MM/SS numbers above 59
    clamp to 59. No new error UI appears and a stale partial/empty value is never
    used to create a timer.
40. **V40 Deferred copied action (static):** `CreateTimer` carries
    `initial_segments: OffsetSegments`; an accepted click performs
    `mark_creation_used` then queues a copy. The renderer does not invoke
    `AppState`, `Timer::start`, a repository, or SQLite directly.
41. **V41 Existing request fields/domain construction (static + unit):**
    `AppState::create_timer(now, initial_segments)` validates through
    `InitialOffset::from_segments`; request name/comment/rate remain
    `None/None/None` and timezone remains the boot machine value. There is no second
    production creation route that hardcodes zero.
42. **V42 Backdated persisted timestamps/event (unit):** with now=`T` and
    `01:02:03`, the newly reloaded Running timer has `created_at=T`,
    `started_at=T-3,723`, one Started event at `started_at`, elapsed 3,723 at `T`,
    and `initial_offset_seconds=3,723` through the existing repository encoding.
    No domain elapsed/backdating algorithm or SQL schema is changed.
43. **V43 Visible feedback (operator):** creating with a recognizable nonzero value
    such as 00:02:05 places a new Running card first, shows Started ISO shifted back
    by that offset, and its live elapsed begins at that value (allowing ordinary
    runtime advancement before the frame is observed). Zero offset remains unchanged.
44. **V44 Successful reset/no offset reuse (operator):** after every successful
    backdated creation, the draft shows 00:00:00; creating the next timer without
    editing starts it at zero elapsed and a non-backdated Started time. A zero-value
    creation also leaves the draft at zero.
45. **V45 Draft preservation boundaries (static + operator):** switching tabs and
    returning preserves an uncreated draft. Create failure preserves the draft; reset
    is statically inside the successful create/save/reload branch only. App restart
    returns to zero, and the draft itself is never persisted.
46. **V46 Combined creation gate (static + operator):** the same 300 ms creation gate
    disables HH, MM, SS, and New timer immediately after a click. Rapid double-click
    creates only one timer, no segment edit occurs during the gate, per-timer action
    gates remain independent, and segment edits alone do not start the gate.
47. **V47 Frame/DB/clock discipline (static):** there is still one post-drain
    running-only 250 ms repaint call site, one display clock read per frame and one
    per drained action, no DB access during segment edits/rendering/tab switches,
    and no new merge/sort outside `reload_from_db`. Q1 receives no ad hoc repaint fix.
48. **V48 Visual hierarchy (static + operator):** only the two new style constants in
    R7 appear; ordinary/Monospace/Button text uses existing sizes, default fonts,
    colors and theme remain, no new card-like frame is added, and every timer card's
    primary/secondary/tertiary structure is unchanged.
49. **V49 Responsive launch sizing (unit + operator):** the height formula adds 40 pt
    before flooring/monitor capping. Unit evidence confirms `(560,320)` empty,
    `(560,736)` for `(1,3,None)`, stable width, and unchanged tiny-screen cap
    precedence. On Windows the initial-time row fits at the normal launch width,
    wraps rather than loses controls on narrower widths, and no action triggers a new
    auto-resize.
50. **V50 Accessible labels/navigation (static + operator/accessibility smoke):**
    each segment editor uses `labelled_by` for its visible HH/MM/SS label; full New
    timer text and logical tab/focus order remain, keyboard-only creation is possible,
    and disabled/focus visuals use egui defaults.
51. **V51 Pure draft/helper tests (unit):** `initial_time_draft.rs` tests all-zero
    default, reset after nonzero values, two-digit/minimum-width formatting including
    hours above 99, valid trimmed integer parsing, and rejection of empty, negative,
    fractional, nonnumeric, and overflowing text. The module and `AppState` contain
    no egui imports.
52. **V52 Backdating AppState test placement (unit/static):** a new
    `app_state_backdating_tests.rs`, included with `#[path]` from `app_state.rs`,
    covers V42 and also proves invalid raw MM/SS domain input returns
    `TimerUpdateError::Domain(DomainError::InvalidOffsetSegment { .. })` without
    adding a timer. Existing create tests are mechanically supplied zero segments,
    retain their intent, and all source/test files respect 200 lines.
53. **V53 Persistence after reopen (operator):** close and reopen after a nonzero
    backdated creation; Started remains the same backdated ISO timestamp and elapsed
    continues correctly from persisted data. The next fresh draft is 00:00:00 and
    existing running/paused order remains newest-first by creation id.
54. **V54 Regression/container gate (static + container + operator):** existing
    pause/resume/stop behavior, card dates, list order, History/Settings content,
    debounce duration, initial fit once, and no-per-frame-DB constraints regress in
    no way. The required implementation-time command
    `docker compose -f /multi-time-counter/docker-compose.yml run --rm rust sh scripts/dev-checks.sh`
    exits 0 with `ALL CHECKS PASSED` (invoke Alpine `vm_status` first); relevant
    Windows cross-build and manual GUI checks are recorded separately.
55. **V55 Scope guard (static):** no R9 non-goal appears, no unrelated source file is
    redesigned, no new dependency is added, and the implementer's changes are limited
    to the R1 creation path, its tests, and directly affected project documentation
    assigned by the workflow.

## R9. Explicit non-goals and open questions

### Non-goals for Task 1

- No info window, info button, per-timer event/detail display, or name/comment editor.
- No visibility-rule work beyond reusing the existing Started/elapsed card output.
- No pause/resume/stop redesign or general Task 4 lifecycle-wiring polish; this task
  only enforces the existing independent **creation** gate on its new inputs/button.
- No hourly-rate controls, rate/cost output, currency handling, settings UI,
  segment-visibility setting, default offset preference, or persisted draft.
- No editing/backdating an existing timer, calendar/date picker, negative elapsed,
  elapsed-time setter after start, or pause-span editing.
- No domain backdating/elapsed reimplementation, schema migration, SQL change,
  timezone behavior change, hourly-rate/default-name change, or crate/API upgrade.
- No repaint/Q1 repair, blanket repaint, layout orientation switch, repeated auto-fit,
  global theme/font/color change, network request, or asynchronous creation service.
- No Tasks 2–5 implementation and no pre-emptive project-structure/architecture/
  conventions rewrite beyond documentation explicitly assigned by the caller's plan.

### Open questions for the Planner

**None.** The source materials were sufficient to pin placement, widget choice,
validation semantics, reset timing, data ownership, visual metrics, and acceptance
checks above. Any requested deviation from those decisions requires a Planner-led
spec amendment before implementation; it is not an implementer-level choice.
