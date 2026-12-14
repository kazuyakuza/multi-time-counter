# 20261214 Operator Feedback — Task 2 Front-end Technical Specification

## Timer card restyle, human-readable timestamps, and lifecycle icon buttons

- Workflow step: 4.1a only.
- Authority: `.agent/todos/20261214/20261214-todo-1.md`, Task 2 only.
- Stack: Rust 2021, `eframe`/`egui` 0.31.1, native Windows desktop. There is no web
  framework, TypeScript configuration, routing, HTTP API, or navigation change in this
  task.
- Implementation status: NOT implemented by this specification. R IDs are binding
  requirements; V IDs are the acceptance criteria to use in step 4.5a.

## 1. Fixed decisions and boundaries

1. Card name text changes from 24-point Heading text to **20-point bold proportional
   text**. Card timestamp text uses **16-point proportional text**.
2. Every Started/Stopped timestamp display in cards and info-window readonly details
   changes to **From:/To:** and uses the new human formatter. Pause/resume event
   timestamps in the info window use the same formatter.
3. The exact human format is **`YYYY-MM-DD HH:MM UTC`**, for example
   **`2026-12-14 17:05 UTC`**. Seconds are truncated, never rounded. This is fixed for
   implementation; OP-T2-7 asks the operator to confirm UTC and minute precision.
4. Rendering remains UTC-based. The stored timezone identifier is presentation metadata,
   not a UTC offset or a timezone database. Local conversion would require historical
   offset/DST machinery that is outside this std-only task. The explicit `UTC` suffix
   prevents the value from being mistaken for captured-local-time rendering.
5. The info window is included for consistency. Its editor order, session behavior,
   Timezone/rate/cost rows, and event ordering do not change.
6. `Timer::display_name()` is a name fallback, not a Started/Stopped timestamp field.
   Its existing ISO fallback remains unchanged because the project brief explicitly
   requires an ISO date/time default name. Changing that domain behavior is out of scope.
7. No new dependency, custom font, image asset, theme, color, routing, persistence, or
   timezone-conversion mechanism is introduced.

## 2. Current ISO display-site inventory

These are all `format_iso_utc` display call sites under `src/app/`; persistence call
sites are intentionally excluded from presentation changes.

| Site | Current behavior | Required Task 2 behavior |
|---|---|---|
| `src/app/timer_card.rs:73` | `Started: <ISO>` on every card | `From: <human UTC>` on every card |
| `src/app/timer_card.rs:75-79` | `Stopped: <ISO>` on stopped cards, `-` fallback | `To: <human UTC>` on stopped cards, `To: -` fallback |
| `src/app/info_window_details.rs:40` | Readonly `Started: <ISO>` | Readonly `From: <human UTC>` |
| `src/app/info_window_details.rs:86-93` | Readonly `Stopped: <ISO>` on stopped timers, `-` fallback | Readonly `To: <human UTC>`, `To: -` fallback |
| `src/app/info_window_details.rs:75-82` | `Paused: <ISO>` / `Resumed: <ISO>` in original event order | Same labels/order with `<human UTC>` values |

`src/app/info_window.rs:85` uses `display_name()` only for the window title, and
`src/app/timer_card.rs:49` uses it for the name. Neither is a Started/Stopped render
site; both retain the existing name semantics stated above. SQLite storage continues to
use `persistence/storage_codes.rs` and `format_iso_utc` without modification.

## 3. Binding requirements

### R1 — Component and file contracts

- Keep `TimerCard<'a>` as the single card component for Running, Paused, and Stopped.
  Its four-field param object (`stored_timer`, `now`, `debounce`, `actions`) and its
  construction from `tabs.rs` do not change.
- Keep `InfoDetails::new(session, now)` and `InfoDetails::show(ui)` contracts unchanged.
  `info_window.rs` requires no renderer contract change.
- Production implementation is limited to `src/app/timer_card.rs`, `src/app/style.rs`,
  `src/app/info_window_details.rs`, `src/time/mod.rs`,
  `src/time/iso_date_time.rs`, `src/time/iso_fields.rs`, and the new
  `src/time/human_date_time.rs` with its inline tests.
- Do not alter `AppState`, `TabAction`, `ActionDrain`, domain transitions, repositories,
  window sizing, tabs, info-window sessions, or the `info_window.rs` editor renderer.

