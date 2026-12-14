# 20261214 Operator Feedback — Task 2 Front-end Implementation Verification

- Workflow step: **4.5a only**, Task 2 (Timer card restyle).
- Authoritative spec: `.kilo/plans/20261214-feedback-task2-card-restyle-frontend-spec.md`.
- Implementation plan: `.kilo/plans/20261214-feedback-task2-card-restyle.md`.
- Applied simplification: `.kilo/plans/20261214-feedback-task2-simplify.md` (S1).
- Branch: `feat/operator-feedback-batch`.
- Verified HEAD: `d1e885235f3870e77fd391174cd48c808baa323e` (`d1e8852`).
- Verification basis: commit diff, current source at the same HEAD, documentation cross-check, and the prescribed Linux container gate.
- Windows GUI testing was **not** performed. No operator check is marked passed from source inspection or container evidence.

## 1. Result summary

| Result group | PASS | FAIL | PENDING-OPERATOR |
|---|---:|---:|---:|
| R1–R20 | 17 | 0 | 3 |
| V1–V24 | 21 | 0 | 3 |
| Combined R/V checks | **38** | **0** | **6** |
| OP-T2-1..8 | 0 | 0 | **8** |

**Source implementation verdict: PASS. Full visual/runtime acceptance: PENDING-OPERATOR.**

The six pending R/V rows are R10/R15/R16 and V10/V15/V16. Their source portions pass; their explicit Windows rendering, keyboard, resize, clipping, and activation portions await OP-T2 evidence.

## 2. Evidence and scope

### 2.1 Commit and worktree

- `git log -1 --format=%H` returned the verified HEAD above.
- `git status --short --branch` before this report showed branch `feat/operator-feedback-batch` and no tracked modifications. The only listed files were the three supplied untracked Task 2 spec/plan/simplification documents.
- `git diff d1e8852^ d1e8852 --name-only` listed exactly seven production files and four documentation files:

  - Production: `src/time/human_date_time.rs`, `src/time/mod.rs`, `src/time/iso_date_time.rs`, `src/time/iso_fields.rs`, `src/app/style.rs`, `src/app/timer_card.rs`, `src/app/info_window_details.rs`.
  - Documentation: `docs/egui-ui-conventions.md`, `.agent/project-structure.md`, `.agent/project-info/architecture.md`, `.agent/project-info/context.md`.

- Diffs were empty for `Cargo.toml`, `Cargo.lock`, `src/domain/`, `src/persistence/`, `src/app/tabs.rs`, `src/app/info_window.rs`, `src/app/tempus_deck_app.rs`, `src/app/window_sizing.rs`, and `src/app/window_geometry.rs`.
- `git diff d1e8852^ d1e8852 --check` exited successfully with no whitespace-error output.

### 2.2 Container gate

After `alpine-vm_vm_status` reported the VM running and SSH-reachable, the exact allowed command ran on the Alpine VM:

```text
docker compose -f /multi-time-counter/docker-compose.yml run --rm rust sh scripts/dev-checks.sh
```

Result from `logs/checks/dev-checks-20261214T224348Z.log`:

- Exit code: **0**.
- `fmt-check`: PASS.
- `check`: PASS.
- `test`: PASS, **231 passed; 0 failed**.
- `clippy`: PASS.
- Final line: **`ALL CHECKS PASSED`**.
- All seven `time::human_date_time` tests passed; all existing ISO, debounce, domain, persistence, info-window state, ordering, geometry, and sizing tests passed.
- No Cargo command was run on the Windows host.

## 3. Binding requirement results (R1–R20)

