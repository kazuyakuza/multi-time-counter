# Front-end Verification — Wave 3 Tasks 2+3 (4.5a)

## Verdict

**FAIL — static/test deviations require correction before Tasks 2 and 3 can be accepted.**

- Requirements **V56–V84** were verified against
  `.kilo/plans/20261213-wave3-tasks23-info-window-frontend-spec.md`.
- Scope was limited to TODO Tasks **2: Info window** and **3: Visibility rules**.
- Status totals: **8 PASS**, **6 FAIL**, **15 PENDING-OPERATOR**.
- The most serious defect is a close-flag polarity error that removes every info-window
  session after its first render without a user close action.
- The green container gate does not disprove the static UI defect or satisfy missing
  acceptance-test coverage.
- No Windows GUI/operator validation was executed in this environment.

### Status semantics

- **PASS**: all required static/unit evidence for that requirement is present and compliant.
- **FAIL**: at least one statically verifiable or unit-test requirement is not met, even if
  operator evidence is also outstanding.
- **PENDING-OPERATOR**: available static/unit evidence passes, but the requirement still
  explicitly needs real Windows GUI evidence. Several are blocked by FE-01.

## Evidence reviewed

- Current implementation on branch `feat/wave3-timer-lifecycle-ui`.
- Implementation commits `9448e63` and `fe9b5bb`; documentation commit `599b8ef`.
- Current app renderers, egui-free session/action state, persistence code, targeted tests,
  sizing code/tests, and commit scope diffs.
- Fresh Alpine VM status: running and SSH reachable.
- Fresh prescribed container gate:

  ```text
  docker compose -f /multi-time-counter/docker-compose.yml run --rm rust sh scripts/dev-checks.sh
  ```

  Result at `2026-12-13T19:04:46Z`: exit **0**; fmt-check, check, test, and clippy all
  passed; `ALL CHECKS PASSED`; **204 passed, 0 failed**. Log:
  `logs/checks/dev-checks-20261213T190446Z.log`.
- Fresh `wc -l` coverage of every Rust file under `src/`: every file is **≤200 lines**;
  the largest is `src/app/info_window_state.rs` at exactly 200 lines.
- Commit scope comparison `e8bd88e..599b8ef`: no changes to `Cargo.toml`, `Cargo.lock`,
  `src/domain`, `src/persistence/schema.rs`, or `scripts/dev-checks.sh`; `git diff --check`
  passed.

## Per-requirement results