### R2 — New style constants

Add exactly these logical-point constants to `src/app/style.rs`:

| Constant | Value | Consumer |
|---|---:|---|
| `TIMER_NAME_TEXT_SIZE: f32` | `20.0` | Card name `RichText` |
| `TIMER_TIMESTAMP_TEXT_SIZE: f32` | `16.0` | Card From/To `RichText` |
| `ACTION_ICON_TEXT_SIZE: f32` | `28.0` | Pause/Resume/Stop glyph `RichText` |
| `ACTION_ICON_BUTTON_SIZE: f32` | `44.0` | Square lifecycle button minimum width and height |
| `ACTION_ICON_SPACING: f32` | `8.0` | Horizontal gap between lifecycle icon buttons |

- Use these constants in `timer_card.rs`; no numeric text/icon/button/spacing override
  may remain in that renderer.
- Keep `HEADING_TEXT_SIZE` 24, `BODY_TEXT_SIZE` 18, `BUTTON_TEXT_SIZE` 16,
  `ELAPSED_TEXT_SIZE` 32, `CARD_SECTION_SPACING` 8, and `CARD_SPACING` 12 unchanged.
- Keep `CARD_HEIGHT_ESTIMATE` 208 and every Task 1 window-sizing alias/formula unchanged.
  The separate Info row remains included in that conservative estimate.
- `style::apply(ctx)` and the app-wide text styles remain unchanged; the new values are
  card-local `RichText`/button metrics, not new global text styles.

### R3 — Card name presentation

- Render `display_name()` with `RichText::new(name).strong().size(TIMER_NAME_TEXT_SIZE)`
  in the existing proportional family. Do not use `.heading()` for the card name.
- Preserve the name-first position and its immediately following `ui.separator()`.
- The name remains display-only. No inline name/comment editor is added to a card.

### R4 — Card timestamp labels, size, and visibility

- Always render `From: {format_human_utc(timer.started_at())}` at 16 points.
- Render `To: ...` only for `TimerState::Stopped`. Use the human formatter when
  `stopped_at()` is present and the exact fallback `To: -` when it is absent.
- Running and Paused cards have no To row. Stopped cards show From then To, in that order.
- Use proportional 16-point timestamp text, smaller than the 20-point name. Do not use
  the 18-point Body override or raw ISO text for these rows.

### R5 — Human formatter public contract

- Add private module `src/time/human_date_time.rs`, declared as
  `mod human_date_time;` in `src/time/mod.rs` and re-exported with
  `pub use human_date_time::format_human_utc;`.
- Required signature:

  `pub fn format_human_utc(timestamp: UnixSeconds) -> String`

- Required output pattern and formatting semantics:

  `"{:04}-{:02}-{:02} {:02}:{:02} UTC", year, month, day, hour, minute`

- The function is pure, deterministic, std-only, infallible, allocates one result String,
  reads no clock/timezone, and performs no localization. It drops the seconds field by
  truncation; for example `17:05:59Z` becomes `17:05 UTC`, never `17:06 UTC`.

### R6 — Shared UTC decomposition and ISO preservation

- Extract the existing Unix-seconds-to-UTC-fields decomposition from
  `iso_date_time.rs::format_iso_utc` into a `pub(super)` helper in `iso_fields.rs`.
  The helper accepts the raw `i64` Unix seconds and returns the existing `IsoFields`.
- Reuse `div_euclid(SECONDS_PER_DAY)`, `rem_euclid(SECONDS_PER_DAY)`, the existing time
  unit constants, and `civil_date::civil_date_from_days`. Keep field visibility no wider
  than `pub(super)` within `time`; do not create a crate-public fields type.
- Make both `format_iso_utc` and `format_human_utc` consume that shared helper. Do not
  duplicate calendar/clock decomposition in `human_date_time.rs`.
- `format_iso_utc`, `parse_iso_utc`, storage codecs, persisted values, and all domain
  timestamps keep their existing behavior and signatures. Human formatting is a display
  adapter only.

### R7 — UTC rendering decision

- Card and info-window timestamp values use UTC and end with the literal `UTC`.
- Do not call `iana-time-zone`, `machine_timezone()`, the captured timer timezone, or any
  OS/local offset API from the formatter or renderers.
