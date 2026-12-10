# Task 5 — 4.5a Front-end Implementation Verification

> Date: 2026-12-10  
> Branch / HEAD: `feat/wave2-ui-polish` / `36f469a`  
> Implementation commits: `81f1e50` (boot), `34e0d0e` (sizing), `36f469a` (documentation/comments)  
> Binding specification: `.kilo/plans/20261209-wave2-app-shell-tabs-frontend-spec.md` §R5 and §R7 V29–V35  
> Task plan: `.kilo/plans/20261210-wave2-ui-polish-task5-window-sizing.md`

## 1. Verification Method and Limits

- Statically inspected HEAD source, tests, commit diffs, and the recorded container-gate log.
- No application code was changed, no commits were created, and no Cargo/build/test command was rerun.
- `git diff 34e0d0e..HEAD -- src` contains documentation-comment changes only in `style.rs` and `window_sizing.rs`; executable source is unchanged since the cited green gate.
- Real Windows rendering was not executed. Visual fit, actual outer-window bounds, scrolling, and interactive resize behavior are therefore marked **NOT-VERIFIABLE**, not inferred from unit tests.

Status meanings: **MET** = required static/unit evidence is present; **NOT-VERIFIABLE** = operator GUI evidence is required; **FAIL** = implementation contradicts the specification.

## 2. Verdict Table

