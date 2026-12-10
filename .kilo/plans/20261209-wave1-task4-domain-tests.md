# Plan: Wave 1 Task 4 - Domain Unit Test Coverage Matrix

> Source TODO: `.agent/todos/20261209/20261209-todo-3-wave1-domain-model-persistence.md` -> section "Task 4: Domain unit tests" (Context block applies: all cargo work in container via `alpine-vm` MCP).
> Global plan: `.kilo/plans/20261209-wave1-domain-model-persistence.md` -> Task 4 cycle.
> Type: tests only. No production code, no persistence, no docs, no Cargo.toml changes, no version bump.

## 0. Scope Summary

Close the Task 4 bullets with unit tests in `src/domain/` and `src/time/`:

1. State transition legality: each allowed and each forbidden (state, action) pair.
2. Multiple pause/resume cycles recorded (event kinds AND exact timestamps).
3. Elapsed-time computation across pauses, including backdated starts.
4. Name/comment editability: editable in all states; all other fields readonly once stopped.
5. Segment visibility invariant: HH and SS are never both hidden.

## 1. Gap Analysis (decided; no open questions)

Files read: `src/domain/timer_state.rs` (84 lines), `timer_transitions.rs` (132), `timer.rs` (167), `timer_record.rs` (102), `timer_record_tests.rs` (111), `elapsed.rs` (147), `initial_offset.rs`, `hourly_rate.rs`, `timer_event.rs`, `unix_seconds.rs`, `domain_error.rs`, `src/time/segment_visibility.rs` (87), `src/time/hhmmss.rs`, `src/persistence/tests/*.rs`.

Constraint discovered: `src/persistence/tests/fixtures.rs` helpers are `pub(super)` inside `persistence::tests` and are NOT reusable from `domain`. Each new test module defines its own small helpers (same pattern: `at(seconds)`, `started_timer(...)`).

### Bullet 1 - Transition legality

| Already covered | Where |
|---|---|
| All 4 allowed pairs (Running+Pause, Running+Stop, Paused+Resume, Paused+Stop) | `timer_state.rs` tests `running_can_pause`, `running_can_stop`, `paused_can_resume`, `paused_can_stop` |
| All 5 forbidden pairs (Running+Resume, Paused+Pause, Stopped+Pause/Resume/Stop) | `timer_state.rs` tests `stopped_rejects_*`, `running_rejects_resume_and_paused_rejects_pause` |
| Forbidden transitions surface as `DomainError::InvalidTransition` through `Timer` | `timer_transitions.rs` `lifecycle_enforces_transitions_and_records_events` |

GAP: the 9-pair matrix is never asserted as one table; coverage is piecemeal across 8 tests. ACTION: add `exhaustive_transition_matrix_matches_expected_table` (Test T1).

### Bullet 2 - Multiple pause/resume cycles recorded

| Already covered | Where |
|---|---|
| Event kinds order for 2 cycles (Started, Paused, Resumed, Paused, Stopped) | `timer_transitions.rs` lifecycle test (index-based kind asserts only) |
| 2-cycle elapsed correctness | `elapsed.rs` `multiple_pause_cycles_are_all_excluded` |
| 2-cycle persistence round trip (6 events kinds) | `persistence/tests/timer_round_trip_tests.rs` |

GAP: no domain test asserts the exact timestamp of every recorded event across cycles. ACTION: add `pause_resume_cycles_record_exact_event_timestamps` (Test T2).

### Bullet 3 - Elapsed across pauses incl. backdated starts

| Already covered | Where |
|---|---|
| Running counts to now; paused frozen at pause time; completed pause excluded | `elapsed.rs` |
| 2-cycle exclusion | `elapsed.rs` `multiple_pause_cycles_are_all_excluded` |
| Backdated start WITHOUT pause | `elapsed.rs` `backdated_start_includes_the_offset` |
| Stopped ignores `now`; end before start rejected | `elapsed.rs` |

GAP 1: backdated start combined with a pause cycle is never tested. ACTION: Test E1.
GAP 2: a paused timer after 2 completed cycles, queried at a later `now`, is not asserted frozen. ACTION: Test E2.

### Bullet 4 - Name/comment editability

| Already covered | Where |
|---|---|
| rename/set_comment in Running, Paused, Stopped, in one combined test; trim applied | `timer_transitions.rs` lifecycle test |
| Blank name at creation normalized to None | `timer_transitions.rs` `start_validates_inputs_and_backdates` |
| Pause/Resume/Stop rejected after stop | `timer_transitions.rs` lifecycle test |