- Keep the info-window `Timezone: <captured string>` row unchanged; it is not used to
  reinterpret the UTC timestamp.
- OP-T2-7 explicitly confirms this product decision. Any request for local-time output
  requires a planner/spec amendment rather than an implementer-selected conversion.

### R8 — Card formatter integration

- Replace both card display uses of `format_iso_utc` with `format_human_utc` and remove
  the obsolete card import.
- Do not change elapsed formatting: `elapsed_seconds` plus `format_hhmmss` with all
  segments visible and `--:--:--` on error remains unchanged.
- Do not replace or wrap `display_name()` with the date formatter; R1's name semantics
  and the brief's ISO unnamed-timer fallback remain intact.

### R9 — Info-window readonly date integration

- In `info_window_details.rs`, replace the readonly Started row with
  `From: {format_human_utc(...)}` and the stopped-only Stopped row with `To: ...`,
  preserving `To: -` for a missing stop value.
- Keep `Paused:` and `Resumed:` event labels, original event order, complete filtering,
  and the empty message `No pause/resume events.` unchanged; format every event value
  with `format_human_utc`.
- Remove `format_iso_utc` from this renderer. Keep the fixed R14 body order and the
  Timezone/Hourly rate/Cost rows unchanged. Info-window readonly rows retain their
  existing Body sizing; the new 16-point constant is card-only.

### R10 — Card layout structure

Use this top-to-bottom structure for every card:

1. Name at 20-point bold, then separator.
2. One non-wrapping horizontal counter/action row:
   - left: the existing 32-point monospace elapsed readout;
   - right: only the state-valid lifecycle icon buttons, vertically centered with the
     counter and aligned to the card's right edge.
3. `CARD_SECTION_SPACING`, then From and conditionally To timestamps.
4. `CARD_SECTION_SPACING`, then a separate tertiary row containing only `Info`.
5. Existing `CARD_SPACING` after the card.

- Implement the counter row as left-to-right for the elapsed label followed by a nested
  `egui::Layout::right_to_left(egui::Align::Center)` region for the lifecycle buttons.
- The action region uses `ACTION_ICON_SPACING` for `item_spacing.x`; do not introduce a
  hard-coded spacer. Stopped cards render the same counter row with no lifecycle icons.
- Preserve primary elapsed, secondary name/dates, tertiary actions. Moving lifecycle
  icons into the counter row must not make them visually replace or precede the counter.

### R11 — Lifecycle icon-button presentation

Use glyph `RichText` buttons with default egui fonts/colors/theme:

| Action | Exact glyph | Unicode | Tooltip/accessibility label |
|---|---|---|---|
| Pause | `⏸` | U+23F8 | `Pause` |
| Resume | `▶` | U+25B6 | `Resume` |
| Stop | `⏹` | U+23F9 | `Stop` |

- Build each button from `RichText::new(glyph).size(ACTION_ICON_TEXT_SIZE)` and set
  `Button::min_size(Vec2::splat(ACTION_ICON_BUTTON_SIZE))`.
- Do not use image assets, emoji variations selectors, custom fonts, extra visible words,
  color-only state indicators, or per-card ad hoc styling.
- Replace the old visible full-word lifecycle `button_label` content with a single
  action-to-glyph mapping. Retain a single action-to-label mapping for tooltip and
  accessibility metadata so the three actions cannot drift semantically.

### R12 — State validity and visual order

The exact existing `TimerState` match remains authoritative:

| State | Lifecycle icons visible left to right | Info |
|---|---|---|
| Running | Pause, Stop | Present |
| Paused | Resume, Stop | Present |
| Stopped | None | Present |

- There is no Start button and no Resume button on a Running card.
- Because the action region is right-to-left, add Stop first and Pause/Resume second so
  the resulting visual order is the table above, with Stop rightmost.
- Do not infer validity from elapsed values, timestamps, list membership, or enabled
  debounce state.

### R13 — Debounce and deferred actions

- Preserve the existing per-timer/per-action gate lookup using
  `DebounceAction::Transition(action)`, `ui.add_enabled(enabled, button)`, then on an
  accepted click `mark_used(...)` followed by `TabAction::Apply { timer_id, action }`.
- The 300 ms window, disabled appearance, independent action keys, action drain, domain
  transition, and persistence behavior remain unchanged.