| Requirement | Status | Verification evidence / deviation |
|---|---|---|
| **V56 Window realization** | **FAIL** | The implementation correctly uses stable `("timer_info", id)` in-app `egui::Window`, snapshot title, scrolling, resizing, and no second native viewport (`info_window.rs:82–95`). However, `show_window` returns local `open` (`:96`), the caller names it `titlebar_closed` (`:69`), and `window_should_close` treats `true` as closed (`:99–100`). Normal `open == true` therefore closes the session after its first render. See **FE-01**. Operator evidence remains unrun. |
| **V57 Info action on every card** | **PENDING-OPERATOR** | Static pass: exact Running `Pause/Stop/Info`, Paused `Resume/Stop/Info`, Stopped `Info` ordering (`timer_card.rs:83–96`). Info uses `OpenInfo` allow → `add_enabled` → mark → queue and performs no inline state/persistence work (`:112–119`). Visual/order smoke remains pending. |
| **V58 Existing visibility preserved** | **PENDING-OPERATOR** | Static pass: every card renders `display_name()` and Started (`timer_card.rs:48–54,71–73`); stopped cards additionally render Stopped with the defensive `-` fallback (`:74–80`). Primary elapsed, secondary name/dates, tertiary buttons, stable lists, and existing fallbacks remain. Windows visual confirmation remains pending. |
| **V59 Core details** | **PENDING-OPERATOR** | Static structure supports editable Name/Comment and readonly Started/captured Timezone, with Stopped only in Stopped state (`info_window.rs:114–125`; `info_window_details.rs:36–44,86–94`). All displayed instants use `format_iso_utc`. Real GUI presentation/editability remains pending and is blocked by FE-01. |
| **V60 Complete pause/resume history** | **PENDING-OPERATOR** | Static/unit pass: the egui-free iterator filters all and only Paused/Resumed in source order (`info_window_state.rs:169–177`); tests cover two complete cycles and exact timestamps plus the empty sequence (`info_window_derived_tests.rs:36–79`). Renderer emits exact `No pause/resume events.` and does not truncate/reorder (`info_window_details.rs:66–82`). Scrolling/multi-cycle GUI check remains pending. |
| **V61 Rate/cost contract** | **PENDING-OPERATOR** | Static/unit pass: no-rate → `Ok(None)`, zero/nonzero math uses counted seconds/3600, running follows frame `now`, paused/stopped freeze, and elapsed errors propagate (`info_window_state.rs:180–192`; derived tests `:81–123`). UI keeps rate visible, formats two decimals, hides both rows without a rate, and emits `Cost: unavailable` on error (`info_window_details.rs:46–63`). Operator check with preexisting rate-bearing data remains pending. |
| **V62 Editability and History rule** | **PENDING-OPERATOR** | Static pass: editors are not state-disabled; only Save is dirty/debounce gated. History reuses stopped cards with Info alone and has no inline editors or lifecycle controls (`tabs.rs:144–152`; `timer_card.rs:83–96`). All other info data uses labels. Real all-state editing is blocked by FE-01 and remains pending. |
| **V63 Explicit draft/save semantics** | **PENDING-OPERATOR** | Static pass for draft-only editing, copied click-time payloads, dirty+gate Save predicate, no Enter/focus-loss handler, and Close discarding sessions (`info_window.rs:114–165`; `action_drain.rs:84–96`). Domain normalization/fallback is covered for a running timer. GUI keyboard/focus/close checks remain pending and blocked by FE-01; all-state test gaps are tracked under V79. |
| **V64 Successful persistence/reconciliation** | **PENDING-OPERATOR** | Static/unit evidence covers one transactional update, AppState success reload, snapshot sync followed by canonical draft reconciliation/error clearing, and persisted reload values (`action_drain.rs:84–96`; `app_state.rs:145–153`; `info_window_state.rs:83–92`; `app_state_details_tests.rs:54–73`). Card/title update, all-state restart survival, and GUI feedback remain pending; FE-01 blocks normal interaction. |
| **V65 Save error surface** | **PASS** | Static flow records full `TimerUpdateError::to_string()`, performs one defensive reload on error, preserves drafts/error during sync, and clears error on accepted retry/success (`action_drain.rs:84–103`; `info_window.rs:135–149,167–173`; `info_window_state.rs:66–100,163–167`). Session tests cover open/error retention and unknown-id handling. No toast/modal/logger or duplicate save exists. |
| **V66 Multiplicity/idempotence** | **FAIL** | BTreeMap sessions and unit tests prove multiple ids and idempotent reopen without resetting drafts/error/snapshot (`info_window_state.rs:33–58`; state tests `:41–72`). App-level windows survive tab switches and unknown-id open is an in-memory no-op. Nevertheless, FE-01 removes all rendered sessions after one frame, so windows cannot actually remain open concurrently. Operator validation is also unrun. |
| **V67 Lifecycle while open** | **FAIL** | The drain applies/reloads and refreshes snapshots without treating Running→History movement as absence (`action_drain.rs:57–67,106–129`), but FE-01 independently closes the window. Required unit coverage does not exercise pause/resume/stop snapshot synchronization with dirty drafts; see **FE-03**. Stop-while-open and close/reopen GUI checks remain pending. |
| **V68 Debounce keys** | **PENDING-OPERATOR** | Static/unit pass: 300 ms `(timer_id, DebounceAction)` keys wrap lifecycle actions and add independent OpenInfo/SaveDetails; creation stays separate (`debounce.rs:10–30,57–80`). Tests cover Transition/OpenInfo/SaveDetails 299/300 ms boundaries and cross-key independence (`debounce_tests.rs`). Domain `TimerAction` is unchanged. Rapid-click GUI smoke remains pending. |
| **V69 Deferred action contract** | **PASS** | `TabAction` carries `OpenInfo` and copied `TimerDetailsUpdate`; accepted clicks mark before queueing; `ActionDrain::drain` exhaustively handles all variants (`tabs.rs:35–57`; `action_drain.rs:26–43`). Renderer grep found no AppState/repository/domain mutation, SQL, or Save clock call. Create/Apply alone read drain-time `now`. |
| **V70 Persistence boundary** | **PASS** | `update_details` loads in one transaction, calls only `rename`/`set_comment`, updates only name/comment, and commits (`timer_repository.rs:105–126`). SQL is named `UPDATE_TIMER_DETAILS_SQL` (`statements.rs:11–12`). No event insert or schema/DDL/version change exists; repository tests pass. |
| **V71 Existing domain sources/no duplicate model** | **PASS** | Details/events/cost use the specified Timer/TimerEvent/HourlyRate accessors, `elapsed_seconds`, `SECONDS_PER_HOUR`, and `format_iso_utc`. No Timer field/accessor addition, UI-owned duplicate detail model, persisted cost, or persistence rounding appears in the commit scope. |
| **V72 Snapshot synchronization/no frame I/O** | **PASS** | Sessions are opened/synchronized at action boundaries, dirty drafts/errors survive refresh, and only successful Save canonicalizes drafts (`info_window_state.rs:60–100`; `action_drain.rs:84–129`). Ordinary rendering consumes session snapshots and performs no AppState lookup, SQLite read, sort, or bulk clone. Discarded clones of non-open timers during action sync are a separate budget failure under V81/FE-02. |
| **V73 Visual hierarchy/style** | **PENDING-OPERATOR** | Static pass: exactly four R19 info metrics are in `style.rs` with values 420/300/8/4; money precision is the sole added formatting-behavior constant, private in the extracted details renderer. Existing text styles/theme and card hierarchy remain; editors use available width and controls use full words. GUI hierarchy/contrast/disabled visuals remain pending. |
| **V74 Launch sizing amendment** | **PENDING-OPERATOR** | `CARD_HEIGHT_ESTIMATE == 208.0` (`style.rs:40–42`). Tests encode every R19 result: 320, 392, 612, 832, 1272, 22172, 900 cap, and tiny-screen cap (`window_sizing_tests.rs`). Main fit remains boot/first-frame-only (`main.rs:21–39,60–70`; `tempus_deck_app.rs:49–75,107–138`). Unit gate passed; Windows launch/resize check remains pending. |
| **V75 Responsive details** | **PENDING-OPERATOR** | Static affordances exist: available-width editors, wrapped Save/Close row, resizable window, and vertical scrolling. Default/narrow/monitor-capped layout, long-comment wrapping, final-event reachability, and independent info/main-window resizing require Windows GUI evidence and are blocked by FE-01. |
| **V76 Accessible names/navigation** | **PENDING-OPERATOR** | Static pass: visible Name/Comment labels are connected with `labelled_by`; control order is Name → Comment → Save changes → Close; stable ids are independent of names; default visuals and non-modal context remain (`info_window.rs:82–95,106–155`). Keyboard-only and accessibility smoke remain pending and blocked by FE-01. |
| **V77 Clock/repaint discipline** | **PASS** | Exactly one display `now_unix()` per frame is shared by cards/windows; Create/Apply each read drain-time `now`; OpenInfo/Save do not (`tempus_deck_app.rs:107–136`; `action_drain.rs:48–96`). Exactly one post-drain running-only 250 ms `request_repaint_after` call site remains. No Q1 repair or paused/stopped periodic repaint was introduced. |
| **V78 Egui-free session tests** | **FAIL** | Tests use private `open_timer`, need no egui/SQL/repository/wall clock, and cover blank drafts, idempotence/multiple ids, close discard, generic dirty/error refresh preservation, reconciliation, absence, ordered event filtering, and cost behavior. They do **not** cover the explicitly required dirty-draft preservation across actual **pause, resume, and stop** snapshot sync: `info_window_state_tests.rs:97–121` refreshes to unrelated newly started fixtures only. See **FE-03**. |
| **V79 Persistence edit tests** | **FAIL** | Editing tests exist for Running/Paused/Stopped, plus unknown-id failure and reload. Blank normalization/ISO fallback is tested only for Running (`timer_details_update_tests.rs:85–102`). Full domain equality of all other fields/events is tested only for a no-rate Running timer with its Started event (`:104–119`); Paused/Stopped tests assert selected fields only. Required all-state normalization and comprehensive field/event preservation evidence is incomplete. See **FE-04**. |
| **V80 AppState/debounce tests and file limits** | **PASS** | Lookup tests cover active/stopped/unknown ids and update success/error behavior (`app_state_details_tests.rs`). Former debounce intentions plus OpenInfo/SaveDetails boundaries/independence are in `debounce_tests.rs`, declared by `#[path]` from `debounce.rs`. Fresh gate passed all 204 tests; every `src/` file is ≤200 lines. |
| **V81 Performance/loading budget** | **FAIL** | Ordinary rendering has no DB/async/spinner/pagination/speculative write. However, every Create/Apply/Save synchronization iterates all stored timers and evaluates `stored_timer.timer().clone()` before `refresh_snapshot` can check whether a session exists (`action_drain.rs:111–128`). This bulk-clones unaffected/non-open timers, contrary to R19's affected-snapshot/no-bulk-clone budget. See **FE-02**. |
| **V82 End-to-end operator flow** | **PENDING-OPERATOR** | Not executed. Required create/edit/two-cycle/stop-while-open/History-edit/concurrent-window/restart flow remains pending and is currently blocked by FE-01. |
| **V83 Regression/container gate** | **PENDING-OPERATOR** | Static commit-scope review found no Task 1/domain/harness/settings redesign. Existing ordering/lifecycle/date/sizing tests and the fresh full container gate pass: exit 0, `ALL CHECKS PASSED`, 204/204 tests. Windows regression evidence remains separate and pending. |
| **V84 Scope/50% restriction guard** | **PASS** | Implementation commits touch only the info/edit/visibility path, directly affected tests, and assigned documentation. No dependency/version/schema/domain/harness change, native viewport alternative, Q1/Task 4 repair, rate/settings UI, or other R21 non-goal appears. The additional private details-renderer split stays within the same rendering responsibility and satisfies the mandatory file limit. |

