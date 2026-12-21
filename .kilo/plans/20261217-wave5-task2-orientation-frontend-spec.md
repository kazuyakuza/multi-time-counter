# Task 2 Front-end Technical Specification — Layout Orientation Applies to the Whole App

- **Workflow step:** 4.1a only
- **Date:** 2026-12-20
- **Authority:** `.agent/todos/20261209/20261209-todo-7-wave5-settings-hourly-rate.md`, Task 2 only
- **Branch/version context:** `feat/wave5-settings-hourly-rate`, Cargo package `0.4.0`
- **Baseline spec:** `.kilo/plans/20261217-wave5-task1-settings-tab-frontend-spec.md` (Task 1 is DONE; its orientation-selector R3 deliberately persisted the value without applying it)
- **Status:** normative implementation specification except for the explicitly open decisions DT2-1–DT2-3, which the Task 2 4.1b plan must resolve before coding
- **Step boundary:** no implementation, `src/` edit, container gate, Windows runtime verification, TODO edit, or commit is performed by this document

## 1. Scope and technical baseline

Task 2 makes the persisted `layout.orientation` setting effective: the shell adopts the cached orientation at boot, an accepted orientation update switches the shell field and re-fits the window once through the reserved `fit_window_to_content` hook, and all three tabs re-render in the chosen arrangement. No new setting, control, persistence mechanism, or style token is introduced.

| Concern | Fixed baseline |
|---|---|
| Application | TempusDeck, native Windows desktop; no web frontend |
| Language | Rust 1.99.1, edition 2021 |
| GUI | `eframe`/`egui` 0.31.1, immediate mode |
| Orientation value | `settings::LayoutOrientation::{Vertical, Horizontal}`, aliased as `WindowOrientation` in `app/window_sizing.rs` — already shared since Task 1; no second enum, no rename |
| Sizing math | Frozen Wave 2 module `src/app/window_sizing.rs`: `content_size`, `vertical_content_size`, `horizontal_content_size`, `base_minimum`, `minimum_size`, `constrain_size` (floor → monitor cap LAST; `None` = no cap, no retry) — reused unchanged |
| Fit hook | Existing `TempusDeckApp` private `tempus_deck_app/window.rs::fit_window_to_content` (orientation-dispatched, sends `MinInnerSize` then `InnerSize`) — called, not modified |
| Drain | Existing `ActionDrain::drain_settings_update` in `action_drain/settings.rs` — extended only with the orientation-switch classification; no new `TabAction` variant, no new `SettingsUpdate` variant |
| Debounce | Reuses the Task 1 orientation gate (`allow_layout_orientation` / `mark_layout_orientation_used`, 300 ms) — no new gate, no sentinel id |
| Styling | Zero new `style.rs` tokens; all existing card/window/section metrics frozen |
| Renderer rule | `tabs.rs` dispatches per orientation; no per-tab fork into duplicate implementations (conventions line: layout switching re-renders the same content in a different arrangement) |
| Validation | Egui-free tests plus the existing container gate after implementation; real Windows GUI behavior is operator-validated |

The following remain binding unchanged: the two shell repaint call sites, one post-render `ActionDrain`, boot-only settings reads with drain-only dual writes, `window.geometry` capture/clean-exit write, `launch_size` precedence (restored geometry first), timer lifecycle/ordering, History Remove/Restore, info windows, checkpointing, close interception, and all Task 1 Settings-tab structure (sections, order, About, error row, gates, drafts).

### Explicitly out of scope

- **Task 3:** per-timer hourly-rate behavior; Task 4: consolidated docs/audit (only the Task 2 portions of conventions/architecture/structure updates happen at Task 2 documentation time).
- Any new setting value, `AppSettings` field, logical key, codec, SQLite schema change, portable-format change, dependency, dialog, native viewport, or persistence mechanism.
- Any auto-resize other than the one orientation-switch fit; any per-frame sizing/monitor polling; any change to `launch_size`, `apply_initial_window_size_once`, or `capture_geometry_snapshot` logic.