| ID | Status | Evidence / remaining evidence |
|---|---|---|
| R1 | PASS | Only the seven authorized production files changed. `TimerCard` retains its four fields (`timer_card.rs:23-28`) and `tabs.rs:132-141` constructs it unchanged. `InfoDetails::new`/`show` retain their contracts (`info_window_details.rs:25-35`), called unchanged at `info_window.rs:107-113`. No state, action, repository, sizing, tab, session, or editor renderer changed. |
| R2 | PASS | `style.rs:37-45` defines exactly 20/16/28/44/8. Consumers are `timer_card.rs:48,59,135-136,164`. Existing global values remain at `style.rs:26-34,47-89`; `CARD_HEIGHT_ESTIMATE` remains 208 at line 58. `apply` remains limited to the prior global styles at lines 94-117. |
| R3 | PASS | `timer_card.rs:43-50` uses `display_name()`, proportional `RichText`, `.strong()`, the 20-point constant, then `ui.separator()`. There is no `.heading()` or inline editor. |
| R4 | PASS | `timer_card.rs:95-104` always renders From and renders To only for `TimerState::Stopped`; `stopped_row_text` at lines 155-161 preserves exactly `To: -`. `timestamp_label` at lines 163-165 applies the 16-point constant. No Started/Stopped card labels or raw ISO calls remain. |
| R5 | PASS | Private `mod human_date_time;` and public re-export are at `time/mod.rs:5,13`. `human_date_time.rs:12-18` has the required `UnixSeconds -> String` signature and exact `YYYY-MM-DD HH:MM UTC` format. Seconds are omitted, not rounded; no clock, OS timezone, localization, or extra allocation is present. |
| R6 | PASS | `iso_fields.rs:77-92` contains the shared `pub(super)` Euclidean decomposition; fields remain `pub(super)` at lines 28-35. Both ISO (`iso_date_time.rs:9-15`) and human (`human_date_time.rs:12-18`) formatters consume it. Parsing and storage signatures/behavior are unchanged. |
| R7 | PASS | Both renderers use the explicit-UTC formatter. No local/machine timezone call was added. The captured Timezone row remains unchanged at `info_window_details.rs:43`. Product acceptance of UTC/minute precision remains OP-T2-7, not an implementation deviation. |
| R8 | PASS | Card imports and both timestamp paths use `format_human_utc` (`timer_card.rs:18,95-104,155-160`). Elapsed behavior remains `elapsed_seconds` + all-visible `format_hhmmss` + `--:--:--` (`timer_card.rs:80-93`). Name fallback is not wrapped in the human formatter. |
| R9 | PASS | Info readonly From/To use the human formatter (`info_window_details.rs:37-45,87-95`). Paused/Resumed labels, filtering, original iteration, and exact empty message remain at lines 67-84. Timezone/rate/cost logic and Body sizing are unchanged. |
| R10 | PENDING-OPERATOR | Source passes: name → counter/action row → dates → separate Info (`timer_card.rs:31-40`); non-wrapping horizontal row and nested right-to-left Center region are at lines 53-64. Windows alignment, no-overlap, and visual order await OP-T2-1/3/6. |
| R11 | PASS | `timer_card.rs:134-153` uses only U+23F8, U+25B6, U+23F9 and one glyph/label mapping each. Buttons use the 28-point text and square 44-point constants; no variation selector, image, custom font, color, or extra visible word was found. |
| R12 | PASS | Exact state match is at `timer_card.rs:66-77`: Running adds Stop then Pause, Paused adds Stop then Resume, Stopped adds none. With right-to-left layout this yields Pause/Resume then Stop visually, with Stop rightmost. Validity derives only from timer state. |
| R13 | PASS | Lifecycle gate order remains allow → add_enabled → response.clicked → mark_used → deferred Apply (`timer_card.rs:106-120`). Info retains its independent gate (`123-130`). The 300 ms and independence tests passed in the gate log at lines 350-357. No inline transition, repaint, or clock call was added. |
| R14 | PASS | `TimerCard::show` calls Info alone after the second section gap for every state (`timer_card.rs:31-40`). The full-word Info/OpenInfo behavior is unchanged at lines 123-130; Info is absent from the lifecycle match. |
| R15 | PENDING-OPERATOR | Source passes: real enabled buttons, exact hover labels, and enabled-aware `WidgetInfo::labeled(WidgetType::Button, ...)` are at `timer_card.rs:106-120`; 44-point targets are at lines 134-137. Windows glyph rendering, focus visibility, Space/Enter, and disabled activation await OP-T2-2/5. |
| R16 | PENDING-OPERATOR | Source has no orientation fork, truncation, ellipsis, horizontal card scrolling, or new name policy; elapsed remains 32-point and glyphs 28-point. Minimum-width overlap/clipping/wrapping, scrolling, resize, and hierarchy await OP-T2-6. |
| R17 | PASS | Runtime/sizing/list/info modules have empty diffs. `CARD_HEIGHT_ESTIMATE` remains 208. Existing ordering, ticking, info lifecycle, geometry, and sizing tests all pass. Human formatting adds only O(1) presentation work in existing render calls. |
| R18 | PASS | `human_date_time.rs:25-75` contains exactly the seven required matrix rows, including epoch, day end, pre-epoch, leap day, modern date, nonzero single-digit fields, and the no-rounding operator example. Gate log lines 511-517 show all seven passing; existing ISO tests at lines 518-540 also pass unchanged. No renderer tests were added. |
| R19 | PASS | File totals are 76/139/179/17/117/165/95 lines, all below 200; methods are below 50 lines and new helpers are private or spec-limited `pub(super)`. No commented-out implementation, renderer metric literal, host Cargo invocation, or production scope creep was found. Gate evidence is exit 0 + `ALL CHECKS PASSED`. |
| R20 | PASS | Conventions §§4/11/12 record the new hierarchy, five constants, From/To human UTC text, icons, accessibility, and Info placement. Structure and architecture match the implementation. Brief/domain ISO fallback and storage contracts were not rewritten. OP-T2-1..8 are recorded below as PENDING. |

