# Plan: Wave 1 Task 4 - Simplifications (Step 4.3, code-simplifier output)

> Target: Task 4 sources (`src/domain/timer_state.rs`, `timer_transitions.rs`, `elapsed.rs`, `timer.rs`, `timer_editability_tests.rs`, `src/time/segment_visibility.rs`) as committed in step 4.2.
> Constraint inherited from the Task 4 plan (section 8): **tests-only task**. No production code is changed by this plan. Production sections of the reviewed files were checked and need no test-scope changes.
> Every step below preserves coverage exactly: no assertion is weakened, removed-without-subsumption, or narrowed.

## 0. Compliance review result (no action needed)

Checked and clean:
- All files <= 200 lines (127 / 152 / 173 / 171 / 111 / 108). No new method > 50 lines (largest: T1 ~40, P5 ~34). Max nesting <= 2. Helpers <= 2 args. No multi-section boolean in control flow (the `||` in V1 is inside `assert!` in the sanctioned plan code - not a control-flow condition). No commented-out code.
- `timer.rs` module declaration matches the sanctioned `timer_record.rs` pattern exactly (`#[cfg(test)]` + `#[path = ...]` + private `mod`).
- T2 per-action `Ok(())` asserts and the P1-P3 split are intentional (plan Step 6.2 forbids combining; existing lifecycle test uses the same per-action assert style). Not flagged.
- E2 (`paused_timer_after_two_cycles_stays_frozen`) and the existing `multiple_pause_cycles_are_all_excluded` assert different semantics (freeze-while-paused vs. total-after-stop). Both kept.

## 1. Approved simplifications (Section A) - execute as written

Minor, local, zero coverage impact. Safe under 50% restriction.

### A1 - `src/domain/elapsed.rs`: extract duplicated 10-minute offset literal

Two tests build the same 6-line `InitialOffset::from_segments` literal: the existing `backdated_start_includes_the_offset` and the Task 4 test `backdated_start_with_pause_cycle_excludes_pause`. Extract a module helper and call it from both.

Step A1.1 - Insert the helper immediately after `fn started_timer` (after its closing `}`):

```rust
    fn ten_minutes_offset() -> InitialOffset {
        InitialOffset::from_segments(OffsetSegments {
            hours: 0,
            minutes: 10,
            seconds: 0,
        })
        .unwrap()
    }
```

Step A1.2 - In `backdated_start_includes_the_offset`, replace these 7 lines:

```rust
        let offset = InitialOffset::from_segments(OffsetSegments {
            hours: 0,
            minutes: 10,
            seconds: 0,
        })
        .unwrap();
        let mut timer = started_timer(offset);
```

with this single line:

```rust
        let mut timer = started_timer(ten_minutes_offset());
```

Step A1.3 - In `backdated_start_with_pause_cycle_excludes_pause`, apply the identical replacement (same 7 lines, same 1-line result).

Do not change any other line of either test. `InitialOffset` and `OffsetSegments` remain imported and used (helper body + `InitialOffset::zero()` call sites), so no import edits.

### A2 - `src/domain/timer_editability_tests.rs`: extract `stopped_reject` helper in P5

P5 repeats the same `DomainError::InvalidTransition { from: TimerState::Stopped, action: ... }` literal 3 times (18 lines). The sibling module `timer_transitions.rs` already uses a `reject(...)` helper; mirror it.

Step A2.1 - Insert after the `started_timer_at` helper (after its closing `}`):

```rust
fn stopped_reject(action: TimerAction) -> DomainError {
    DomainError::InvalidTransition {
        from: TimerState::Stopped,
        action,
    }
}
```

`TimerAction`, `TimerState` arrive via `use super::*;` (both imported in `timer.rs`); `DomainError` is already imported. Do not touch the `use` lines.

Step A2.2 - In `stop_freezes_events_stop_time_rate_and_timezone`, replace these 21 lines (the three multi-line `assert_eq!` blocks for pause/resume/stop):

```rust
    assert_eq!(
        timer.pause(at(1600)),
        Err(DomainError::InvalidTransition {
            from: TimerState::Stopped,
            action: TimerAction::Pause
        })
    );
    assert_eq!(
        timer.resume(at(1600)),
        Err(DomainError::InvalidTransition {
            from: TimerState::Stopped,
            action: TimerAction::Resume
        })
    );
    assert_eq!(
        timer.stop(at(1600)),
        Err(DomainError::InvalidTransition {
            from: TimerState::Stopped,
            action: TimerAction::Stop
        })
    );
```