- Tooltip/accessibility decoration must not move the click gate, mark the gate early, or
  bypass `response.clicked()`.
- No action is applied inline in the renderer and no repaint/clock call is added.

### R14 — Info button placement and semantics

- Keep the exact visible text `Info`, existing Button text sizing, `OpenInfo` debounce
  gate, and `TabAction::OpenInfo` queueing unchanged.
- Place Info alone in the bottom tertiary row after the timestamp section for every
  state, including Stopped/History. It is not part of the right-aligned lifecycle group.
- Info remains the details/editing entry point, never a lifecycle transition. Its window
  identity, multiplicity, editing, Save, and Close semantics are outside this restyle.

### R15 — Accessibility and keyboard behavior

- Lifecycle controls remain real `egui::Button` widgets, preserving focus, disabled
  behavior, and Space/Enter activation through `Response::clicked()`.
- Attach `on_hover_text` with the exact Pause/Resume/Stop label.
- After creating each response, attach
  `WidgetInfo::labeled(WidgetType::Button, enabled, label)` through `widget_info` so the
  accessible name is the word, not an unexplained glyph. Keep `enabled` equal to the
  debounce result.
- The 44-by-44 logical-point minimum target applies to every lifecycle icon. Existing
  default focus visuals and contrast remain; no color override is allowed.
- The full-word Info button needs no new accessibility metadata.

### R16 — Responsive and visual acceptance

- Add no breakpoints or orientation-specific card forks. The same card works in current
  vertical lists and the existing horizontal sizing path.
- At the supported card width/minimum window width, the elapsed readout and at most two
  44-point icons fit on one row without overlap, clipping, or wrapping. Lists retain
  their existing scrolling and user resize behavior.
- Long-name behavior remains the existing Label behavior; do not add truncation,
  ellipsis, horizontal card scrolling, or a new name-width policy.
- The 32-point elapsed readout remains visually dominant over 20-point names, 16-point
  timestamps, and 28-point glyphs. The 44-point value is the button target, not a larger
  glyph size.

### R17 — Preserved runtime, sizing, and performance behavior

- Keep running-list ordering, stop/history movement, info-window lifecycle, elapsed
  ticking, the single post-drain running-only repaint call, and one display clock read
  per frame unchanged.
- Do not modify persisted-geometry restoration, first-frame sizing, resize guards,
  `CARD_HEIGHT_ESTIMATE`, or Task 1 tests/formulas. If actual rendering later disproves
  the 208 estimate, escalate for a spec amendment instead of local constant tuning.
- Human formatting is O(1) per displayed timestamp and adds no DB reads, clock reads,
  timers, threads, caches, or per-frame repaint requests. Allocation remains comparable
  to the existing ISO string formatting.
- No new crate, font, glyph image, or generated resource is added, so there is no new
  bundle/font loading or lazy-loading work in this task.

### R18 — Formatter test matrix and regression tests

Add inline tests in `human_date_time.rs` covering this exact matrix:

| Input | Expected output | Purpose |
|---|---|---|
| `UnixSeconds::new(0)` | `1970-01-01 00:00 UTC` | Epoch and zero padding |
| `UnixSeconds::new(86_399)` | `1970-01-01 23:59 UTC` | End of day and seconds truncation |
| `UnixSeconds::new(-1)` | `1969-12-31 23:59 UTC` | Euclidean pre-epoch behavior |
| `UnixSeconds::new(951_782_400)` | `2000-02-29 00:00 UTC` | Leap-day decomposition |
| `UnixSeconds::new(1_767_225_600)` | `2026-01-01 00:00 UTC` | Modern date regression |
| `parse_iso_utc("2026-07-09T08:07:06Z").unwrap()` | `2026-07-09 08:07 UTC` | Nonzero single-digit fields and truncation |
| `parse_iso_utc("2026-12-14T17:05:59Z").unwrap()` | `2026-12-14 17:05 UTC` | Operator example, no rounding |

- Reuse `parse_iso_utc` only as a test input constructor for the last two readable cases;
  production human formatting takes `UnixSeconds`, not ISO text.
- Keep all existing `iso_date_time.rs` tests unchanged and passing, especially exact ISO
  output and ISO round trips after shared decomposition.
- Existing debounce, domain, persistence, info-window state, and window-sizing suites
  are regression coverage; do not weaken or rewrite their expectations for this task.