## 4. Acceptance criterion results (V1–V24)

| ID | Status | Evidence / remaining evidence |
|---|---|---|
| V1 | PASS | Exact seven-file production scope and unchanged callers/contracts confirmed by commit diff and source cross-reference. |
| V2 | PASS | Five exact constants are present and consumed. No numeric text/icon/button/spacing literal remains in `timer_card.rs`; prior global constants and `apply` are unchanged. |
| V3 | PASS | Strong proportional 20-point name, trailing separator, readonly `display_name()`, and no Heading override at `timer_card.rs:43-50`. |
| V4 | PASS | From always; To only stopped; exact `To: -`; 16-point timestamps; no Started/Stopped card labels or raw ISO card values. |
| V5 | PASS | Required private module/public re-export, signature, exact format, zero padding, and second truncation are implemented and tested. |
| V6 | PASS | Seven of seven R18 matrix tests passed in the container; no matrix row is absent. |
| V7 | PASS | ISO logic was only decomposed into the shared helper; parser/tests are unchanged. Persistence files have no diff, and all 231 tests pass. |
| V8 | PASS | Card/details/events emit explicit UTC without local conversion. Captured Timezone presentation remains independent and unchanged. |
| V9 | PASS | From/To, Paused/Resumed, complete ordered filtering, empty text, rate/cost, Body sizing, and caller body order all match the spec. |
| V10 | PENDING-OPERATOR | Source layout passes. Windows elapsed-left/icons-right, vertical centering, no empty stopped lifecycle controls, and actual row geometry await OP-T2-1/3/6. |
| V11 | PASS | Exact glyphs, 28-point text, 44-point square minimum, 8-point gap, default fonts/colors, and no assets confirmed in source. Actual missing-glyph inspection is additionally covered by OP-T2-5. |
| V12 | PASS | Exact state-only match and insertion order produce Running Pause+Stop, Paused Resume+Stop, Stopped neither, with Stop rightmost. |
| V13 | PASS | Gate lookup, disabled rendering, mark-then-queue order, independent Info gate, deferred Apply, and all 300 ms regression tests are intact. |
| V14 | PASS | Full-word Info is alone below dates in every state and never enters the lifecycle group; OpenInfo gate/queue are unchanged. |
| V15 | PENDING-OPERATOR | Exact tooltip and enabled-aware accessible labels pass source review. Tab focus, visible focus, Space/Enter, and disabled non-activation await OP-T2-2/5. |
| V16 | PENDING-OPERATOR | No source-level responsive/name-policy regression. Actual minimum-width geometry, wrapping, clipping, scrolling, resizing, and hierarchy await OP-T2-6. |
| V17 | PASS | Repaint/clock/order/info/geometry modules are untouched; 208 estimate and all Task 1 formulas/tests are unchanged and green. |
| V18 | PASS | No dependency, asset, DB, repaint, cache, timer, thread, or clock addition. Formatter remains pure O(1) display formatting with one result String. |
| V19 | PASS | New tests are confined to `human_date_time.rs`; thin renderer test policy and all existing expectations remain intact. |
| V20 | PASS | Changed production files obey file/method/depth/argument/privacy/comment/metric rules. S1 only removed unused `self` coupling. No unrelated production cleanup occurred. |
| V21 | PASS | Exact VM/container command exited 0 with `ALL CHECKS PASSED`; 231 tests passed. No host Cargo command ran. |
| V22 | PASS | Required conventions/structure/architecture claims match current code. Brief, ISO default-name behavior, and ISO storage requirements were not rewritten. |
| V23 | PASS | Section 8 records OP-T2-1..8 individually as PENDING with concrete evidence requirements. OP-T2-7 explicitly captures UTC/local and minute/seconds preference. No operator result is claimed. |
| V24 | PASS | `Timer::display_name()` still returns the stored name or `format_iso_utc(created_at)` (`domain/timer.rs:68-73`), with no domain diff. Neither target renderer retains a `format_iso_utc` display call. |

