# Front-end Technical Specification — Wave 3 Tasks 2+3: Timer Info Window and Data Visibility (4.1a)

> Source TODO: `.agent/todos/20261209/20261209-todo-5-wave3-timer-lifecycle-ui.md`,
> **Tasks 2 and 3 only**. Task 1 is already DONE; Tasks 4 and 5 are out of scope.
> Baseline: `.kilo/plans/20261213-wave3-task1-backdating-frontend-spec.md` (R0–R9,
> V36–V55) and the Wave 2 specification including its Follow-up Revision.
> Framework: Rust 2021, eframe/egui **0.31.1**. There is no TypeScript/web frontend,
> network API, new dependency, framework upgrade, or asynchronous service.
> Produced before implementation; this is the normative baseline for 4.5a.

## R10. Scope, authority, and preserved behavior

This cycle adds per-timer detail windows, persisted name/comment editing, and closes
only the visibility/editability gaps required by Tasks 2 and 3.

The following remain fixed except where this document explicitly amends them:

- Creation is start; Task 1's HH/MM/SS backdating behavior and reset semantics stay
  unchanged. No existing timer can be backdated through the info window.
- Running is one stable newest-first list of running and paused timers. History is the
  existing ascending-id stopped list. Pause/resume never reorders active cards.
- Cards retain primary 32 px monospaced elapsed text, secondary strong 24 px name plus
  separator and 18 px Body timestamps, and tertiary 16 px full-word buttons.
- Lifecycle actions remain deferred, persisted immediately, and independently gated.
  This cycle does not perform Task 4's general lifecycle-wiring audit or repair Q1.
- Domain fields remain private; domain code stays egui/rusqlite-free; UI never accesses
  SQLite directly; rendering performs no DB reads; all text sizes and visual metrics
  come from `app/style.rs`; default egui fonts, colors, and theme remain.
- The sole post-drain running-only 250 ms `request_repaint_after` call site and the
  one-display-`now_unix()`-per-frame rule remain. Paused/stopped-only sessions receive
  no new periodic repaint, blanket repaint, or Q1 workaround.
- Every `src/` file must remain at or below 200 lines. Methods, nesting, argument
  counts, private-by-default visibility, and test placement rules remain binding.

## R11. Normative “second window” realization decision

**Decision: use in-app floating `egui::Window` instances inside the existing native
TempusDeck viewport. Do not create a separate native OS viewport.**

This is the exact interpretation of the brief's “second window”: a distinct movable,
resizable, closable egui window titled for the timer, layered over the single native
application window. It is not a modal dialog and not a second `eframe` viewport.

Rationale:

1. egui 0.31.1 `Window` directly supplies the required window chrome, stable-id state,
   resizing, closing, and vertical scrolling while rendering on the existing
   `egui::Context`.
2. The current architecture renders first and drains actions while owning
   `&mut AppState`, the debounce clock, drafts, and action queue in one place. An
   in-app window preserves that flow without introducing viewport callback lifetimes,
   cross-viewport action routing, independent close handling, or shared mutable-state
   synchronization.
3. eframe 0.31.1 does support multiple native viewports, but using
   `show_viewport_*`/additional viewport builders here adds lifecycle and borrowing
   complexity with no requirement for independent native-window behavior. The brief's
   product goal is a simple single-window UI **plus an info window**, which the egui
   floating window satisfies.
4. Name/comment saves and stop-while-open updates can therefore use the same
   post-render action drain and in-memory reload snapshots as the cards.

`show_viewport_deferred`, `show_viewport_immediate`, a second `ViewportBuilder`, a
native-window abstraction, and viewport-specific repaint/close logic are prohibited in
this cycle. Any request for a native OS-level second window requires a Planner-led spec
amendment, not an implementer choice.

## R12. Component boundaries and contracts

Add private app modules and make only the persistence additions needed for editing.
Do not publicly re-export the new UI modules from the crate.