- Follow the convention that thin egui renderers carry no new unit tests. UI-only R10-R16
  items are verified by source inspection plus OP-T2 checks.

### R19 — Code-quality and container-gate acceptance

- Keep every changed source file below 200 lines and methods below 50 lines; preserve
  maximum nesting depth 2, maximum 2 explicit parameters, single-section boolean
  conditions, self-documenting names, and private-by-default helpers.
- No commented-out old button/ISO implementation, hard-coded renderer metrics, global
  installation, host Cargo invocation, or unrelated cleanup is allowed.
- After implementation, run only the project container gate from the Alpine VM after
  `vm_status`:

  `docker compose -f /multi-time-counter/docker-compose.yml run --rm rust sh scripts/dev-checks.sh`

- Exit code 0 and `ALL CHECKS PASSED` are required. The Windows GUI checks remain
  operator-run; container success does not mark OP-T2 items passed.

### R20 — Documentation and checklist updates

During the implementation cycle's documentation step:

- Update `docs/egui-ui-conventions.md` sections 4, 11, and 12 so they no longer require
  Heading names, Body ISO timestamps, full-word lifecycle buttons, or readonly ISO text.
  Record the five R2 constants, From/To labels, UTC human format, right-aligned icon row,
  tooltip/accessibility labels, and unchanged Info placement.
- Update `.agent/project-structure.md` for `human_date_time.rs`, the shared time helper,
  and the new card/style descriptions. Update architecture/context descriptions only
  where they would otherwise continue to claim ISO timestamp display.
- Do not change the brief's ISO default-name requirement, storage ISO contract, or any
  unrelated task's documentation.
- Add OP-T2-1 through OP-T2-8 below to the operator validation record as PENDING until
  actually exercised on Windows.

## 4. Step 4.5a verification criteria

| ID | Passing condition | Requirement mapping |
|---|---|---|
| V1 | Only R1 production files/contracts change; TimerCard and InfoDetails callers need no adaptation and unrelated modules are untouched. | R1 |
| V2 | All five R2 constants have exact values and are consumed; no new numeric size/spacing literal exists in `timer_card.rs`; all prior global constants remain unchanged. | R2, R3, R4, R11 |
| V3 | Card name is proportional, strong, 20-point, followed by separator; it is no longer Heading-sized and remains readonly. | R3 |
| V4 | Every card has 16-point `From:`; only stopped cards have `To:`; missing stop is exactly `To: -`; no Started/Stopped card label remains. | R4, R8 |
| V5 | `time::format_human_utc(UnixSeconds) -> String` is re-exported from the specified module and emits exactly `YYYY-MM-DD HH:MM UTC`, truncating seconds. | R5 |
| V6 | Every R18 matrix row passes, including zero padding, leap day, pre-epoch, and the two no-rounding cases. | R5, R18 |
| V7 | ISO formatting/parsing and storage are byte-compatible; all pre-existing time/domain/persistence tests pass and no persistence file changes. | R6, R17, R18 |
| V8 | Cards, readonly details, and pause/resume events all display explicit UTC without local/machine timezone conversion; the Timezone row is unchanged. | R7, R9 |
| V9 | Info readonly rows use From/To and human values; Paused/Resumed labels, complete order/filtering, empty message, rate/cost, and R14 body order remain intact. | R9 |
| V10 | Source layout and Windows rendering show elapsed left and state-valid icons right in one centered row, then dates, then separate Info; stopped has no empty lifecycle buttons. | R10 |
| V11 | Exact U+23F8/U+25B6/U+23F9 glyphs, 28-point text, 44-point square minimum, and 8-point icon gap are used with default fonts/colors and no assets. | R11 |
| V12 | Running shows Pause+Stop, Paused shows Resume+Stop, Stopped shows neither; Stop is rightmost and validity comes only from the exact state match. | R12 |
| V13 | Debounce lookup, disabled rendering, mark-then-queue order, 300 ms tests, deferred Apply behavior, and independent Info gate are unchanged. | R13 |
| V14 | Full-word Info appears alone below dates in every state, uses OpenInfo debounce/queueing, and never appears in the lifecycle icon group. | R14 |
| V15 | Each icon has its exact hover label and enabled-aware WidgetInfo button label; Tab focus and Space/Enter activation work; disabled controls do not click. | R15 |
| V16 | At supported card/window widths there is no counter/icon overlap or wrapping; hierarchy, scrolling, resize, long-name behavior, and orientation independence match R16. | R10, R16 |
| V17 | Repaint cadence, clock reads, list ordering, info lifecycle, 208 card estimate, and all Task 1 geometry/sizing behavior and tests are unchanged. | R17 |
| V18 | No dependency/asset/DB/repaint/cache addition occurs; formatting remains O(1) and no per-frame behavior beyond existing string presentation is introduced. | R5, R17 |
| V19 | New tests are confined to the pure formatter; existing renderer-test policy and all regression expectations remain intact. | R18 |
| V20 | Changed files/methods obey line, depth, argument, boolean, privacy, no-commented-code, and no-hard-coded-metric rules; no unrelated cleanup appears. | R19 |
| V21 | The exact VM/container gate exits 0 with `ALL CHECKS PASSED`; no Cargo command was run on the Windows host. | R19 |
| V22 | The specified conventions/structure descriptions no longer contradict the implementation, and unrelated brief/storage/name requirements were not rewritten. | R20 |
| V23 | OP-T2-1 through OP-T2-8 are recorded and individually marked only after operator evidence; UTC/local preference is explicitly captured at OP-T2-7. | R7, R20 |
| V24 | `Timer::display_name()` and its ISO unnamed-timer fallback are unchanged, and no raw `format_iso_utc` display call remains in the two R8/R9 renderers. | R1, R6, R8, R9 |