with these 3 lines:

```rust
    assert_eq!(timer.pause(at(1600)), Err(stopped_reject(TimerAction::Pause)));
    assert_eq!(timer.resume(at(1600)), Err(stopped_reject(TimerAction::Resume)));
    assert_eq!(timer.stop(at(1600)), Err(stopped_reject(TimerAction::Stop)));
```

All other P5 lines (setup, renames, frozen-field asserts, the sanctioned events-length assert) stay byte-identical.

### A3 - `src/domain/timer_state.rs`: named binding instead of tuple index in T1

`filter(|row| row.2.is_some())` is an opaque magic index; the table rows are `(state, action, expected)`. Replace that one line (currently spanning the wrapped `assert_eq!` - change only the closure, keep rustfmt wrapping of the surrounding `assert_eq!` intact):

From:

```rust
        assert_eq!(
            expected_table.iter().filter(|row| row.2.is_some()).count(),
            4
        );
```

To:

```rust
        assert_eq!(
            expected_table.iter().filter(|(_, _, e)| e.is_some()).count(),
            4
        );
```

Nothing else in T1 changes.

## 2. Scope decision for caller (Section B) - do NOT execute without explicit approval

### B1 - `src/domain/timer_state.rs`: delete the 8 per-pair tests subsumed by T1

The T1 matrix (added by Task 4) asserts all 9 `(state, action)` pairs, fully subsuming the 8 pre-existing tests `running_can_pause`, `running_can_stop`, `paused_can_resume`, `paused_can_stop`, `stopped_rejects_pause`, `stopped_rejects_resume`, `stopped_rejects_stop`, `running_rejects_resume_and_paused_rejects_pause` (current lines 32-83). T1 also carries a per-row failure message. Deleting the 8 saves ~52 lines with zero coverage loss; the gap-analysis in the Task 4 plan itself calls the per-pair coverage "piecemeal".

Why this is a decision, not an approved step: it deletes tests created by an earlier wave, i.e. a scope call beyond local refactoring. If approved, the exact procedure is: remove those 8 `#[test]` functions (contiguous block, lines 32-83 plus one trailing blank line), leaving `use super::*;` followed directly by T1. File drops 127 -> ~75 lines.

## 3. Explicitly rejected proposals (do not act on these)

- Combining P1/P2/P3 into one parameterized test: forbidden by Task 4 plan Step 6.2; per-state test names are the clarity mechanism. Rejected.
- Removing T2's five `Ok(())` asserts as redundant with the final full-vector equality: they assert the return contract of each call, matching repo test style. Rejected.
- Inlining production `pause_span_seconds` (elapsed.rs line 50) or other production tweaks: production code is out of scope for a tests-only task. Rejected for this cycle.
- Adding a blank line between the `use` block and `fn at` in `timer_transitions.rs` tests (line 25/26): cosmetic, pre-existing code, rustfmt-neutral. Rejected as noise.

## 4. Post-conditions and verification (for the implementer)

Expected sizes after Section A only: `timer_state.rs` 127, `timer_transitions.rs` 152, `elapsed.rs` ~161, `timer.rs` 171, `timer_editability_tests.rs` ~97, `segment_visibility.rs` 108. All <= 200.

Verification (container only, per project rule - host has no Rust):
1. `alpine-vm_vm_status` must report running/SSH reachable; otherwise STOP and report.
2. `alpine-vm_vm_run_command`: `docker compose -f /multi-time-counter/docker-compose.yml run --rm rust sh scripts/dev-checks.sh` (timeoutMs 900000). Success = `exitCode == 0` and `ALL CHECKS PASSED`.
3. If only `fmt-check` fails, run `docker compose -f /multi-time-counter/docker-compose.yml run --rm rust cargo fmt` once, then repeat step 2.
4. Any `check`/`test`/`clippy` failure in an edited test: STOP and report the log; do not touch production code, do not weaken assertions.
5. Files touched must be exactly: `src/domain/elapsed.rs`, `src/domain/timer_editability_tests.rs`, `src/domain/timer_state.rs` (Section A) - plus nothing else unless caller approves Section B.
6. Commit per caller instruction; suggested message: `refactor(test): dedupe Task 4 domain test helpers`. Do not push.

## 5. Coverage preservation statement

- A1/A2: pure extraction of existing expressions into helpers; every assertion value is unchanged.
- A3: filter predicate renamed, same rows counted.
- B1 (only if approved): deleted assertions exist verbatim inside T1, each with the `"{state:?} + {action:?}"` message.