## 2. Fixed design decisions and 4.1b decision inputs

### 2.1 Fixed decisions

1. **One orientation source:** the shell's private `orientation: WindowOrientation` field is the single runtime authority for sizing/arrangement. It is initialized at boot from the cached resolved `AppSettings` and updated only by an accepted drained orientation update. Renderers read the shell field (passed through `TabView`), never the settings cache, so the shell and the arrangement can never disagree mid-frame.
2. **Drain classifies, shell acts:** `ActionDrain` cannot own the fit hook (`fit_window_to_content` lives on `TempusDeckApp`). The drain reports the accepted orientation through a new `orientation_switch: Option<WindowOrientation>` parameter field (set to `Some(new)` exactly on successful `SettingsUpdate::LayoutOrientation`), which the shell consumes once after `drain.drain` returns: update `self.orientation`, then call `fit_window_to_content(ctx)`. Exact transport is DT2-2.
3. **Follow-up frame re-renders:** the fit and the new arrangement both take effect on the drain's already-classified immediate follow-up repaint (settings outcomes return `true` per Task 1 R17); the draining frame itself keeps rendering the old arrangement. No extra repaint site, no second follow-up, no gate-expiry repaint.
4. **Content parity:** vertical and horizontal arrangements render the same cards, sections, labels, actions, and ordering — only the container/layout direction changes. No tab is forked; no content is added or removed per orientation.
5. **List arrangement matches frozen formulas:** horizontal card lists render cards in ONE row whose width matches `row_width(count)` (the frozen `horizontal_content_size` input); vertical lists keep stacked cards matching `stack_height(count)`. Wrapped-row card layouts are rejected because they contradict both frozen formulas (see DT2-3).
6. **Sizing discipline unchanged:** the orientation-switch fit reuses `content_size(self.orientation, self.timer_counts())` → `constrain_size` (floor at the orientation base minimum → monitor cap LAST; monitor `None` sends the uncapped value once, never polled/retried). Minima: vertical `(max(MIN_WINDOW_WIDTH, VERTICAL_MIN_WINDOW_WIDTH), MIN_WINDOW_HEIGHT)` = (520, 320); horizontal `(MIN_WINDOW_WIDTH, max(MIN_WINDOW_HEIGHT, HORIZONTAL_MIN_WINDOW_HEIGHT))` = (480, 320). All constants frozen.
7. **Geometry persistence unchanged:** `capture_geometry_snapshot` and the clean-exit `window.geometry` write continue to operate on whatever orientation is active; a user resize after the auto-fit is kept (no later auto-resize). Boot restore (`apply_initial_window_size_once`) keeps restored-geometry-first precedence, now constrained by the boot orientation's minima instead of always-vertical.
8. **No-op and failure semantics:** clicking the already-selected radio queues nothing and never re-fits (Task 1 R3, reused). A failed orientation save preserves the shell field, triggers no fit, and surfaces the existing inline error row; the switch happens only after the complete required dual save succeeds.

### 2.2 Open architect decisions DT2-1–DT2-3 — mandatory Task 2 4.1b outputs