## Spec-to-implementation differences

### Behavioral deviations

1. **FE-01 — Close/open polarity is inverted.** This differs from R13/V56 and also prevents
   the persistent multiplicity and lifecycle behavior required by V66/V67.
2. **FE-02 — Snapshot synchronization clones every stored timer.** R19/V81 permit cloning
   only affected in-memory snapshots; `refresh_snapshot`'s internal conditional does not
   prevent the clone because argument evaluation occurs first.

### Acceptance-test deviations

3. **FE-03 — V78 lifecycle-sync cases are absent.** Generic snapshot replacement is tested,
   but actual paused/resumed/stopped snapshots with dirty drafts and retained sessions are not.
4. **FE-04 — V79 persistence matrix is incomplete.** Blank normalization is not exercised in
   every state, and comprehensive preservation does not cover paused/stopped multi-event or
   rate-bearing fixtures.

### Non-behavioral structural difference

- `fe9b5bb` extracts `info_window_details.rs` from the originally over-limit
  `info_window.rs` and moves `MONEY_DECIMAL_PLACES` with it. The spec's R12 table did not
  name this extra private file, but the split preserves the same thin-rendering boundary,
  introduces no alternative architecture, and brings production files within R10's mandatory
  200-line limit. This is recorded as an acceptable structural difference, not a scope failure.