| Item | Status | Evidence / diff against specification |
|---|---|---|
| **R5.1 / V29 — preloaded boot and error path** | **MET** | `main` calls `boot_app_state()` before constructing `NativeOptions` or calling `run_native` (`src/main.rs:21-30`). Boot order is data dir → DB path → connection → repository → timezone → `AppState::new` (`src/main.rs:46-58`). `main` returns `Result<(), Box<dyn Error>>` and propagates boot/eframe errors (`src/main.rs:21,39-40`). `BootError::{DataDir, Storage, Timezone}` and `From<StorageError>` / `From<GetTimezoneError>` remain intact (`src/app/boot_error.rs:9-14,36-46`). |
| **R5.1 / V29 — sole constructor** | **MET** | `TempusDeckApp::with_state` receives preloaded state, applies style once, creates debounce, selects Running, and sets `size_applied: false` (`src/app/tempus_deck_app.rs:27-38`). The `run_native` closure uses that constructor (`src/main.rs:30-39`). Source search found no executable `TempusDeckApp::new` or alternate booting constructor; the only remaining `new` mention is a doc comment. |
| **R5.3 / V29 — initial builder size** | **MET** | Builder retains explicit title/resizable and uses `initial_window_size(&app_state)`, not fixed `[600.0, 400.0]` (`src/main.rs:23-29`). The helper calls `content_size(active.len(), stopped.len(), None)` before `run_native` (`src/main.rs:63-69`). Boot/data exports and `content_size` are exposed as required (`src/app/mod.rs:18-25`). |
| **R5.2 / V30 — minimum sizing and underflow safety** | **MET** | Exact R5.2 constants are present (`src/app/style.rs:29-43`). Zero count selects `EMPTY_LIST_HEIGHT`; nonzero count uses `(count - 1)` only in the nonzero branch, preventing card-count underflow (`src/app/window_sizing.rs:32-39`). Independent width/height floors precede the cap (`src/app/window_sizing.rs:22-29`). Tests assert `(0,0,None) == (560,320)`, one card at the floor, and two-card growth (`src/app/window_sizing_tests.rs:3-16`). |
| **R5.2 / V31 — larger tab, stopped cards, stable width** | **MET** | Both launch paths pass active and stopped counts (`src/main.rs:64-67`; `src/app/tempus_deck_app.rs:58-61`). The estimator uses `max(timer_count, stopped_count)`, never their sum (`src/app/window_sizing.rs:22`). Tests prove `(1,3,None) == (560,696)`, equivalent larger-list cases, and count-independent width (`src/app/window_sizing_tests.rs:18-30`). Stopped cards therefore affect initial height whenever History is the larger list. |
| **R5.2 / V32 — screen-cap formula and precedence** | **MET** | `clamp_to_screen` runs after flooring and applies independent `min` operations; the cap wins on a tiny screen (`src/app/window_sizing.rs:25-29,41-49`). Tests assert `(100,0,Some((800,900))) == (560,900)` and `(0,0,Some((400,300))) == (400,300)` (`src/app/window_sizing_tests.rs:32-40`). |
| **V32 — actual Windows cap and long-list usability** | **NOT-VERIFIABLE** | Static code requests the correct cap and Running/History retain vertical `ScrollArea`s (`src/app/tabs.rs:70-75,107-115`). No real Windows check established the final outer-window bounds, small-monitor behavior, or scroll usability. See Q-T5-02 and Q-T5-03. |
| **R5.3 / V33 — first-frame API and one-shot guard** | **MET** | First `update` calls `apply_initial_window_size_once` before panel rendering (`src/app/tempus_deck_app.rs:88-93`). The guard returns after the first call and sets the flag before fitting (`src/app/tempus_deck_app.rs:40-49`). Monitor data uses exactly `ctx.input(|input| input.viewport().monitor_size)` (`src/app/tempus_deck_app.rs:55-57`); no `screen_rect`/`inner_rect` substitution exists. One `ViewportCommand::InnerSize(Vec2::new(...))` is sent per helper invocation (`src/app/tempus_deck_app.rs:63-65`). `None` maps to the uncapped estimate and is not retried, as specified. |
| **R5.3 / V34 — launch-only structural behavior** | **MET** | A fresh constructor always initializes `size_applied` to false (`src/app/tempus_deck_app.rs:30-37`), so every process launch gets a fit. The only fit call site is the one-shot guard (`src/app/tempus_deck_app.rs:43-55`); no create/pause/resume/stop/tab path calls it. No manual-size persistence was introduced. |
| **V34 — observed relaunch and in-session behavior** | **NOT-VERIFIABLE** | Requires operator confirmation that manual size is discarded on reopen and that create/pause/resume/stop/tab switching do not resize the actual window. |
| **R5.3 — Wave 5 hook** | **MET** | Unguarded, reusable `fit_window_to_content(&self, ctx)` is separate from the launch guard (`src/app/tempus_deck_app.rs:43-66`). No layout switch or size-retention UI was added, matching the hook-only scope. |
| **V35 — static regression/scope guard** | **MET** | Update order remains initial sizing → render → drain → running-only 250 ms repaint (`src/app/tempus_deck_app.rs:89-115`). Selector/headings/actions remain outside list scroll areas (`src/app/tabs.rs:49-85,107-120`). In-memory state reload/merge/sort remains in `reload_from_db`, not the renderer (`src/app/app_state.rs:44-57`). Commit diff shows only the six planned sizing files plus the three planned boot files; protected tab/card/AppState/debounce files are unchanged. |
| **V35 — interactive regressions and out-of-scope UI** | **NOT-VERIFIABLE** | Static scope is compliant, but actual action drain, ticking, scrolling, and absence of unexpected interactive behavior require the operator regression pass. |
| **Recorded gate after `34e0d0e`** | **MET (cited, not rerun)** | `logs/checks/dev-checks-20261210T205834Z.log` records 157 tests running (`:289`), all eight sizing tests passing (`:319-325,335`), `157 passed; 0 failed` (`:448`), and `PASS test`, `PASS clippy`, `ALL CHECKS PASSED` (`:462-465`). The log timestamp is after the `34e0d0e` commit timestamp; `36f469a` changed comments/docs only. |

## 3. Front-end Quality Issues and Fix Steps

These are residual quality risks, not observed static spec failures. Constants and formula are frozen by R5.2, so any behavioral adjustment requires planner/spec amendment rather than silent implementer tuning.

### Q-T5-01 — Fixed estimates are not validated against real 1–3 card layout

**Severity:** Medium  
**Evidence:** Every card is assigned the same 176 px estimate (`src/app/style.rs:34-37`), while active cards render one timestamp plus buttons and stopped cards render two timestamps without buttons (`src/app/timer_card.rs:31-40,66-89`). Actual group-frame, separator, text, button, wrapping, and spacing metrics are not measured. The renderer also adds `CARD_SPACING` after every card, including the last (`src/app/timer_card.rs:40`), while the formula models only `count - 1` gaps (`src/app/window_sizing.rs:33-38`). Tests validate arithmetic, not rendered content bounds.