GAP 1: no dedicated editability tests; the combined test hides which rule failed. ACTION: new file `timer_editability_tests.rs` (Tests P1-P5).
GAP 2: blank name/comment via `rename(Some("  "))` / `set_comment(Some(""))` normalizing to None is untested (only tested at creation). ACTION: Test P4.
GAP 3: rate and timezone unchanged after stop and after edits are not asserted (no setters exist; invariant is "no mutation path"). ACTION: Tests P3 and P5.

### Bullet 5 - Segment visibility invariant

| Already covered | Where |
|---|---|
| All visible; hours hidden; seconds hidden; both hidden rejected; all_visible == new(true,true) | `src/time/segment_visibility.rs` (5 tests) |

GAP: the invariant is never asserted over all 4 flag combinations in one place. ACTION: add `both_hidden_is_unrepresentable_for_every_flag_pair` (Test V1).

### Not in scope (verified, no change)
- `timer_record_tests.rs` (replay validation) - not a Task 4 bullet; untouched.
- `hourly_rate.rs`, `initial_offset.rs`, `domain_error.rs` - not Task 4 bullets; untouched.

## 2. Placement Decisions

| File | Action | Lines before | Lines after (approx) | Limit 200 |
|---|---|---|---|---|
| `src/domain/timer_state.rs` | append test T1 inside existing `mod tests` | 84 | ~126 | OK |
| `src/domain/timer_transitions.rs` | append test T2 inside existing `mod tests` | 132 | ~158 | OK |
| `src/domain/elapsed.rs` | append tests E1, E2 inside existing `mod tests` | 147 | ~182 | OK (<200) |
| `src/domain/timer.rs` | append 3-line module declaration at end of file | 167 | 170 | OK |
| `src/domain/timer_editability_tests.rs` | NEW file (pattern matches `timer_record_tests.rs`) | 0 | ~115 | OK |
| `src/time/segment_visibility.rs` | append test V1 inside existing `mod tests` | 87 | ~112 | OK |

Decision: the new editability tests go in a NEW file included with the sanctioned pattern (same as `timer_record.rs`):
```rust
#[cfg(test)]
#[path = "timer_editability_tests.rs"]
mod editability_tests;
```
Reason: keeps `timer.rs` under the limit and separates the editability rule from the transition code.

No new `mod` line is added to `src/domain/mod.rs`. No new file under `src/time/`.

## 3. Exact Test List

All timestamps are fixed integers passed to `UnixSeconds::new` / the `at()` helper. No calls to the clock. Every assertion is deterministic.

### T1 - `src/domain/timer_state.rs` (mod tests)
Name: `exhaustive_transition_matrix_matches_expected_table`
Behavior: table of all 9 (state, action) pairs with the expected `after_action` result. Exact table (4 allowed, 5 forbidden):

| # | from | action | expected |
|---|---|---|---|
| 1 | Running | Pause | Some(Paused) |
| 2 | Running | Resume | None |
| 3 | Running | Stop | Some(Stopped) |
| 4 | Paused | Pause | None |
| 5 | Paused | Resume | Some(Running) |
| 6 | Paused | Stop | Some(Stopped) |
| 7 | Stopped | Pause | None |
| 8 | Stopped | Resume | None |
| 9 | Stopped | Stop | None |

Assertions: `expected_table.len() == 9`; count of rows with `Some` == 4; for each row `state.after_action(action) == expected_next` with message `"{state:?} + {action:?}"`.

Code to write (exact):
```rust
    #[test]
    fn exhaustive_transition_matrix_matches_expected_table() {
        let expected_table = [
            (TimerState::Running, TimerAction::Pause, Some(TimerState::Paused)),
            (TimerState::Running, TimerAction::Resume, None),
            (TimerState::Running, TimerAction::Stop, Some(TimerState::Stopped)),
            (TimerState::Paused, TimerAction::Pause, None),
            (TimerState::Paused, TimerAction::Resume, Some(TimerState::Running)),
            (TimerState::Paused, TimerAction::Stop, Some(TimerState::Stopped)),
            (TimerState::Stopped, TimerAction::Pause, None),
            (TimerState::Stopped, TimerAction::Resume, None),
            (TimerState::Stopped, TimerAction::Stop, None),
        ];
        assert_eq!(expected_table.len(), 9);
        assert_eq!(expected_table.iter().filter(|row| row.2.is_some()).count(), 4);
        for (state, action, expected_next) in expected_table {
            assert_eq!(state.after_action(action), expected_next, "{state:?} + {action:?}");
        }
    }
```
Note: `TimerAction` and `TimerState` are in scope through `use super::*;` (they are defined in this file). No extra imports.