| File | Required responsibility |
|---|---|
| `src/app/timer_card.rs` | Keep the existing display and lifecycle rendering; add one debounced `Info` button per card in every state. Queue opening; never open/mutate state or access persistence inline. |
| `src/app/tabs.rs` | Keep tab/list composition unchanged. Extend `TabAction` with `OpenInfo { timer_id: i64 }` and `SaveTimerDetails { update: TimerDetailsUpdate }`; pass no repository into any renderer. |
| `src/app/info_window_state.rs` | Egui-free `InfoWindows` collection and per-timer session state: timer id, a read-only `Timer` presentation snapshot, raw name/comment drafts, open flag, and optional save-error text. Own open/close, snapshot synchronization, dirty comparison, save success/failure reconciliation, the filtered pause/resume event view, and the pure counted-cost derivation. No egui, clock, SQL, or repository access. |
| `src/app/info_window_state_tests.rs` | `#[path]`-split egui-free session/event/cost tests using domain-built `Timer` fixtures and the private `open_timer` constructor; no repository fixture is needed. |
| `src/app/info_window.rs` | Thin egui renderer for all open sessions. Render fields/details/events and queue Save actions. It does not call `AppState`, a repository, `now_unix`, or domain mutation methods. |
| `src/app/action_drain.rs` | Egui-free post-render dispatcher extracted from the shell so the shell remains below the file limit. Handle Create/Apply exactly as before plus OpenInfo/SaveTimerDetails, using a parameter object for `AppState`, `InitialTimeDraft`, and `InfoWindows`. Read `now_unix()` only for Create/Apply. |
| `src/app/tempus_deck_app.rs` | Own `InfoWindows`; render the central tabs and then all currently open info windows with the same frame `now`; invoke the action drain; retain the existing repaint scheduling and first-frame sizing behavior. |
| `src/app/app_state.rs` | Add in-memory `stored_timer_by_id` lookup across active and stopped lists and `update_details(TimerDetailsUpdate)`. The latter delegates to the repository and reloads once on success. No egui dependency. |
| `src/app/app_state_details_tests.rs` | New `#[path]`-split AppState lookup/update tests using the existing shared in-memory fixtures; declare it from `app_state.rs` like the existing test modules. |
| `src/app/debounce.rs` | Generalize timer-keyed gates to an app-level action key without changing `domain::TimerAction` or the independent creation gate. Keep 300 ms and injectable `Instant` tests. |
| `src/app/style.rs` | Own the new info-window metrics and the explicitly amended card-height estimate. No new text style, font, color, or theme mutation. |
| `src/app/mod.rs` | Declare `action_drain`, `info_window`, and `info_window_state` privately. Keep `style` private and do not add same-name public re-exports. |
| `src/persistence/timer_details_update.rs` | New DTO with public fields `timer_id: i64`, `name: String`, and `comment: String`. Strings are the raw editor contents; blank/whitespace normalization belongs to `Timer::rename`/`set_comment`, not the renderer. |
| `src/persistence/timer_repository.rs` | Add one transactional `update_details` operation: load the existing timer, call only `rename(Some(update.name))` and `set_comment(Some(update.comment))`, update only name/comment columns, and commit. No event/state/rate/timezone/timestamp writes. |
| `src/persistence/statements.rs` | Add the named `UPDATE_TIMER_DETAILS_SQL`; no SQL outside persistence and no schema/version change. |
| `src/persistence/mod.rs` | Privately declare the DTO module and re-export only `TimerDetailsUpdate`, consistent with existing request DTOs. |
| `src/persistence/tests/timer_details_update_tests.rs` | New in-memory SQLite update tests declared from `persistence/tests/mod.rs`; reuse existing fixtures and cover all states, normalization, unknown ids, and preservation of every other field/event. |

### Session collection and rendering contract

- `InfoWindows` uses a `BTreeMap<i64, InfoWindowSession>` and permits **multiple
  timers' info windows at once, but at most one window per timer**.
- A session stores its timer id and a cloned `Timer` snapshot only to avoid per-frame
  AppState lookups/clones. The snapshot is never edited locally and never written
  directly. `AppState` remains authoritative; snapshots are replaced by cloning the
  `Timer` from its reloaded `StoredTimer` lists at action boundaries.
- Opening receives a `&StoredTimer`, extracts its id, and clones its `Timer`. Keep a
  separate private two-argument `open_timer(timer_id, Timer)` constructor used by the
  public-to-app opening method and directly by egui-free tests, so tests need no
  repository or `StoredTimer` constructor.
- Opening initializes name/comment drafts from
  `timer.name().unwrap_or("")` and `timer.comment().unwrap_or("")`, not from
  `display_name()`. Thus an unnamed timer starts with a blank editor while its title and
  card retain the ISO fallback name.
- `InfoWindowView` is a parameter object containing the sessions, frame `now`, shared
  `DebounceClock`, and `Vec<TabAction>`. `TimerCard` remains the existing parameter
  object and gains no positional constructor arguments.
- Opening, saving, lifecycle application, and defensive reloads synchronize sessions in
  the action drain. Ordinary frames render existing snapshots; they do not clone all
  timers, query by id through `AppState`, or touch SQLite.

## R13. Opening, closing, multiplicity, and timer lifecycle while open

### Opening

1. Every Running, Paused, and Stopped card shows `Info` in its tertiary button row.
   Running order is `Pause`, `Stop`, `Info`; Paused order is `Resume`, `Stop`, `Info`;
   Stopped order is `Info` alone.