No other spec-to-implementation difference was identified in the reviewed scope.

## Front-end quality issues and concrete fix steps

### FE-01 — Critical: every info window is removed after its first render

**Evidence:** `src/app/info_window.rs:69,82–100`.

`show_window` initializes `open = true`, passes it to `.open(&mut open)`, and returns `open`.
The caller interprets that returned value as `titlebar_closed`, then closes when it is `true`.
Thus the normal still-open state enqueues `timer_id` in `closed_ids`; lines 74–76 remove the
session without a titlebar or Close-button action.

**Impact:** info windows cannot reliably remain visible or editable; simultaneous windows,
stop-while-open, dirty-draft retention in real use, and the end-to-end operator flow are blocked.

**Fix steps (not implemented):**

1. Correct the boolean contract: either return `!open` as `titlebar_closed`, or keep returning
   `open` but evaluate close as `!titlebar_open || close_requested`; rename variables/comments
   so normal-open and close-requested states cannot be conflated.
2. Verify the truth table: normal titlebar-open + no Close click keeps the session; titlebar
   close or the full-word Close button removes it; unsaved drafts/error are discarded only on
   an actual close or genuine id absence.
3. Re-run the full container gate.
4. Operator-smoke that an info window remains open across frames, tab switches, another
   timer's Info click, pause/resume/stop, and unrelated mouse/keyboard input before running
   the complete pending checklist.