### T2 - `src/domain/timer_transitions.rs` (mod tests)
Name: `pause_resume_cycles_record_exact_event_timestamps`
Setup: `Timer::start(request_with(InitialOffset::zero(), None), at(1000))`.
Actions in order: `pause(at(1100))`, `resume(at(1150))`, `pause(at(1300))`, `resume(at(1350))`, `stop(at(1400))`; each must return `Ok(())`.
Assertion: `timer.events()` equals exactly:
```rust
[
    TimerEvent::new(EventKind::Started, at(1000)),
    TimerEvent::new(EventKind::Paused, at(1100)),
    TimerEvent::new(EventKind::Resumed, at(1150)),
    TimerEvent::new(EventKind::Paused, at(1300)),
    TimerEvent::new(EventKind::Resumed, at(1350)),
    TimerEvent::new(EventKind::Stopped, at(1400)),
]
```
Compare with `assert_eq!(timer.events(), &expected)` only if types match; otherwise `assert_eq!(timer.events(), expected.as_slice())`. Use the second form. Expected is an array of `TimerEvent` (PartialEq derived).
Imports already present in that module: `EventKind`, `TimerEvent`, `InitialOffset`, `at`, `request_with`. Do not add imports.

### E1 - `src/domain/elapsed.rs` (mod tests)
Name: `backdated_start_with_pause_cycle_excludes_pause`
Setup: `started_timer(offset(600 s))`. Use `InitialOffset::from_segments(OffsetSegments { hours: 0, minutes: 10, seconds: 0 }).unwrap()` (same as existing `backdated_start_includes_the_offset`). Started timer `created_at = 1000`, so `started_at = 400`.
Actions: `pause(at(700))`, `resume(at(800))`, `stop(at(1000))` all `Ok(())`.
Assertions: `timer.started_at() == at(400)`; `elapsed_seconds(&timer, at(1000)) == Ok(500)`.
Math check: span 400->1000 = 600; paused 700->800 = 100; 600-100 = 500.

### E2 - `src/domain/elapsed.rs` (mod tests)
Name: `paused_timer_after_two_cycles_stays_frozen`
Setup: `started_timer_at(at(0), InitialOffset::zero())`.
Actions: `pause(at(100))`, `resume(at(150))`, `pause(at(300))` all `Ok(())`. Timer is now Paused.
Assertions: `elapsed_seconds(&timer, at(300)) == Ok(250)`; `elapsed_seconds(&timer, at(9_999)) == Ok(250)`.
Math check: running 0->100 = 100; paused 100->150 excluded; running 150->300 = 150; total 250.

### P1 - `src/domain/timer_editability_tests.rs`
Name: `name_and_comment_are_editable_while_running`
Setup helper (see section 4.5). Actions: `rename(Some("Client A"))`, `set_comment(Some("draft"))`.
Assertions: `name() == Some("Client A")`, `comment() == Some("draft")`, `state() == TimerState::Running`.

### P2 - `src/domain/timer_editability_tests.rs`
Name: `name_and_comment_are_editable_while_paused`
Actions: `pause(at(1100))`; then `rename(Some("Client B"))`, `set_comment(Some("paused note"))`.
Assertions: name/comment as set; `state() == TimerState::Paused`.

### P3 - `src/domain/timer_editability_tests.rs`
Name: `name_and_comment_are_editable_after_stop`
Actions: `stop(at(1200))`; then `rename(Some("Client C"))`, `set_comment(Some("final"))`.
Assertions: name/comment as set; `state() == TimerState::Stopped`; `stopped_at() == Some(at(1200))`.

### P4 - `src/domain/timer_editability_tests.rs`
Name: `blank_name_and_comment_normalize_to_none_after_edit`
Setup: helper `started_timer_at(at(0))` (so display name is predictable).
Actions: `rename(Some("First"))`, then `rename(Some("   "))`; `set_comment(Some("note"))`, then `set_comment(Some(""))`.
Assertions: `name() == None`; `comment() == None`; `display_name() == "1970-01-01T00:00:00Z"` (same string asserted by existing test `start_validates_inputs_and_backdates`).

