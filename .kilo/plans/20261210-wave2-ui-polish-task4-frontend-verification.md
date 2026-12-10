# Task 4 — 4.5a Front-end Implementation Verification

## Scope and verification basis

- **Task:** History cards show both Started and Stopped ISO dates.
- **Branch / HEAD:** `feat/wave2-ui-polish` @ `2687d8e` (`docs(app): note both dates on history cards`).
- **Implementation commit:** `e61d778` (`feat(app): show started and stopped dates on history cards`).
- **Normative spec:** `.kilo/plans/20261209-wave2-app-shell-tabs-frontend-spec.md` R4 (lines 478–488) and V28 (lines 663–666).
- **Implementation plan:** `.kilo/plans/20261210-wave2-ui-polish-task4-history-dates.md`.
- **Method:** static source/diff inspection only. No code fixes, commits, Cargo commands, or GUI execution were performed.
- **HEAD integrity:** `git diff -- src/app/timer_card.rs src/app/tabs.rs src/app/style.rs` was empty, so the inspected implementation files match HEAD.

`e61d778` changed only `src/app/timer_card.rs` (10 insertions, 13 deletions). `2687d8e` changed only `.agent/project-info/architecture.md` and `.agent/project-structure.md`; it made no source changes. `git diff --check e61d778^..HEAD` reported no whitespace errors.

## Requirement verdicts

| ID | Requirement | Verdict | Evidence |
|---|---|---|---|
| R4-1 | Render `Started: <format_iso_utc(timer.started_at())>` unconditionally for every card state. | **MET** | `src/app/timer_card.rs:66-69` emits the Started label before any state conditional. `src/domain/timer.rs:91-93` confirms `started_at()` is a required `UnixSeconds`, not an optional value. |
| R4-2 | For stopped timers only, render `Stopped:` immediately below Started. | **MET** | `src/app/timer_card.rs:68-75` emits Started first, then enters `if let TimerState::Stopped` and emits Stopped second. `src/app/timer_card.rs:31-39` calls this renderer once in the card's existing vertical composition. |
| R4-3 | Both values use full ISO UTC formatting. | **MET** | Started calls `format_iso_utc` directly and Stopped maps the optional value through it at `src/app/timer_card.rs:68-73`. The formatter produces `YYYY-MM-DDTHH:MM:SSZ` at `src/time/iso_date_time.rs:6-19`. |
| R4-4 | Preserve `-` fallback only for a missing stop timestamp; never use it for Started. | **MET** | `src/app/timer_card.rs:68` has no Started fallback. `src/app/timer_card.rs:70-74` applies `.unwrap_or_else(|| "-".to_string())` only inside the Stopped branch. `src/domain/timer.rs:91-97` shows the required start versus optional stop contract. |
| R4-5 | Both timestamp lines use the 18 px Body style, with no Small/Monospace/per-line size override. | **MET** | Both are plain `ui.label(...)` calls at `src/app/timer_card.rs:68,74`. Body is pinned to 18 px at `src/app/style.rs:12-13,34-37`, and the app applies that style in its constructor at `src/app/tempus_deck_app.rs:28-30`. |
| R4-6 | Every History item reaches the shared card renderer; History contains stopped timers only. | **MET** | `src/app/tabs.rs:53-56` dispatches History to `render_history_tab`; `src/app/tabs.rs:107-115` passes `stopped_timers()` into `render_cards`; `src/app/tabs.rs:95-104` constructs and shows one `TimerCard` per item. The stopped vector is loaded with `TimerState::Stopped` at `src/app/app_state.rs:48-52` and exposed at lines 76-78. |
| R4-7 | History retains name, dominant final elapsed, read-only content, and zero action buttons. | **MET** | Name and elapsed remain at `src/app/timer_card.rs:43-64`; elapsed uses the existing `elapsed_seconds`/`format_hhmmss` path at lines 59-63. `src/app/timer_card.rs:78-89` renders no buttons for `TimerState::Stopped`. The History path at `src/app/tabs.rs:107-115` adds no editing controls. |
| R4-8 | Running/Paused timestamp output remains unchanged: Started only, no Stopped line. | **MET** | The Stopped label is guarded exclusively by `TimerState::Stopped` at `src/app/timer_card.rs:69-75`. The `e61d778` diff shows the prior `_` arm's Started expression moved unchanged to line 68; no Running/Paused-specific renderer or `tabs.rs` change was introduced. |
| R4-9 | No domain, event, SQLite, timezone, style-metric, or active-list structural changes. | **MET** | Commit-scope inspection shows `e61d778` touched only `src/app/timer_card.rs`; its diff is limited to the module doc and `render_timestamp` (`src/app/timer_card.rs:1-3,66-76`). `2687d8e` is docs-only. Existing spacing and buttons remain at `src/app/timer_card.rs:31-40,78-100`. |
| V28 | Operator confirms each real Windows History card shows Started first and Stopped second, both full ISO UTC values (or `-` stop fallback), final elapsed and no buttons; Running/Paused show Started only. | **NOT-VERIFIABLE** | V28 is explicitly operator-facing (`src` evidence above supports it but cannot replace the GUI check). The spec designates operator evidence at `.kilo/plans/20261209-wave2-app-shell-tabs-frontend-spec.md:626-629,663-666,699-700`. No Windows GUI run was performed in this static step. |

## Gate evidence

The cited pre-commit gate log is present at `logs/checks/dev-checks-20261210T203337Z.log`:

- fmt-check passed: line 2.
- `cargo check --locked` passed: line 286.
- 149 tests ran: line 291; result was `149 passed; 0 failed`: line 442.
- Test and clippy gates passed: lines 456 and 459.
- `ALL CHECKS PASSED`: line 460.

This log was inspected, not re-executed. The following `2687d8e` commit is docs-only and does not invalidate the source gate.

## Quality, scope, and front-end regression review

- **Implementation quality issues:** none found.
- **Required code fix steps:** none.
- **Junior 50% restriction:** **MET**. The implementation stayed within the sanctioned content-only `render_timestamp` plus module-doc edit. It added no card variant, parameter, helper renderer, style change, active-list change, or out-of-scope feature.
- **Responsive/layout:** the two labels use the existing vertical card flow; no fixed width, positioning, or layout switch was added (`src/app/timer_card.rs:31-40,66-76`).
- **Accessibility/interaction:** timestamps remain readable text labels and no new interactive control was introduced; Stopped still exposes no action buttons (`src/app/timer_card.rs:68-89`).
- **State/API/performance:** no API, persistence, timezone, or state-management change was made. History still reads the in-memory stopped slice; rendering adds only the already-required Started label per stopped card (`src/app/tabs.rs:95-115`).
- **Test convention:** no renderer-specific test was added, as explicitly directed by the Task 4 plan (lines 51-54). This is not a deviation; the existing 149-test gate is green.

## Remaining operator action (not a defect)

1. Launch the Windows build from this HEAD and open a History card with a known stopped timer.
2. Confirm Started is above Stopped, both display `YYYY-MM-DDTHH:MM:SSZ`, final elapsed remains visible, and no action buttons appear.
3. Confirm Running and Paused cards continue to show Started only.
4. Record the V28 operator result in the consolidated front-end verification.

## Overall verdict

**Static R4 implementation: MET. Operator-only V28: NOT-VERIFIABLE in this step. FAIL items: 0.** No front-end code changes are recommended by this verification.