2. An accepted click performs `mark_used(timer_id, DebounceAction::OpenInfo)` and queues
   `TabAction::OpenInfo { timer_id }`. The post-render drain finds the in-memory timer
   and opens the session; the new window is rendered from the following frame.
3. Repeated OpenInfo for an already-open id is idempotent: it must not create a second
   window, replace its snapshot unnecessarily, clear an error, or reset dirty drafts.
4. Opening another timer creates its independent session and leaves existing windows
   open. There is no singleton-window switching behavior and no arbitrary open-window
   cap beyond the number of timers.
5. If the id cannot be found in memory, opening is a no-op and performs no DB read or
   error dialog.

### Closing and unsaved drafts

- Each window has the normal egui titlebar close control **and** a keyboard-focusable
  full-word `Close` button. Close is not debounced and is not a persisted action.
- Closing removes that timer's session. Any uncommitted drafts and its inline save
  error are discarded; no confirmation dialog, implicit save, or session restoration is
  added. Reopening starts drafts from the latest stored timer.
- Switching Running/History/Settings does not close windows. The floating windows are
  application-level, not children of a particular tab's scroll area.
- App shutdown naturally discards all window sessions/drafts; no window positions,
  open ids, errors, or unsaved text are persisted.

### Stop or reload while open

- Stopping a timer whose window is open **does not close or move the window**. After
  the existing Apply/reload, its session snapshot is replaced from the stopped list;
  the Stopped timestamp and full event list appear, and name/comment remain editable.
- Pause/resume while open similarly refreshes the readonly event data and cost basis.
- Snapshot synchronization never overwrites dirty name/comment drafts and never clears
  a save error. Only a successful SaveTimerDetails update reconciles those drafts.
- If a synchronized timer id is genuinely absent after a reload, close that session and
  discard its drafts. Normal Running→History movement is not absence.

## R14. Info-window layout and readonly detail contract

Use one stable `egui::Id` derived from `("timer_info", timer_id)` so a dynamic title or
two equal display names cannot merge egui window memory. The visible title is
`Timer info — <display_name()>` and reflects the persisted snapshot, not unsaved text.

Configure each window with `.open(...)`, `.id(...)`, `.collapsible(false)`,
`.resizable(true)`, `.vscroll(true)`, and the R19 default size. Render top to bottom:

1. Visible `Name` label and one `egui::TextEdit::singleline` bound to the name draft,
   using `.desired_width(ui.available_width())`.
2. Visible `Comment` label and one `egui::TextEdit::multiline` bound to the comment
   draft, using `.desired_width(ui.available_width())` (not `f32::INFINITY`, which
   disables automatic wrapping) and `INFO_COMMENT_ROWS` visible rows.
3. A `horizontal_wrapped` row containing `Save changes` then `Close`.
4. If a save error exists, `Timer details update error: <TimerUpdateError Display>` in
   the existing egui error foreground color, with wrapping preserved.
5. Separator, then readonly `Started: <format_iso_utc(started_at)>`.
6. If and only if state is Stopped, readonly
   `Stopped: <format_iso_utc(stopped_at)>`. Valid domain records guarantee a stop time;
   retain the existing defensive `-` fallback rather than panicking if one is absent.
7. Readonly `Timezone: <timer.timezone()>`. This is the timer's captured property, never
   `AppState::machine_timezone()` substituted at display time.
8. Only when `timer.hourly_rate()` is `Some`, readonly
   `Hourly rate: <amount with two decimals> / hour` and, on the next line,
   `Cost: <derived cost with two decimals>`. Both rows are absent when rate is `None`;
   a zero rate still displays `0.00` rows.
9. Separator and the strong Body label `Pause/resume events`.
10. Every Paused and Resumed event in original `timer.events()` order, one row per event:
    `Paused: <ISO>` or `Resumed: <ISO>`. Filter out Started/Stopped because they already
    have dedicated rows; do not truncate, page, group, reverse, or show only the latest
    cycle. With no matching events show `No pause/resume events.`.

All timestamps use `format_iso_utc`, hence fixed `YYYY-MM-DDTHH:MM:SSZ` UTC text. Do not
convert them to the machine's current timezone or silently present them as local time.
The separate Timezone row preserves the captured IANA timezone string.

Do not add a state editor, elapsed editor, event editor, date picker, rate editor,
timezone editor, delete control, lifecycle button, or any other mutable widget. Start,
stop, events, timezone, rate, and cost are labels/readonly rich text in every state.

## R15. Name/comment edit model and persisted update flow

### Explicit commit model