### P5 - `src/domain/timer_editability_tests.rs`
Name: `stop_freezes_events_stop_time_rate_and_timezone`
Setup: helper timer with rate `Some(25.5)`, timezone `" Europe/Lisbon "`, created at `at(1000)`.
Actions: `stop(at(1500))` -> `Ok(())`. Then `let before = timer.clone();`
Then perform the attempts:
- `timer.pause(at(1600))` == `Err(DomainError::InvalidTransition { from: TimerState::Stopped, action: TimerAction::Pause })`
- `timer.resume(at(1600))` == `Err(DomainError::InvalidTransition { from: TimerState::Stopped, action: TimerAction::Resume })`
- `timer.stop(at(1600))` == `Err(DomainError::InvalidTransition { from: TimerState::Stopped, action: TimerAction::Stop })`
- `timer.rename(Some("Changed".to_string()))`; `timer.set_comment(Some("changed".to_string()))` (these are the only permitted mutations; they are asserted separately, so after them compare only the frozen fields).
Assertions after the attempts:
- `timer.events() == before.events()` (event log unchanged; length 2)
- `timer.stopped_at() == Some(at(1500))`
- `timer.state() == TimerState::Stopped`
- `timer.started_at() == before.started_at()`
- `timer.timezone() == "Europe/Lisbon"` (leading/trailing spaces trimmed at creation)
- `timer.hourly_rate() == HourlyRate::new(25.5).ok()`
Imports for this file: `use super::*;` plus `use crate::domain::{DomainError, HourlyRate, InitialOffset, TimerStartRequest};`. `TimerState`, `TimerAction`, `Timer`, `UnixSeconds` come from `super::*` (imported in `timer.rs`).

### P6 - `src/domain/timer_editability_tests.rs`
Name: `rename_and_comment_leave_rate_timezone_and_events_untouched_while_running`
Setup: same as P5 but do NOT stop. Record `before = timer.clone()`; call `rename(Some("X".to_string()))` and `set_comment(Some("Y".to_string()))`.
Assertions: `timer.events() == before.events()`; `timer.hourly_rate() == before.hourly_rate()`; `timer.timezone() == before.timezone()`; `timer.state() == TimerState::Running`.

### V1 - `src/time/segment_visibility.rs` (mod tests)
Name: `both_hidden_is_unrepresentable_for_every_flag_pair`
Code to write:
```rust
    #[test]
    fn both_hidden_is_unrepresentable_for_every_flag_pair() {
        let cases = [
            (true, true, true),
            (true, false, true),
            (false, true, true),
            (false, false, false),
        ];
        for (show_hours, show_seconds, expected_valid) in cases {
            let result = SegmentVisibility::new(show_hours, show_seconds);
            assert_eq!(result.is_ok(), expected_valid, "hours={show_hours} seconds={show_seconds}");
            if let Ok(visibility) = result {
                assert!(visibility.shows_hours() || visibility.shows_seconds());
            }
        }
    }
```

## 4. Helper Patterns (copy into each new/edited module; do not share)

4.1 `timer_state.rs`: none needed (T1 is self-contained).
4.2 `timer_transitions.rs`: existing helpers `at`, `request_with`, `offset` already present. None added.
4.3 `elapsed.rs`: existing helpers `at`, `started_timer_at(now, offset)`, `started_timer(offset)`. Reuse them. Note `started_timer(offset)` uses now=1000.
4.4 `segment_visibility.rs`: none needed.
4.5 `timer_editability_tests.rs` (new file) - write exactly these helpers at the top of the file after `use` lines:
```rust
fn at(seconds: i64) -> UnixSeconds {
    UnixSeconds::new(seconds)
}

fn started_timer_at(now_seconds: i64) -> Timer {
    let request = TimerStartRequest {
        name: None,
        comment: None,
        timezone: " Europe/Lisbon ".to_string(),
        hourly_rate: Some(25.5),
        initial_offset: InitialOffset::zero(),
    };
    Timer::start(request, at(now_seconds)).unwrap()
}
```
Use `started_timer_at(1000)` in P1, P2, P3, P5, P6; `started_timer_at(0)` in P4.
Imports at top of file:
```rust
use super::*;
use crate::domain::{DomainError, InitialOffset, TimerStartRequest};
```