## 5. Spec/plan versus implementation differences

1. **No behavioral or visual-source difference from authoritative R1–R20 was found.** The only incomplete acceptance evidence is the explicitly operator-run Windows portion.
2. **S1 is applied as specified.** `stopped_row_text` and `timestamp_label` are private free functions at `timer_card.rs:155-165`; `render_timestamps` calls them without `self`/`Self::` at lines 95-104. No other simplification was introduced.
3. **Plan narrative test-count correction:** the implementation plan mentions “25 existing `iso_date_time` tests,” while the unchanged file contains 23 test functions. All 23 pre-existing tests are unchanged and pass. Authoritative R18 requires preservation of all existing tests, not a specific count of 25, so this is a plan-text discrepancy, not an implementation FAIL.
4. **Additional factual documentation synchronization:** `.agent/project-structure.md` also changes its Cargo version description from 0.1.0 to 0.2.0, matching the already-committed `Cargo.toml` and prior commit `fbfa229`; `context.md` also records the earlier Task 1/Task 2 specification entries. These changes do not alter requirements or runtime code and are consistent with the standing project-structure/context upkeep rules. They are not front-end structural decisions or production scope violations.

## 6. Front-end quality issues and 50% restriction review

### 6.1 Changed implementation

- No changed-file front-end quality defect was found.
- The implementer stayed within the junior 50% restriction for production structure: no new component, state model, routing/navigation equivalent, persistence behavior, timezone policy, sizing policy, dependency, or renderer contract was introduced.
- The only helper relocation is the reviewer-approved S1 local simplification.

### 6.2 Non-blocking observations

- **Q-T2-1 (low, stale comment outside allowed production scope):** `src/app/info_window.rs:3-4` still describes readonly details as `Started/Stopped/Timezone/Rate/Cost`, although the actual rows are now From/To. R1 explicitly froze `info_window.rs`, and the required external documentation is correct, so this is not counted as a Task 2 FAIL. A future planner-authorized comment-only cleanup may replace those two words with `From/To`; an implementer must not expand Task 2 scope to do it silently.
- **Q-T2-2 (pre-existing test warnings):** the gate emitted three warnings in unrelated `src/app/initial_time_draft.rs` test code (`unused_mut`, unused variable/assignment). That file has no Task 2 diff; all checks pass. The known clippy-without-`--all-targets` gap remains documented and is not repaired in this task.

## 7. FAIL fix steps

There are **no FAIL results**, so no implementation fix is required or authorized by this report.

PENDING-OPERATOR is not a defect. If an operator check fails:

1. Record the OP-T2 ID, Windows build commit, exact action sequence, expected versus actual behavior, and screenshot/database evidence.
2. Return that evidence to the planner for classification and a scoped fix; do not tune `CARD_HEIGHT_ESTIMATE`, change fonts/colors, add a timezone conversion, or alter debounce locally.
3. If OP-T2-7 requests local time or seconds, treat it as a product/spec amendment exactly as R7 states, not as an implementer-selected code change.

## 8. Operator Windows checklist additions

### 8.1 Common setup and evidence rules

- Use a Windows executable built from `d1e885235f3870e77fd391174cd48c808baa323e`; record the actual build/commit used. Do not reuse evidence from an older build.
- Use test names prefixed `OP-T2-` so database inspection is unambiguous. Create a named timer by clicking **New timer**, then **Info**, entering the name, clicking **Save changes**, and closing/reopening Info only as directed.
- Unless a check says otherwise, leave **Initial time** at `00:00:00`.
- For every item record: operator/date, build commit, actual result, screenshot filename(s), and final PASS/FAIL. A source review or green container gate does not supply this evidence.
- Suggested screenshot names are supplied below; equivalent evidence is acceptable if it shows the same details.
- The normal database path is `%APPDATA%\TempusDeck\tempusdeck.sqlite3`. Do not edit the database during these checks.

### OP-T2-1 — Running card visual hierarchy

**Status: PENDING-OPERATOR**