### FE-02 — Medium: action synchronization bulk-clones unaffected timers

**Evidence:** `src/app/action_drain.rs:111–128`, especially `:125–126`.

**Fix steps (not implemented):**

1. Before cloning a stored timer, check `InfoWindows::is_open(stored_timer.id())`; call
   `refresh_snapshot(..., timer.clone())` only for an existing open session. Keep
   `close_absent` based on the complete active ∪ stopped id set.
2. Remove the now-unneeded `#[allow(dead_code)]` from `is_open` if this becomes its production
   use; do not introduce per-frame AppState lookups or repository reads.
3. Confirm ordinary frames still do no DB work/cloning/sorting and action sync clones only open
   snapshots.
4. Re-run the container gate.

### FE-03 — Medium: required lifecycle-sync session tests are missing

**Evidence:** `src/app/info_window_state_tests.rs:97–121` uses new Running fixtures instead of
actual lifecycle transitions. Event/cost tests elsewhere do not replace session-sync coverage.

**Fix steps (not implemented):**

1. Add egui-free cases using the private `open_timer` constructor and domain-built timers.
2. For pause, resume, and stop: open a session, make both drafts dirty and record an error,
   synchronize the transitioned Timer snapshot, then assert the new state/events/Stopped value,
   continued session presence, and byte-for-byte preservation of both raw drafts/error.
3. Keep the existing absent-id and close/reopen tests; do not add egui, SQL, repository, or wall
   clock access to this module.
4. Re-run the container gate.

### FE-04 — Medium: persistence acceptance matrix is incomplete

**Evidence:** `src/persistence/tests/timer_details_update_tests.rs:40–119`.

**Fix steps (not implemented):**

1. Exercise blank/whitespace name+comment normalization and ISO fallback for Running, Paused,
   and Stopped timers, not only Running.
2. Use paused/stopped fixtures with ordered multi-cycle events and a rate-bearing fixture;
   compare the reloaded Timer against a before-clone changed only through expected
   `rename`/`set_comment`, thereby proving every other domain field and the complete ordered
   event sequence unchanged.
3. Retain the unknown-id and reload-persistence tests.
4. Re-run the container gate.

## Operator validation still required

Operator checks must run on the real Windows GUI after FE-01 is corrected. At minimum:

1. Open Running, Paused, and Stopped Info windows; verify stable title/id behavior, movable/
   resizable/non-modal windows, and persistence across frames and tab switches.
2. Confirm exact card button order and unconditional Started/name/end-date visibility.
3. Edit/save name+comment in every state; verify no typing/focus-loss/Enter autosave, Comment
   newline behavior, whitespace normalization/ISO fallback, Close discard, and restart survival.
4. Exercise at least two pause/resume cycles and stop while Info remains open; verify complete
   ordered ISO events, stopped details, and continued History editing.
5. Open multiple timers' windows concurrently and verify repeated Info is idempotent.
6. With preexisting rate-bearing data only, verify zero/nonzero rate and live/frozen cost; do
   not create rate fixtures through new UI.
7. Exercise rapid Info/Save double-clicks and independent lifecycle/creation controls.
8. Keyboard-only traverse Name → Comment → Save changes → Close; inspect default focus,
   contrast, disabled state, and labels.
9. At default and narrow/monitor-capped sizes, test a long comment and enough events to scroll
   to the final row; resize Info without resizing the main window.
10. Re-run normal create/backdating, pause/resume/stop, stable ordering, History/Settings,
    launch-fit, and close/reopen regression checks.

## Completion boundary

- **Done:** static implementation/spec comparison, commit-scope review, targeted test review,
  fresh container gate, all-source line-count verification, and this report.
- **Not done:** no implementation fixes, no 4.5b overall verification, no TODO completion
  marking, no Windows GUI/operator validation, no application/source changes.