## 5. Implementer Steps (in order)

Run every step with the file tools (`read`, `edit`, `write`). Do NOT use PowerShell. Do NOT touch any file not listed.

Step 1 - Preflight
1.1 Run `git status` (bash tool, single command). Expected: clean working tree, or only files this plan will change. If other files are modified or staged, STOP and report to caller.
1.2 Run `git branch --show-current` (single command). Record the name. Do NOT create, switch, or delete branches.

Step 2 - Edit `src/domain/timer_state.rs`
2.1 Read the file. Locate the last line of `mod tests` (the `}` closing `mod tests`, which is the last `}` in the file).
2.2 Insert T1 (code in section 3, T1) immediately before that final `}`, with one blank line before the `#[test]` attribute.
2.3 Do not change any existing test.

Step 3 - Edit `src/domain/timer_transitions.rs`
3.1 Read the file. Locate the final `}` closing `mod tests`.
3.2 Insert T2 immediately before that final `}`.
3.3 Do not change existing imports.

Step 4 - Edit `src/domain/elapsed.rs`
4.1 Read the file. Locate the final `}` closing `mod tests`.
4.2 Insert E1 and E2 before that final `}`. Use the existing `started_timer` / `started_timer_at` helpers.
4.3 For E1, create the offset inline:
```rust
        let offset = InitialOffset::from_segments(OffsetSegments {
            hours: 0,
            minutes: 10,
            seconds: 0,
        })
        .unwrap();
        let mut timer = started_timer(offset);
```
4.4 For E2, `let mut timer = started_timer_at(at(0), InitialOffset::zero());`