1. In **Running**, create and name a timer `OP-T2-Running`; leave it running.
2. Compare the card with the available pre-Task 2 reference screenshot. Confirm the name is slightly smaller than the former Heading presentation and is bold. If no reference is available, record that the before/after comparison still needs evidence rather than guessing.
3. Confirm the name is above the separator, elapsed remains the dominant 32-point readout, and the From row is visibly smaller than the name.
4. Confirm large Pause and Stop glyphs are on the same row as elapsed, to its right, with Pause left of Stop and Stop at the right edge; confirm neither icon precedes/replaces elapsed.
5. Confirm From is below the counter row and full-word **Info** is alone below the date.

**Pass evidence:** all observations above; save `OP-T2-1-running.png` showing the whole card.

### OP-T2-2 — Pause/debounce/resume

**Status: PENDING-OPERATOR**

1. On `OP-T2-Running`, note its position and elapsed value. Activate **Pause** once and immediately attempt a rapid second activation/double-click within the debounce interval.
2. Confirm only one pause transition occurs, no duplicate pause event is created, and the control does not accept a duplicate activation while disabled.
3. Confirm the card remains in the same list position, elapsed freezes at the paused value, and only **Resume + Stop** lifecycle glyphs remain.
4. Wait at least 300 ms, activate **Resume** once, and confirm elapsed continues and the glyphs return to **Pause + Stop** without moving the card.
5. Open **Info** and verify the event list contains exactly one Paused and one Resumed event for this deliberate cycle, in that order.

**Pass evidence:** transition count, position/elapsed behavior, and button state all match; save `OP-T2-2-paused.png` and `OP-T2-2-events.png`.

### OP-T2-3 — Stop and History

**Status: PENDING-OPERATOR**

1. From the paused or running state of `OP-T2-Running`, activate **Stop** once.
2. Open **History** and locate `OP-T2-Running`.
3. Confirm both From and To use `YYYY-MM-DD HH:MM UTC`, with no raw `T...Z` value; To is directly below From.
4. Confirm no Pause, Resume, or Stop lifecycle icon remains and there is no empty placeholder button in the counter row.
5. Confirm elapsed is stopped, the counter remains left-aligned, and full-word **Info** is alone below To.

**Pass evidence:** all stopped-card observations match; save `OP-T2-3-history.png`.

### OP-T2-4 — Info-window consistency

**Status: PENDING-OPERATOR**

1. Create and name `OP-T2-Info`; Pause it, Resume it, and leave it running so it has both event kinds.
2. Open **Info**. Confirm From and every Paused/Resumed value uses `YYYY-MM-DD HH:MM UTC`, with no raw `T...Z`; confirm To is absent while running and events retain their original order.
3. Record the Timezone row. If an hourly rate exists, record Hourly rate/Cost; if none exists, confirm those rows remain absent.
4. Edit the Comment without changing the name, click **Save changes**, then **Close**. Reopen Info and confirm the saved comment and all timestamp values persist correctly.
5. Move the Info window aside, Pause the timer, and confirm the window remains open with the same identity/drafts and updated human UTC values. Inspect the paused state.
6. Stop the timer, inspect the stopped Info window from History, and confirm To appears below From in the same human UTC format; Paused/Resumed history remains complete and ordered.
7. Confirm Timezone and any rate/cost presentation are unchanged by these transitions, and Save/Close behavior remains as before.

**Pass evidence:** running, paused, and stopped observations plus edit persistence all match; save `OP-T2-4-running-info.png`, `OP-T2-4-paused-info.png`, and `OP-T2-4-stopped-info.png`.

### OP-T2-5 — Glyph, tooltip, and keyboard access

**Status: PENDING-OPERATOR**