At the pinned values, one/two/three cards estimate to **320 / 508 / 696 px**. One card exactly meets the floor, so any under-estimate in card/fixed chrome can make the initial list scroll instead of fully fitting. Different name lengths or platform text metrics can increase the drift.

**Fix / validation steps:**

1. On Windows, launch separately with 1, 2, and 3 active cards, then with History as the larger list; include a long timer name.
2. Compare actual required inner heights with 320 / 508 / 696 and verify that the final card and its buttons/dates are fully visible without initial scrolling when below the monitor cap.
3. If drift is visible, record measured worst-case heights at supported DPI/text scaling and have the planner amend R5.2 constants/formula, or explicitly approve a measured-layout sizing design. Do not locally change the frozen constants.

### Q-T5-02 — Monitor cap is applied to inner size without native chrome/work-area allowance

**Severity:** Medium  
**Evidence:** Monitor dimensions are passed directly to `content_size` (`src/app/tempus_deck_app.rs:55-62`), and the result is sent as `ViewportCommand::InnerSize` (`src/app/tempus_deck_app.rs:63-65`). The cap is the full supplied monitor dimension (`src/app/window_sizing.rs:43-47`), with no reservation for native title bar/borders or taskbar/work area. A long list can therefore request an inner height equal to the monitor height, while the outer frame additionally includes native decorations. On a tiny screen the cap intentionally overrides the floor, potentially leaving very little list viewport below controls that remain outside the `ScrollArea`.

**Fix / validation steps:**

1. Operator-test a long list on a small monitor and at high DPI, with the Windows taskbar visible.
2. Verify the complete outer window stays on screen, title bar and controls remain reachable, and the vertical list scrolls to the final card.
3. If the outer window exceeds usable bounds, amend the plan to cap against usable work-area dimensions and account for native window chrome (or use a platform-level outer-size constraint). Preserve the required cap-after-floor precedence.

### Q-T5-03 — Missing first-frame monitor information leaves a long window uncapped

**Severity:** Medium residual risk; explicitly accepted by R5.3  
**Evidence:** `monitor_size == None` becomes `screen == None`, which applies no cap (`src/app/tempus_deck_app.rs:56-62`; `src/app/window_sizing.rs:47-49`). The flag is already true, so later frames cannot retry (`src/app/tempus_deck_app.rs:43-49`). The test pins the resulting uncapped 100-card height at 18,932 px (`src/app/window_sizing_tests.rs:42-45`). This matches V33 but cannot satisfy the broader “never larger than the screen” outcome if Windows supplies no monitor data on that first frame.

**Fix / validation steps:**

1. During the Windows operator pass, confirm long-list launches actually receive the capped size on the first frame.
2. If an uncapped launch occurs, escalate for a spec amendment: either defer the one-shot fit until monitor data is available or query monitor bounds through an approved pre-launch/native path.
3. Do not add polling/retries under the current R5.3 contract; it explicitly forbids them.

## 4. Required Operator Completion Set

1. **Content fit:** empty, 1–3 active cards, and History larger than Running; include long names and both timestamp lines.
2. **Screen bounds:** long list on normal and small/high-DPI monitors; verify outer-window bounds and vertical scrolling.
3. **Launch semantics:** manually resize, close, reopen; confirm fit recurs and manual size is not retained.
4. **No session refit:** create, pause, resume, stop, and switch tabs; confirm no automatic resize.
5. **Regression pass:** selector/headings/actions remain visible, empty texts remain correct, ticking and actions still behave as before.

## 5. Overall Verdict

**STATIC / UNIT PASS — OPERATOR ACCEPTANCE PENDING.** V29–V31, V32’s formula/tests, V33, the Wave 5 hook, and static V35 requirements are met; no FAIL or unauthorized structural/scope deviation was found. Task 5 is not fully visually verified until V32’s Windows cap/scroll check, V34, and V35’s interactive checks pass. The three quality risks above should be included in overall 4.5b verification and operator handoff.