- Editing is draft-only until the user clicks **`Save changes`**. There is no
  save-on-every-keystroke, implicit focus-loss commit, Enter-to-save shortcut, or
  separate per-field Save button. Enter in Name must not accidentally submit; Enter in
  Comment remains a newline through the multiline widget.
- Both editors are enabled in Running, Paused, and Stopped states. Save debounce never
  disables typing; it disables only the Save button.
- `Save changes` commits both raw drafts together. It is enabled only when (a) at least
  one raw draft differs from its snapshot's `name/comment.unwrap_or("")` value and
  (b) that timer's SaveDetails gate is open. Put this compound predicate behind a named
  helper to comply with the single-section boolean rule.
- An accepted click marks SaveDetails debounce first, clears the previous save error,
  clones both strings into one `TimerDetailsUpdate`, and queues it. Later typing cannot
  mutate the queued payload.

### Successful update

1. The action drain calls `AppState::update_details(update)` with no wall-clock read.
2. `TimerRepository::update_details` loads the row inside a transaction and invokes the
   existing domain methods. Their existing normalization trims text and maps empty or
   whitespace-only values to `None`; an empty saved name therefore restores the
   `created_at`-based ISO `display_name()` fallback.
3. `UPDATE_TIMER_DETAILS_SQL` writes only normalized name/comment. No event row is
   inserted and no lifecycle timestamp is read or changed.
4. `AppState` reloads its lists once. The drain refreshes all open snapshots, then the
   saved session replaces both drafts with canonical reloaded values and clears its
   error. Cards and window titles use the new name on the next rendered frame.
5. Success has no toast, dialog, spinner, or optimistic entity. The synchronous saved
   card/window content is the feedback. Closing/reopening the app must show the same
   saved details.

### Failure update

- Preserve both drafts exactly as entered, keep the window open, and store the full
  `TimerUpdateError` display string in that session's inline error row.
- Perform the existing one defensive `reload_from_db()` attempt and synchronize any
  still-existing snapshots without clearing drafts/error. Do not add a logging
  dependency or a second error dialog.
- A later accepted Save clears the old error before attempting again; only complete
  update+reload success performs canonical draft reconciliation. If an initial update
  succeeded but its reload failed, the neutral wording “update error” remains accurate
  and the defensive reload may already expose the persisted values.
- Lifecycle/Create errors retain their existing no-op-plus-defensive-reload behavior;
  OpenInfo misses remain silent no-ops. Only SaveTimerDetails gains the new inline
  error surface.

## R16. Data sources and cost derivation

The following required domain reads **already exist** and must be reused; no new Timer
field or duplicate stored event/timezone/rate model is needed:

| Detail | Existing source |
|---|---|
| Raw name and fallback display name | `Timer::name()`, `Timer::display_name()` |
| Comment | `Timer::comment()` |
| Start/stop instants | `Timer::started_at()`, `Timer::stopped_at()` |
| Captured timezone | `Timer::timezone()` |
| Hourly rate | `Timer::hourly_rate()`, `HourlyRate::amount()` |
| Complete ordered event list | `Timer::events()` |
| Event kind/timestamp | `TimerEvent::kind()`, `TimerEvent::at()`, `EventKind::{Paused, Resumed}` |
| Counted seconds | `domain::elapsed_seconds(timer, now)` |
| ISO values | `time::format_iso_utc` |

**Required domain accessor additions: none.** `Timer::rename` and `Timer::set_comment`
also already prove name/comment editability in every state.

Add one egui-free helper in `info_window_state.rs` for the derived optional cost:
when rate is absent return `Ok(None)` without inventing a zero row; otherwise compute
`elapsed_seconds(timer, now)?` and return
`Some(rate.amount() * (counted_seconds as f64 / SECONDS_PER_HOUR as f64))`.
Reuse the public time-unit constant and a private `MONEY_DECIMAL_PLACES = 2`
formatting-behavior constant in `info_window.rs` for both amount and cost. This is not
an additional `style.rs` visual metric. Do not store cost, recompute paused spans in UI,
or introduce rounding into persistence/domain.

Expose `InfoWindowSession::pause_resume_events(&self) -> impl Iterator<Item = &TimerEvent>`
from the egui-free state module, filtering `self.timer.events()` in source order. The
renderer consumes that iterator; it must not own a second filtering/reordering algorithm.
Unit tests collect and compare the complete filtered sequence without constructing an
egui context.

- Running cost uses the one frame `now` and therefore updates under the existing 250 ms
  running repaint cadence. Paused and stopped costs remain frozen through the existing
  `elapsed_seconds` semantics.
- If elapsed calculation returns an error, show `Cost: unavailable` for a rate-bearing
  timer rather than panicking or displaying a fabricated number. Keep the Hourly rate
  row visible.