1. Create and name `OP-T2-Keyboard`. On the running card, confirm Pause (`⏸`) and Stop (`⏹`) render as glyphs, not missing-glyph boxes; hover each and confirm exact tooltips **Pause** and **Stop**.
2. Use Tab/Shift+Tab to focus Pause. Confirm a visible focus indicator, press Space once, and confirm only Pause activates.
3. On the paused card, confirm Resume (`▶`) and Stop render correctly; hover Resume and Stop and confirm exact **Resume**/**Stop** tooltips.
4. Keyboard-focus Resume and press Enter once; confirm only Resume activates. Immediately repeat the activation attempt within the debounce interval and confirm no duplicate transition occurs.
5. Keyboard-focus Stop on a valid running or paused card and activate it with Space or Enter; confirm only Stop activates and the timer moves to History.
6. Throughout, confirm disabled controls do not activate and focus never turns an invalid state action into an available action.

**Pass evidence:** all glyphs, tooltips, focus indicators, key activations, and disabled behavior match; save `OP-T2-5-running.png`, `OP-T2-5-paused.png`, and a focus screenshot.

### OP-T2-6 — Layout and resizing

**Status: PENDING-OPERATOR**

1. Prepare at least one running, one paused, and one stopped card. Give one card a long name such as `OP-T2-Long-Name-ABCDEFGHIJKLMNOPQRSTUVWXYZ-ABCDEFGHIJKLMNOPQRSTUVWXYZ-ABCDEFGHIJKLMNOPQRSTUVWXYZ`.
2. Drag the main window to its supported minimum width. Inspect every state: elapsed and its at-most-two icons must remain on one non-wrapping row without overlap or clipping; dates remain below; Info remains alone in its bottom row.
3. Resize wider and then narrow again. Confirm the visual hierarchy does not invert and the window does not unexpectedly auto-resize.
4. Create enough cards to scroll, scroll the list, and confirm controls/dates remain attached to their own cards with no clipping caused by the restyle.
5. Pause, Resume, Stop, and switch Running/History tabs; confirm these actions do not unexpectedly resize the main window or reorder cards beyond existing behavior.
6. Confirm the long name follows the pre-existing Label behavior: no newly added ellipsis, truncation policy, or horizontal card scrollbar.
7. Confirm the same source card has no orientation-specific fork; do not expect the Wave 5 orientation switch to exist in this build.

**Pass evidence:** all widths/states/scrolling/name/resize observations match; save minimum-width and resized screenshots as `OP-T2-6-minimum.png` and `OP-T2-6-resized.png`.

### OP-T2-7 — Product decision confirmation

**Status: PENDING-OPERATOR**

1. Inspect From/To on cards and Info plus Paused/Resumed event values.
2. Confirm every value has the exact shape `YYYY-MM-DD HH:MM UTC`: four-digit year, two-digit month/day/hour/minute, one space before the time, and the literal suffix `UTC`.
3. Use `2026-12-14 17:05 UTC` as the formatting reference. Confirm seconds are absent and a stored instant with nonzero seconds displays the same minute rather than rounding upward.
4. Record explicitly: **UTC display accepted: YES/NO** and **minute precision accepted: YES/NO**.
5. If either answer is NO, record the requested local-time/seconds behavior as a planner/spec amendment. Do not silently repair it as an implementation bug.

**Pass evidence:** explicit YES to both product questions and one captured UI example matching the format.

### OP-T2-8 — Persistence regression

**Status: PENDING-OPERATOR**

1. Prepare one running, one paused, and one stopped `OP-T2-` timer. Record their names, states, From/To values, History order, and elapsed behavior. Resize the main window to a distinctive valid size.
2. Close the app cleanly and reopen the same Windows build.
3. Confirm the distinctive user window size is restored without unexpected content-fit resizing; Running/History membership and order are unchanged.
4. Confirm running elapsed continues from persisted timestamps rather than resetting, paused/stopped elapsed remains frozen as appropriate, and every From/To/event value represents the same human UTC instant as before closure.
5. Close the app, then open `%APPDATA%\TempusDeck\tempusdeck.sqlite3` read-only with an existing SQLite inspection tool. Run:

```sql
SELECT id, name, state, created_at, started_at, stopped_at
FROM timers
WHERE name LIKE 'OP-T2-%'
ORDER BY id;

SELECT timer_id, sequence_number, event_type, occurred_at
FROM timer_events
WHERE timer_id IN (SELECT id FROM timers WHERE name LIKE 'OP-T2-%')
ORDER BY timer_id, sequence_number;
```

6. Confirm every non-NULL `created_at`, `started_at`, `stopped_at`, and `occurred_at` is still 20-character ISO UTC text in the form `YYYY-MM-DDTHH:MM:SSZ`. Confirm the UI shows the same date/hour/minute with seconds truncated, not a different instant.
7. Save the query output or a screenshot as persistence evidence. Do not modify the database.

**Pass evidence:** reopen behavior, geometry, ordering, elapsed, human instants, and raw ISO storage all match; save `OP-T2-8-reopen.png` and `OP-T2-8-storage.png` (or exported query results).

## 9. Verification boundary

This step produced only `.kilo/plans/20261214-feedback-task2-frontend-verification.md`. It did not modify `src/` or documentation, did not stage/commit/push, did not run Windows GUI checks, and did not execute subsequent Critical Workflow steps.