| ID | Decision | Candidate options and constraints |
|---|---|---|
| **DT2-1** | Settings-tab horizontal arrangement | The TODO requires the Settings tab to re-render in the chosen arrangement. Recommended: in `Horizontal`, the five R1 sections (fixed left-to-right order = R1 top-to-bottom order, About right-most/last in reading order) are laid out as one `horizontal_wrapped` row of self-contained vertical section columns inside `egui::ScrollArea::both()`; in `Vertical`, the existing Task 1 vertical ScrollArea form is kept byte-identical. Alternative: Settings keeps its vertical form under both orientations (weaker compliance with the TODO's "AND the Settings tab"). Pin exact column composition, inner wrapping of the hourly section, and that the selector row stays outside both containers. No new style token either way. |
| **DT2-2** | Orientation-switch transport drain → shell | Recommended: new parent-private `ActionDrain` field `orientation_switch: Option<WindowOrientation>` initialized `None` per drain, consumed and reset by the shell right after `drain.drain`. Alternatives: a drain outcome struct returned by `drain`, or passing `&mut self.orientation` into the drain. The chosen mechanism must keep `drain_settings_update`'s signature/`bool` return and stay within the file caps of `action_drain.rs` and `tempus_deck_app.rs`. |
| **DT2-3** | Horizontal card-list scrolling container | Recommended: `egui::ScrollArea::both()` containing ONE non-wrapped `ui.horizontal` row of cards (Running and History), horizontally scrollable when `row_width` exceeds the capped window; matches the frozen `horizontal_content_size`/`row_width` formulas exactly. Alternative: `horizontal_wrapped` card rows — rejected for the list itself because wrapped rows break both the frozen width and height estimates; wrapping remains reserved for control rows per conventions. Pin empty-list label placement ("No active timers." / "No stopped timers.") and that the creation/action rows and Restore row stay outside the scroll container in both orientations. |

## 3. Component, state, and module contracts

No new top-level module and no new file is required by this spec. All changes are bounded extensions of existing files; exact placement of anything that would break a cap is DT2-2/file-cap territory for the 4.1b plan (§R11).

| File | Required responsibility |
|---|---|
| `src/app/tempus_deck_app.rs` | `with_state` reads `app_state.settings().layout_orientation()` before moving `AppState` (same pattern as `exit_behavior`) and initializes `orientation` from it instead of the hardcoded `Vertical`. After `drain_actions`, consume the drain's orientation-switch report: assign `self.orientation` and call the existing `fit_window_to_content(ctx)` exactly once when an accepted orientation update was drained. No other constructor/frame-order change. |
| `src/app/tempus_deck_app/window.rs` | `fit_window_to_content` and `current_constraints` are called unchanged; both already dispatch on `self.orientation`. No signature or logic edit is required by this spec. |
| `src/app/action_drain.rs` / `src/app/action_drain/settings.rs` | Add the DT2-2 orientation-switch report field; on successful `SettingsUpdate::LayoutOrientation(new)` set `Some(new)` in the settings success path (alongside the existing exit-copy/error/reconcile handling). Failure, non-orientation updates, and no-op clicks leave it `None`. No clock read, no timer access, no new persistence. |
| `src/app/tabs.rs` | Read the shell orientation from `TabView` (new read-only field fed from the shell field) and dispatch each card list container per orientation: `Vertical` = the existing `ScrollArea::vertical()` + stacked cards; `Horizontal` = the DT2-3 container + one row of cards. The Settings tab dispatches per DT2-1. Creation/action rows, Restore row, and the selector row stay outside every scroll container in both orientations. No content/label/order change. |
| `src/app/style.rs` | No changes. Zero new tokens; `CARD_SPACING`, card metrics, section spacing, minima, and chrome constants are all reused as-is. |
| `src/settings/*` | No changes. The `LayoutOrientation` value/codec/default are already shipped by Task 1. |

`TabView` gains one read-only field (`orientation: WindowOrientation` or equivalent). If its construction would exceed the `max-arguments`/file rules, use the existing parameter-object pattern — never widen visibility or add public mutable fields. `TimerCard`, `SettingsTabView`, `SettingsSession`, `DebounceClock`, and `AppSettingsStore` contracts are unchanged.

## 4. Normative requirements

### R1 — Boot orientation initialization and unchanged launch sizing

- `TempusDeckApp::with_state` keeps its two-argument signature and initializes `orientation: WindowOrientation` from `app_state.settings().layout_orientation()` (cached, resolved, default `Vertical` when no source says otherwise) instead of the current hardcoded `Vertical` literal.
- `main.rs::initial_window_size` / `launch_size` precedence is unchanged: a valid restored `window.geometry` inner size wins; the fallback content estimate stays the VERTICAL formula with `screen: None` exactly as frozen (the monitor is unknown before the window exists; the first frame clamps).
- The first-frame one-shot pass `apply_initial_window_size_once` runs exactly once with the boot orientation: the restore path constrains the restored size at the boot orientation's base minimum; the fallback path calls `fit_window_to_content` with the boot orientation. Neither path re-runs later.
- The shell field and the cached `AppSettings.layout_orientation()` start equal; Task 2 adds no reconciliation pass, no re-read, and no drift correction.

### R2 — Accepted orientation update switches the shell and fits the window once

- When the drain accepts `SettingsUpdate::LayoutOrientation(new)` (complete dual save succeeded), the shell must, in the same post-drain step: set `self.orientation = new` and call `fit_window_to_content(ctx)` exactly once. The fit uses `content_size(self.orientation, self.timer_counts())` → `constrain_size` (orientation floor → monitor cap LAST; monitor `None` = uncapped, no retry) → `send_constrained_size` (`MinInnerSize` first, then `InnerSize`).
- The existing settings success side effects are preserved in full: exit-behavior cache refresh, error-row clear, hourly-defaults reconciliation only for defaults updates, `repaint_required = true`.
- On a failed orientation save: shell field unchanged, no fit call, no viewport command, inline `Settings save error: {error}` row per Task 1; `repaint_required = true` is still returned for the error presentation.
- The fit timer counts come from the existing `timer_counts()` (active ∪ stopped vs stopped lengths), independent of which tab is selected; this is frozen behavior and is not tab-aware.

### R3 — Re-fit exclusivity: only the explicit orientation change re-fits

- No later frame, tab switch, timer create/pause/resume/stop/action, History Remove/Restore, info-window operation, checkpoint event, geometry capture, or other settings update (segment/exit/mode/defaults, accepted or failed) may send any viewport size command or call `fit_window_to_content`.
- Clicking the already-selected orientation radio queues nothing (Task 1 R3) and therefore re-fits nothing. The 300 ms orientation debounce remains the accepted-change gate.
- After the orientation fit, the user may reposition/resize freely; those sizes are captured for the clean-exit `window.geometry` write and are never overridden (only a subsequent accepted orientation change fits again).
- The shell keeps exactly two repaint call sites (`request_repaint` for the drain classification, RUNNING-only 250 ms tick); the orientation path reuses the existing classification and adds none.

### R4 — Whole-app arrangement re-render (Running, History, Settings)

- **Running:** `Vertical` = the existing `ScrollArea::vertical()` with stacked cards (unchanged rendering). `Horizontal` = the DT2-3 container rendering the same `active_timers_newest_first()` cards in one row (`row_width` sizing basis). The initial-time input row and the `New timer`/`Pause all` wrapped action row stay above/outside the scroll container in both orientations.
- **History:** `Vertical` = unchanged stacked list. `Horizontal` = the DT2-3 container rendering the same `stopped_timers()` cards in one row. The conditional `Restore` row and its `HISTORY_ACTION_SPACING` gap stay above/outside in both orientations. Card content, per-card `Remove`, ordering, and empty-state labels are identical in both orientations.
- **Settings:** dispatch per DT2-1; the section inventory, fixed order, control matrix, gates, drafts, error row, and About-last rule of Task 1 R1–R9 hold in both orientations. The selector row stays outside every Settings container.
- No tab is forked into per-orientation duplicates; the same renderers/delegates are reused with a container/orientation dispatch. No new heading, label, control, or spacing token appears in either orientation.

### R5 — Debounce gate reuse and renderer discipline

- The orientation change uses the existing `allow_layout_orientation` / `mark_layout_orientation_used` gate (300 ms). No new gate, no sentinel timer id, no new `DebounceAction` key is added; the orientation gate stays independent of all other gates.
- Renderers still queue actions only; they never touch repositories, files, `fit_window_to_content`, viewport commands, or shell fields directly. Only the shell, after the drain, mutates `self.orientation` and calls the hook.
- The settings renderers' cached-value display after restart (Task 1 OP-T1-4) is unchanged; the radio now also reflects the shell's live orientation after an accepted in-session change, because both derive from the same accepted value.

### R6 — Style tokens and visual policy: zero new tokens

- `style.rs` gains nothing. All orientation rendering reuses existing metrics: `CARD_WIDTH_TARGET` 520, `CARD_HEIGHT_ESTIMATE` 208, `CARD_SPACING` 12, `WINDOW_HORIZONTAL_CHROME` 40, `WINDOW_VERTICAL_CHROME` 184, `EMPTY_LIST_HEIGHT` 48, `EMPTY_LIST_WIDTH` 520, minima, and `SETTINGS_SECTION_SPACING` 12.
- No per-orientation text style, color, theme, font, or per-widget style override; no numeric-literal spacing in renderers. Card-local metrics apply identically in both orientations.

### R7 — Persistence, geometry, and store boundaries unchanged

- `window.geometry` remains solely owned by the geometry store/pipeline; `layout.orientation` stays a settings key (`layout.orientation`, values `vertical`/`horizontal`) inside the Task 1 dual-save (SQLite + portable file). Task 2 changes neither mechanism, nor precedence, nor codec.
- The accepted orientation update writes both backends through `AppState::update_settings` exactly as Task 1 R12; the shell switch happens only after that success. There is no orientation write from `on_exit`, a renderer, or a frame accessor.
- The clean-exit geometry write under a horizontal session captures the horizontal-session constrained geometry; no extra geometry state is added.

### R8 — Sizing math and monitor handling are frozen

- No change to `window_sizing.rs` formulas, constants, minima, floor/cap order, `launch_size`, or `constrain_size`. The only permitted `window_sizing_tests.rs` additions are tests for genuinely NEW pure decisions of this task (none are currently specified — if the 4.1b plan introduces a pure helper, e.g. for the switch report, its tests go there; otherwise the suite is untouched).
- Monitor cap-last and `None`-behavior apply identically on the orientation-switch fit; a `None` monitor on the switch frame sends the uncapped value once and never retries or polls.

### R9 — Tests (egui-free, no new test files)

- Extend `src/app/action_drain/settings_tests.rs` (existing pattern, no new file) to cover: an accepted orientation update returns `true`, updates only the cached orientation field, reports the switch exactly once, leaves timer lists/events untouched; a failed orientation update preserves the shell/cached value, reports no switch, and records the error; a non-orientation settings update reports no switch; two queued updates drain in order with independent fields.
- Extend the shell-level test surface only if the 4.1b plan extracts a pure switch-decision helper; then its tests live beside that helper, keeping files ≤200 lines and bodies ≤50 lines.
- `window_sizing_tests.rs` is extended ONLY for new pure sizing decisions per R8; all existing suites (sizing, geometry, debounce, drain, settings store, domain) remain authoritative and unchanged. Static verification proves the shell field initialization, the single post-drain fit call site, and the per-orientation container dispatch; egui-free tests do not claim pixel/click evidence.

### R10 — File caps, boundaries, and implementation restrictions

- Every touched `src/` file stays ≤200 lines; function/test bodies ≤50 lines; nesting ≤2; methods ≤2 arguments or parameter objects; members private by default; self-documenting names; single-section boolean conditions (compound predicates behind named helpers); no commented-out code, no magic numbers.
- Specification-time line counts to recheck before coding: `tempus_deck_app.rs` 183, `tabs.rs` 175, `action_drain.rs` ~190, `window.rs` 95, `action_drain/settings.rs` 41. If adding the orientation initialization, the drain field, or the tabs dispatch would break a cap, the 4.1b plan must specify the extraction (e.g. a small shell helper child or a tabs dispatch helper) — the implementer may not compress unrelated code, delete comments/tests, or widen visibility.
- `tempus_deck_app.rs` gains only: one field initialization source change, the post-drain consume-and-fit step, and no new public members. `action_drain.rs` gains only: the DT2-2 field, its initialization, and its consumption path. `tabs.rs` gains only: the orientation field and container dispatch. No other file is touched beyond what this spec lists.
- If these boundaries cannot fit, STOP and return to the planner; do not choose DT2-1/2/3 locally.

### R11 — Required implementation gate

After implementation, call `alpine-vm_vm_status`, then run exactly:

```text
docker compose -f /multi-time-counter/docker-compose.yml run --rm rust sh scripts/dev-checks.sh
```

Required: exit code 0 and `ALL CHECKS PASSED` (fmt-check, locked check, all tests, clippy). Host Cargo is prohibited. No gate runs during this 4.1a step, and container success is never Windows GUI/resize/monitor evidence.

### R12 — Documentation, evidence, and scope boundaries

At Task 2's later documentation step: update `docs/egui-ui-conventions.md` (the reserved Wave 5 hook paragraph: the hook is now CALLED on accepted orientation change; the per-orientation tab arrangements; zero new tokens), `.agent/project-info/architecture.md` (orientation data flow: cached boot init → accepted drain → shell field → fit + arrangement), and `.agent/project-structure.md` (any 4.1b-approved extraction, current line reality). Carry OP-T2-1..6 into the 4.5a report as PENDING. Do not modify the TODO, create another TODO, implement Tasks 3/4, change version/roadmap/brief, add a changelog entry, or claim runtime resize behavior from container output.

## 5. Verification matrix

The 4.5a verifier records PASS/FAIL with file/line or test-log evidence for every row. GUI/resize/monitor claims remain operator evidence.

| ID | Requirement | Acceptance evidence |
|---|---|---|
| V1 | R1 | `with_state` initializes `orientation` from the cached `AppSettings` (no hardcoded `Vertical`); two-arg signature kept; `launch_size`/`initial_window_size` precedence and the one-shot first-frame pass are unchanged in code. |
| V2 | R2 | Exactly one post-drain consume step assigns the shell field and calls `fit_window_to_content` on accepted orientation success; failure path assigns nothing and sends no viewport command. |
| V3 | R3 | Static/diff evidence: no viewport command or fit call outside `apply_initial_window_size_once`'s fallback and the single orientation-switch site; no-op and failed orientation interactions cannot re-fit; the two repaint call sites remain the only ones. |
| V4 | R4 | Running/History card lists dispatch containers per orientation with identical content/order/empty labels; action/creation/Restore rows stay outside the scroll containers in both orientations; Settings dispatch follows the pinned DT2-1 arrangement with Task 1 structure intact. |
| V5 | R5 | Only the existing orientation gate is used; no new gate/sentinel/`DebounceAction` key exists; renderers perform no direct shell/viewport mutation. |
| V6 | R6 | `style.rs` diff is empty; no new token, color, font, or per-widget override; existing metrics reused in both orientations. |
| V7 | R7 | Dual-save path, `layout.orientation` key/codec, clean-exit geometry write, and geometry ownership show no Task 2 modification; the shell switch is strictly post-success. |
| V8 | R8 | `window_sizing.rs` logic is unchanged; any test addition there is limited to new pure decisions; floor → monitor-cap-last and `None` behavior reused as frozen. |
| V9 | R9 | Drain tests cover accepted/failed/non-orientation update switch reporting and granular ordering without new test files; existing suites pass unweakened. |
| V10 | R10 | Every touched file meets 200/50-line, depth, argument, privacy, naming, condition, commented-code, and magic-number rules; the 4.1b plan rechecked caps and specified any required extraction. |
| V11 | R11 | Container gate exits 0 with `ALL CHECKS PASSED`; no host Cargo command was used. |
| V12 | R12 | Conventions/architecture/structure updated accurately for Task 2 only; OP-T2-1..6 carried with honest PENDING/results; no Task 3/4 behavior or scope change in the diff. |

## 6. Operator checklist additions

All items are **PENDING** by definition in this specification and require a real Windows operator pass with the Task 2 executable. Container success cannot mark any item passed.

### OP-T2-1 — Boot with saved Horizontal (fresh window)

Set `Horizontal list`, close cleanly, delete/absent the persisted geometry source per the Task 1 mechanism, relaunch: the window opens fitted per the horizontal formula (width from the larger list's row width, height ≈ card height + chrome, floored at (480, 320), capped by the monitor), Running shows cards in one horizontal row, History the same, Settings shows the DT2-1-pinned horizontal arrangement. Repeat with `Vertical list` restored and confirm the default vertical fit/arrangement.

### OP-T2-2 — Boot with restored geometry under each orientation

With a persisted window.geometry, relaunch under each orientation: the restored size is kept (floored at the CURRENT orientation's base minimum, monitor-capped) and the tabs render in the saved orientation. Confirm the restored-geometry-first precedence was not replaced by a content fit, and that the shell orientation equals the saved setting on first frame.

### OP-T2-3 — Live switch re-renders the whole app and fits once

On the Settings tab, select the other orientation: within one follow-up frame the window refits (one smooth resize, no oscillation) and the selected tab re-renders in the new arrangement; switch to Running and History and confirm both render in the new arrangement with identical content/order. Switch back and confirm both directions work. Click the already-selected radio: nothing queues, no resize occurs. Rapidly alternate radios: only gate-accepted changes (≥300 ms apart) save/apply, unrelated settings controls are never blocked.

### OP-T2-4 — Persistence, restart, and clean-exit geometry under both orientations

Save an orientation, close cleanly, reopen: the setting, arrangement, and shell orientation restore. Manually resize in each orientation, close cleanly, reopen: the resized geometry restores (within the active orientation's minima) and the orientation did not reset. Verify the portable file and SQLite both carry the changed `layout.orientation` value per the Task 1 mechanism and that a clean exit still wrote geometry.

### OP-T2-5 — Fit exclusivity, many-card, and narrow-window behavior

In each orientation, create/pause/resume/stop timers, switch tabs, use History Remove/Restore, open info windows, and change segment/exit/mode settings: the window never auto-resizes after the orientation fit. Seed many timers (e.g. 10+) in Horizontal: the window caps at the monitor width and the row scrolls horizontally without height growth; in Vertical the window caps at monitor height and scrolls vertically. Shrink the window below the minimum in each orientation: the floor holds at (520, 320) vertical / (480, 320) horizontal. Simulate a settings save failure (controlled per the Task 1 D4 procedure): no orientation switch, no resize, inline error row appears, previously applied arrangement continues.

### OP-T2-6 — Keyboard accessibility in both orientations

Tab-focus the orientation radios and activate with Enter/Space in each orientation: the accepted change re-renders and refits exactly like mouse clicks. Confirm keyboard navigation reaches every control in both orientations' arrangements (cards, action rows, Restore, all Settings sections including About), scroll containers are reachable in both directions, disabled-state visuals follow egui defaults, and no orientation traps focus or hides content.

## 7. 4.5a traceability and completion criteria

Task 2 front-end verification must report R1–R12 and V1–V12 individually, cite source/test evidence, and carry OP-T2-1..6 as PENDING until real Windows evidence exists. Any implementer change to the boot initialization source, the single-fit-site rule, the drain classification, the per-orientation containers, DT2-1/2/3 outcomes, or the zero-token policy is a specification deviation, not a local implementation detail. DT2-1–DT2-3 are valid only when explicitly decided in the Task 2 4.1b plan.

Implementation is specification-complete only when:

1. The shell boots with the cached orientation and the accepted drained orientation update is the ONLY runtime path that mutates it and calls the fit hook — exactly once per accepted change.
2. All three tabs re-render in the chosen arrangement with identical content, no forks, no new tokens, and frozen sizing/minima/monitor discipline.
3. Launch sizing, geometry persistence, dual settings persistence, debounce gates, repaint classification, and all Task 1 Settings behavior are untouched.
4. Required egui-free tests pass within the file caps and the container gate passes, while every Windows operator item remains honestly PENDING until executed.