- Display numeric values only, with no invented currency-specific or configured symbol.
  The current Timer/domain read model exposes no currency-symbol accessor and Wave 5
  owns currency/default-rate settings. The required rate and cost are still fully shown.

## R17. Task 3 visibility and History editability rules

Source inspection confirms the current card renderer already meets the valid-data
visibility requirements; preserve these behaviors rather than rebuilding card layout:

- `render_name` always renders `display_name()` and `render_timestamp` always renders
  Started for Running, Paused, and Stopped cards. Thus every active timer has name and
  start ISO visible unconditionally.
- Stopped cards render Started then Stopped; History uses those same stopped cards, so
  both dates remain visible and end ISO is always present for every valid stopped row.
- Running/Paused lifecycle buttons remain exactly state-valid; Stopped renders no
  Pause/Resume/Stop. The new Info button is a details/editing entry point, not a
  lifecycle transition, and is allowed in History.
- Existing card elapsed fallback `--:--:--` and stopped-time defensive `-` fallback are
  preserved. Domain rehydration already enforces stopped ⇔ stop timestamp present, so
  `-` is not an acceptable substitute for a valid stopped timer's ISO value.

**History edit decision: no inline name/comment editors on card rows.** Name/comment
editing is available only through that row's Info window, where it remains enabled for
stopped timers. Every other History card and info-window value is readonly. This
resolves the brief's broad “History read-only” wording together with its explicit
name/comment exception without introducing two edit models.

No rate/cost rows are added to cards in this cycle; Task 2 requires them in the info
window, while Task 3 adds no new rate-placement requirement.

## R18. Debounce, action dispatch, and frame discipline

### Debounce key contract

Introduce an app-level `DebounceAction` visible only within `app`:

- `Transition(TimerAction)` for the existing Pause/Resume/Stop gates;
- `OpenInfo` for one Info gate per timer;
- `SaveDetails` for one combined name+comment Save gate per timer.

`DebounceClock` keys its existing map by `(i64, DebounceAction)` and retains the same
`allow`/`mark_used` flow and `BUTTON_DEBOUNCE_MS = 300`. Existing card calls wrap their
`TimerAction` in `Transition`; creation continues to use only
`allow_creation`/`mark_creation_used`. Do not add Info/Save variants to the domain
`TimerAction`, transition table, or persistence transitions.

- Info and Save use `ui.add_enabled`; on every accepted click mark the appropriate gate
  before queueing. Different timers and different action kinds never block each other.
  In particular, opening Info does not block immediate Save, and Save debounce does not
  block lifecycle or Info controls.
- The Save gate applies to accepted commits, not keystrokes or dirty checks. The Info
  gate applies to accepted opens even though repeated opens are idempotent.
- Do not add a periodic repaint just to animate gates for paused/stopped-only sessions.
  Gates are time predicates evaluated whenever egui supplies a frame; running repaint
  behavior and Q1 remain unchanged.

### Drain ordering and persistence boundaries

`TempusDeckApp::update` order is fixed: one-shot initial sizing → one display
`now_unix()` → CentralPanel/cards → currently open info windows using that same `now`
→ one action drain → existing running-only repaint scheduling.

`action_drain` processes actions in queue order. OpenInfo only reads in-memory state;
SaveTimerDetails reads no clock; Create/Apply each retain their own drain-time clock
read. After every Create/Apply/Save outcome, including defensive error recovery,
synchronize open snapshots as R13/R15 require. A renderer never invokes `AppState`,
`TimerRepository`, `Timer::rename`, or `Timer::set_comment` directly.

Move the existing inline debounce tests to `src/app/debounce_tests.rs` via a `#[path]`
test module before expanding them, so `debounce.rs` stays below 200 lines. Preserve all
existing test intentions and add OpenInfo/SaveDetails independence and 299/300 ms
boundary coverage. This is a test-location change only, not a lifecycle behavior change.

## R19. Style, responsive behavior, accessibility, and performance

### Style constants and card sizing amendment

Add exactly these new visual constants to `app/style.rs`:

| Constant | Value | Use |
|---|---:|---|
| `INFO_WINDOW_DEFAULT_WIDTH` | `420.0` | Initial logical-point width of each floating info window. |
| `INFO_WINDOW_DEFAULT_HEIGHT` | `300.0` | Initial logical-point height; long content uses vertical scrolling. |
| `INFO_WINDOW_SECTION_SPACING` | `8.0` | Vertical gap between editor, save/error, detail, and event sections. |
| `INFO_COMMENT_ROWS` | `4` | Visible rows for the multiline comment editor. |