## 5. Operator-checklist additions (all initially PENDING)

- **OP-T2-1 — Running card visual hierarchy:** create or inspect a named running timer.
  Confirm the name is slightly smaller than before and bold, From is smaller than the
  name, elapsed remains dominant, and large Pause/Stop glyphs sit at the counter's right.
- **OP-T2-2 — Pause/debounce/resume:** activate Pause and attempt a rapid second
  activation. Confirm the disabled debounce behavior remains, the paused card changes to
  Resume+Stop only, card position/elapsed behavior is unchanged, and Resume works after
  its gate is open.
- **OP-T2-3 — Stop and History:** stop a timer and inspect its History card. Confirm
  From/To are both human UTC strings, no lifecycle icon remains, To is below From, and
  the full-word Info button remains below the dates.
- **OP-T2-4 — Info-window consistency:** for a timer with pause/resume history, open
  Info in running/paused and stopped states. Confirm From/To and every Paused/Resumed
  value use the same human UTC format, with no raw `T...Z` timestamp in those rows;
  Timezone/rate/cost/edit/Save/Close behavior is unchanged.
- **OP-T2-5 — Glyph, tooltip, and keyboard access:** on Windows confirm all three glyphs
  render without missing-glyph boxes, hover shows Pause/Resume/Stop, keyboard focus is
  visible, Space/Enter activates only the focused valid action, and disabled buttons do
  not activate.
- **OP-T2-6 — Layout and resizing:** inspect running, paused, and stopped cards at the
  supported minimum/card width and after user resizing/scrolling. Confirm no overlap,
  clipping, icon wrapping, hierarchy inversion, or unexpected auto-resize; Info stays in
  its own bottom row.
- **OP-T2-7 — Product decision confirmation:** confirm acceptance of UTC display with
  minute precision in the exact form `2026-12-14 17:05 UTC`. If local time or seconds are
  required instead, record that as a planner/spec amendment, not an implementation
  failure to silently repair.
- **OP-T2-8 — Persistence regression:** close/reopen the app and confirm timestamps and
  elapsed/history behavior are unchanged, the UI still shows the same human UTC instants,
  and stored values remain ISO. Verify no extra window sizing or list-order regression.

## 6. Explicit non-goals

- No local timezone conversion, DST/offset database, locale-specific month names, or
  user-selectable date format.
- No change to elapsed HH:MM:SS visibility, timer state transitions, persistence, list
  ordering, History behavior, creation controls, window geometry, or orientation logic.
- No removal/restyle of Info, no inline card editing, no changes to info-window editors,
  and no change to the ISO-based unnamed-timer display-name fallback.
- No implementation, plan approval, subsequent Critical Workflow step, or Windows
  operator result is claimed by this document.