Step 5 - Edit `src/domain/timer.rs`
5.1 Read the file. Go to the very end (after `fn event_kind_for`'s closing `}`).
5.2 Append a blank line and then exactly:
```rust
#[cfg(test)]
#[path = "timer_editability_tests.rs"]
mod editability_tests;
```
5.3 Do not add any other content.

Step 6 - Create `src/domain/timer_editability_tests.rs`
6.1 Use the `write` tool. Content = section 4.5 helpers + the 6 tests P1-P6 from section 3. Use real newlines only.
6.2 Each test has its own `#[test]` attribute. Keep one assertion group per test; do not combine tests.

Step 7 - Edit `src/time/segment_visibility.rs`
7.1 Read the file. Locate the final `}` closing `mod tests`.
7.2 Insert V1 before that final `}`.

Step 8 - Local format sanity (optional, container gate covers it)
8.1 Do not run cargo locally (host has no Rust). Skip.

Step 9 - Line-count self-check (read tool)
9.1 Use the read tool on each changed file with `limit: 1` and confirm the reported `total N lines` is <= 200:
- `src/domain/timer_state.rs` (expected ~126)
- `src/domain/timer_transitions.rs` (expected ~158)
- `src/domain/elapsed.rs` (expected ~182)
- `src/domain/timer.rs` (expected ~170)
- `src/domain/timer_editability_tests.rs` (expected ~115)
- `src/time/segment_visibility.rs` (expected ~112)
9.2 If any file is above 200 lines, STOP and report. Do not split files on your own.

Step 10 - Container gate (alpine-vm MCP)
10.1 Call `alpine-vm_vm_status`. Must report running and SSH reachable. If not, STOP and report.
10.2 Call `alpine-vm_vm_run_command` with:
- command: `docker compose -f /multi-time-counter/docker-compose.yml run --rm rust sh scripts/dev-checks.sh`
- timeoutMs: 900000
10.3 Success = `exitCode == 0` AND stdout/combinedOutput contains the line `ALL CHECKS PASSED`. The exit code is authoritative (per tech.md).
10.4 If the failing check is `fmt-check` only (exit line `FAIL fmt-check`), run once:
`docker compose -f /multi-time-counter/docker-compose.yml run --rm rust cargo fmt` (timeoutMs 900000), then repeat step 10.2. Do this ONCE only. Do not run cargo fmt more than once.
10.5 If `check`, `test`, or `clippy` fails:
- Read the failure in the log (`logs/checks/` on the project share; or combinedOutput).
- If the failure is a compile or lint error in a test you wrote (typo, missing import, unused variable, borrow error), fix it in that test file only, then repeat step 10.2.
- If the failing test asserts a value that contradicts the production code (a real behavior difference), go to section 6 (STOP rule). Do NOT edit production code.

Step 11 - Git (after gate passes)
11.1 Read `.gitignore`. Run `git status` (single command). Confirm only the 6 files listed in section 2 are modified/untracked. Anything else: unstage/revert only if it is your own accidental change; otherwise STOP and report.
11.2 Stage exactly these paths (one `git add` per file, single commands):
- `src/domain/timer_state.rs`
- `src/domain/timer_transitions.rs`
- `src/domain/elapsed.rs`
- `src/domain/timer.rs`
- `src/domain/timer_editability_tests.rs`
- `src/time/segment_visibility.rs`
11.3 Run `git diff --cached --stat` and confirm only those 6 files.
11.4 Commit with exact message (single command):
`git commit -m "test(domain): close Task 4 coverage matrix"`
11.5 Do NOT amend. Do NOT push. Do NOT run `git checkout -b`, `git switch`, `git merge`, `git tag`. Do NOT edit `Cargo.toml` or `Cargo.lock`. Do NOT edit the TODO file (the [DONE] marking belongs to the caller's 4.6 step).

Step 12 - Report
12.1 Return to caller: commit hash, gate result line, files changed, count of new tests (expected 9 new: T1, T2, E1, E2, P1-P6, V1 = 11 total new tests; count: T1, T2, E1, E2, P1, P2, P3, P4, P5, P6, V1 = 11).

## 6. STOP Rules (mandatory)

- If any new test fails because production code behaves differently than this plan's expected values, STOP. Report: test name, file, expected vs actual, and the production function involved. Do NOT modify production code. Do NOT weaken or delete the failing assertion to make the gate pass.
- If the gate fails in a check unrelated to the new tests and the failure is in pre-existing code, STOP and report.
- If `git status` at preflight shows unrelated changes, STOP.
- If a file would exceed 200 lines, STOP.

## 7. Acceptance Criteria (mapped to Task 4 bullets)

| Task 4 bullet | Acceptance | Verified by |
|---|---|---|
| Transition legality: each allowed | 4 allowed pairs asserted in one table, values `Some(...)` | T1 (row count 4) |
| Transition legality: each forbidden | 5 forbidden pairs asserted in same table, values `None`; Timer-level rejection covered by P3/P5 | T1, P5 |
| Multiple pause/resume cycles recorded | 2 full cycles produce exact `Started/Paused/Resumed/Paused/Resumed/Stopped` events with exact timestamps | T2 |
| Elapsed across pauses | 2-cycle freeze (E2) and completed pause exclusion with backdated start (E1) | E1, E2 |
| Backdated starts | backdated `started_at == 400` plus pause exclusion gives 500 | E1 |
| Name/comment editable in all states | renames succeed in Running, Paused, Stopped | P1, P2, P3 |
| Everything else readonly once stopped | events, stopped_at, started_at, timezone, rate unchanged after stop and rejected actions | P5 |
| Rate/timezone immutability (while running edits) | unchanged after rename/comment | P6 |
| Blank name/comment normalization after edit | `None` and display name fallback | P4 |
| Segment visibility invariant | every flag pair: result is Ok iff not both hidden; Ok values never both hidden | V1 |
| Container gate | `ALL CHECKS PASSED`, exit 0 | Step 10 |

## 8. Exclusions

- No production code changes (`src/**` non-test code untouched; `timer.rs` only gains the 3-line test module declaration).
- No persistence changes (`src/persistence/**` untouched).
- No documentation changes (`docs/**`, `.agent/**`, `README.md`, `CHANGELOG.md` untouched).
- No `Cargo.toml` / `Cargo.lock` changes. No new dependencies.
- No version bump (stays 0.1.0).
- No branch operations, no push, no tag.
- No new `mod` entries in `src/domain/mod.rs`.
- No changes to `timer_record_tests.rs`, `hourly_rate.rs`, `initial_offset.rs`, `domain_error.rs`.

## 9. Code Review Step (for 4.3 reviewer, not implementer)

- Confirm every new test name matches section 3 exactly.
- Confirm T1 table has exactly 9 rows with 4 `Some` values.
- Confirm no `unwrap()` in production code paths (tests may use `unwrap()`, matching existing tests).
- Confirm rustfmt-style layout (4-space indent, trailing commas, the long `TimerEvent::new` lines wrapped by rustfmt if needed).
- Confirm all new/edited files <= 200 lines.