Use these in `.default_size([INFO_WINDOW_DEFAULT_WIDTH, INFO_WINDOW_DEFAULT_HEIGHT])`,
section spacing, and `.desired_rows(INFO_COMMENT_ROWS)`. Name/comment editors use
`.desired_width(ui.available_width())`; no fixed editor pixel width or infinite-width
wrap disabling is added. Use existing Body/Button/
Monospace text styles, default fonts/colors/theme, and `ui.visuals().error_fg_color` for
the inline error. No new global text-style mutation or card-specific button styling.

Because Stopped cards previously had no button row and now always contain Info, amend
the frozen conservative `CARD_HEIGHT_ESTIMATE` from **176.0 to 208.0** (a 32 pt tertiary
row allowance). Apply the universal estimate to every card rather than forking the
larger-list formula into active/history layouts. Width, fixed-height allowances, floor,
monitor-cap-last rule, and one-shot fit behavior are unchanged.

This explicitly supersedes the affected numeric expectations in Wave 2 V31 and Task 1
V49. With the Task 1 creation-row allowance still present, uncapped expectations are:

- `(0,0)` → `(560,320)` (floor unchanged);
- `(1,0)` → `(560,392)`;
- `(2,0)` → `(560,612)`;
- `(1,3)` → `(560,832)`;
- `(2,5)` and `(5,0)` → `(560,1272)`;
- 100 cards without a screen cap → height `22172`;
- the 100-card 900 px monitor cap and tiny-screen `(400,300)` result remain unchanged.

Creating/editing/opening/closing info windows never invokes main-window auto-fit. Info
windows have their own user-resizable geometry and do not modify `window_sizing.rs`
beyond updating these expected values in its tests.

### Responsive and accessibility requirements

- Vertical scrolling keeps all event rows reachable; long labels/comments wrap instead
  of being clipped. Save and Close use `horizontal_wrapped` and remain textual controls.
- Connect each visible Name/Comment label response to its editor with
  `Response::labelled_by`. Keyboard traversal reaches Name → Comment → Save changes →
  Close; multiline Comment keeps normal text editing behavior and no custom focus trap
  or global Enter/Escape handler is introduced.
- Stable per-timer egui ids keep window/editor identity independent of mutable names.
  Full-word Info/Save/Close labels and default egui contrast/focus/disabled visuals are
  mandatory; there is no icon-only info button.
- The info window is non-modal: cards and other open info windows remain interactive.
  Operator checks must include a narrow/monitor-capped main window, a long comment, and
  enough pause/resume cycles to require scrolling.

### Performance and loading budget

- Opening/synchronizing may clone only the affected in-memory snapshots. Rendering does
  no DB query, bulk timer clone, sort, active-list rebuild, or per-window AppState scan.
- Frame cost is O(open windows + their displayed pause/resume events), plus the existing
  card rendering. Repository I/O occurs only on boot, Create/Apply/Save, and defensive
  reload. Draft keystrokes and window movement perform no persistence.
- SQLite save remains synchronous; there is no async loading state, spinner, network
  request, lazy event pagination, or speculative update. Existing running-only repaint
  is the only timer-driven repaint budget.

## R20. Numbered acceptance requirements for 4.5a

Static means source inspection, unit means container tests, and operator means the real
Windows GUI. Container/static evidence does not replace operator visual interaction.

56. **V56 Window realization (static + operator):** Info opens a movable, resizable,
    non-modal in-app `egui::Window` in the existing native viewport with stable
    `("timer_info", id)` identity, title `Timer info — <display name>`, scrolling, and
    close controls. No `show_viewport_*`, second native viewport, modal dialog, or new
    dependency exists.
57. **V57 Info action on every card (static + operator):** Running shows Pause/Stop/
    Info, Paused shows Resume/Stop/Info, Stopped shows Info only, in that order and in
    the tertiary button row. Info queues OpenInfo through the debounce pattern and never
    invokes persistence or AppState inline.
58. **V58 Existing visibility preserved (static + operator):** every Running and Paused
    card always shows name and Started ISO; every Stopped/History card always shows
    Started and Stopped ISO; valid stopped rows never omit/replace end ISO. Existing
    stable order, elapsed hierarchy, and defensive fallbacks remain.
59. **V59 Core details (operator):** each info window contains editable Name and Comment
    plus readonly Started, captured Timezone, and Stopped only for a stopped timer. UTC
    values use fixed `YYYY-MM-DDTHH:MM:SSZ`; the timer's stored timezone is shown rather
    than a current-machine substitution.
60. **V60 Complete pause/resume history (static + unit + operator):** all and only
    Paused/Resumed events appear in original order with ISO timestamps across multiple
    cycles; Started/Stopped are not duplicated in this list and the no-events text is
    exact. No truncation or latest-only behavior exists.
61. **V61 Rate/cost contract (static + unit; operator only with preexisting rate-bearing data):**
    `None` hides both money rows, `Some(0)` shows zero rows, and nonzero cost equals
    rate × counted seconds/3600 at two decimals. Running cost follows frame `now`;
    paused/stopped values freeze; elapsed errors produce `Cost: unavailable`; no currency
    symbol, rate editor, or fixture-creation UI is invented.
62. **V62 Editability and History rule (static + operator):** Name and Comment editors
    and Save are usable for running, paused, and stopped timers. History cards contain
    no inline editors or lifecycle buttons; their only edit route is Info. Every other
    info datum is readonly in all states.
63. **V63 Explicit draft/save semantics (static + operator):** typing alone and focus
    loss do not persist. Save commits both copied raw drafts only when dirty and allowed;
    Enter does not submit, comment Enter inserts a newline, and Close discards uncommitted
    drafts. Blank/whitespace-only saved values normalize to `None`, including ISO name
    fallback restoration.
64. **V64 Successful persistence/reconciliation (unit + operator):** one accepted Save
    performs one transactional name/comment-only update and one AppState reload, clears
    error, resets drafts to canonical trimmed values, and updates card/title. Saved
    running, paused, and stopped values survive app restart with all events, timestamps,
    timezone, rate, and state unchanged.
65. **V65 Save error surface (static + unit):** SaveTimerDetails failure
    displays `Timer details update error: <Display>` inside that timer's window, keeps it
    open, preserves both raw drafts, performs one defensive reload, and clears the error
    on retry/success as specified. No toast/modal/logger or duplicate save occurs.
66. **V66 Multiplicity/idempotence (unit + operator):** different timers may have info
    windows open simultaneously; repeated Info for an open id neither duplicates the
    window nor resets drafts/error/snapshot. Tab switching leaves windows open and an
    unknown id performs no DB access or visible error.
67. **V67 Lifecycle while open (unit + operator):** pause/resume/stop refresh the open
    window's readonly snapshot and events without overwriting dirty drafts. Stop keeps
    the window open and exposes Stopped + editable name/comment; genuine id absence after
    reload closes it. Close/reopen after discard starts from stored values.
68. **V68 Debounce keys (static + unit + operator):** 300 ms gates are keyed by timer id
    and `Transition/OpenInfo/SaveDetails`; rapid Info/Save double-clicks queue one action,
    Save typing stays enabled, creation remains independent, and all action kinds/timers
    retain independence. Domain `TimerAction` and its transition table are unchanged.
69. **V69 Deferred action contract (static):** TabAction carries OpenInfo and a cloned
    TimerDetailsUpdate; accepted clicks mark before queueing; action_drain handles all
    variants exhaustively. Renderers contain no AppState/repository/domain mutation call,
    no SQL, and no save-time clock read.
70. **V70 Persistence boundary (static + unit):** update_details loads the existing timer,
    uses only rename/set_comment, updates only name/comment in one transaction, and never
    inserts an event or writes lifecycle/rate/timezone fields. SQL is named in
    statements.rs; schema version/DDL remain untouched.
71. **V71 Existing domain sources/no duplicate model (static):** details and event rows
    use exactly R16's existing accessors; no new Timer accessor/field or UI-owned event/
    timezone/rate model is added. Cost uses the egui-free optional helper and existing
    elapsed/time-unit functions without persisted rounding.
72. **V72 Snapshot synchronization/no frame I/O (static + unit):** open sessions clone
    snapshots only at open/action synchronization, dirty drafts survive synchronization,
    successful saves alone canonicalize drafts, and ordinary rendering performs no
    AppState lookup, bulk clone, sort, or SQLite read.
73. **V73 Visual hierarchy/style (static + operator):** only R19's four new `style.rs`
    constants are added, with R16's private money precision as the sole additional
    formatting-behavior constant; cards keep primary elapsed, secondary name/dates,
    tertiary buttons and existing text sizes/default theme. Info controls use full words
    and existing text styles, and no new global font/color/theme or fixed editor width
    appears.
74. **V74 Launch sizing amendment (unit + operator):** CARD_HEIGHT_ESTIMATE is 208 and
    all R19 numeric size expectations pass, including unchanged floor/cap precedence and
    Task 1's 40 pt creation allowance. Main-window fitting still occurs only at launch/
    first frame and never on info editing/open/close.
75. **V75 Responsive details (operator):** at default and narrow/monitor-capped sizes,
    editors use available width, Save/Close wrap accessibly, long comments/labels do not
    clip unrelated controls, and a long multi-cycle event list scrolls to its final event.
    Info windows resize without resizing the main window.
76. **V76 Accessible names/navigation (static + operator accessibility smoke):** Name and
    Comment use labelled_by for their visible labels; keyboard-only users can edit, Save,
    and Close with logical focus order; stable ids survive rename; default focus/contrast/
    disabled visuals and non-modal interaction remain intact.
77. **V77 Clock/repaint discipline (static):** there is still one display now read per
    frame shared by cards/windows, one now per drained Create/Apply only, no now for Open/
    Save, and exactly one post-drain running-only 250 ms repaint call site. No Q1 fix or
    paused/stopped periodic repaint is introduced.
78. **V78 Egui-free session tests (unit/static):** info_window_state tests use the private
    `open_timer` constructor and cover initial blank drafts, open idempotence/multiple ids,
    close discard, dirty preservation across pause/resume/stop sync, success trimming/
    reset/error clearing, failure preservation, absent-id closing, the complete ordered
    pause/resume-only filter, no-rate/zero/nonzero cost, and paused/stopped freezing.
    Production and test code in this module need no egui, SQL, repository, or wall-clock
    access.
79. **V79 Persistence edit tests (unit):** new timer_details_update tests prove editing
    and blank normalization for running, paused, and stopped timers; unknown-id failure;
    reload persistence; and byte-for-byte/domain equality of every non-name/comment field
    and ordered event list before versus after update.
80. **V80 AppState/debounce tests and file limits (unit/static):** tests cover lookup
    across active/stopped lists, update_details reload success/error behavior, all prior
    lifecycle/creation gate intentions, and OpenInfo/SaveDetails 299/300 ms plus cross-
    key independence. Existing debounce tests move to debounce_tests.rs; every src file
    remains ≤200 lines.
81. **V81 Performance/loading budget (static):** frame work follows R19's O(open windows
    + displayed events) budget with no per-frame DB/clone/sort/scan; writes occur only on
    accepted Save and existing lifecycle/create actions. No spinner, async task, event
    pagination, optimistic timer, or speculative write is present.
82. **V82 End-to-end operator flow (operator):** create a timer, open Info, edit name/
    comment, exercise at least two pause/resume cycles, verify all events and live details,
    stop while its window remains open, edit again from History, open another timer's Info
    concurrently, and restart to confirm both saved timers and readonly data persist.
83. **V83 Regression/container gate (static + container + operator):** Task 1 backdating,
    stable ordering, state-valid lifecycle actions/persistence, card dates, History/Settings
    content, initial fit once, and no-frame-DB rules regress in no way. Run Alpine
    `vm_status` first, then
    `docker compose -f /multi-time-counter/docker-compose.yml run --rm rust sh scripts/dev-checks.sh`
    must exit 0 with `ALL CHECKS PASSED`; Windows GUI evidence is recorded separately.
84. **V84 Scope/50% restriction guard (static):** implementation touches only R12's info/
    edit/visibility path, directly affected tests, and workflow-assigned documentation.
    No R21 non-goal, unrelated redesign, architectural alternative, dependency/version
    change, or Tasks 1/4/5 behavior expansion appears.

## R21. Explicit non-goals and unresolved questions

### Non-goals for Tasks 2+3

- No hourly-rate mode/configuration UI, per-timer rate editor, currency/default-symbol
  settings, rate/cost rows on cards, schema currency work, or settings implementation.
- No editing of start/stop/event timestamps, timezone, hourly rate, elapsed/cost, state,
  or initial offset; no event deletion/reordering and no existing-timer backdating.
- No Wave 4 exit-confirm/crash-restore dialogs, checkpoint scheduling/restore, close
  confirmation for dirty drafts, or any other modal dialog.
- No Task 4 lifecycle-wiring audit/redesign, Q1/stale-frame repair, blanket repaint,
  dev-check harness change, sizing-risk repair, APPDATA fallback change, or Task 5
  consolidation/docs/checkpoint work.
- No separate OS viewport/native second window, window-session persistence, dirty-draft
  recovery, focus-loss autosave, per-keystroke persistence, or implicit close-save.
- No inline card name/comment editing, History search/filter/deletion, lifecycle buttons
  on stopped rows, toast/success dialog, async save, or network/API integration.
- No local-time conversion, timezone setting, event pagination/truncation, layout
  orientation switch, repeated main-window auto-fit, custom fonts/theme/icons, new crate,
  crate upgrade, version bump, database migration, or global installation.
- No modification of Task 1 behavior beyond the explicitly required window-sizing test
  expectation amendment caused by the new Stopped-card Info row.

### Unresolved questions for the Planner

**None.** The specification selects the window realization, multiplicity, edit/commit
model, History edit route, error behavior, debounce keys, persistence contract, numeric
money presentation, and sizing amendment. Any deviation requires a Planner-led spec
amendment before implementation; it is not an implementer-level choice.
