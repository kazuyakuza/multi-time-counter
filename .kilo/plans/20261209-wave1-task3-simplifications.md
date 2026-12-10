# Plan: Wave 1 Task 3 — Simplifications (step 4.3, code-simplifier review)

Source review: `src/lib.rs`, `src/domain/{domain_error,mod,timer,timer_record}.rs`, all `src/persistence/**` (incl. `tests/`).
Implementation plan reviewed against: `.kilo/plans/20261209-wave1-task3-persistence.md` (PART 1 + PART 2).
Target implementer: JUNIOR developer, 50% restriction. Execute ONLY the items below, exactly as written. No commits. No builds/gates in this step (a later workflow step runs the container gate).

Sanctioned deviations NOT touched here (per caller): `storage_codes` test `unwrap`; `assert_lifecycle_fields`/`assert_lifecycle_events` helpers; removed unused imports; plan-internal 3-param exceptions (`request`, `record_with`, `build_timer`).

## S1 (REQUIRED) — `src/domain/timer_record.rs` exceeds the 200-line file limit

- Current file: 211 lines (violates `.kilo/rules/max-lines-per-file.md` and plan P2.9 "File ≤ 200 lines including tests"). It is the only in-scope file over the limit.
- Fix mirrors the precedent already approved in plan PART 1 §6: move the inline test module to a sibling file declared via `#[cfg(test)] #[path = "..."]`. The `#[path]` pattern is the plan's own remedy for this exact situation; no new pattern is invented.

### S1.1 Edit `src/domain/timer_record.rs`

Delete the entire test module: from the line `#[cfg(test)]` (immediately after the closing brace of `fn action_for_event`) through the final `}` of the file (current lines 94–211). At that position, append exactly:

```rust
#[cfg(test)]
#[path = "timer_record_tests.rs"]
mod tests;
```

Everything above (module doc, `TimerRecord`, `validate_record`, all private fns, `action_for_event`) stays byte-identical. Result: 96 lines.

### S1.2 Create `src/domain/timer_record_tests.rs`

Exact content (verbatim move of the old test bodies, dedented; no test names, inputs, or assertions changed):

```rust
//! Validation tests for rehydrated timer records.

use super::*;

fn at(seconds: i64) -> UnixSeconds {
    UnixSeconds::new(seconds)
}

fn event(kind: EventKind, seconds: i64) -> TimerEvent {
    TimerEvent::new(kind, at(seconds))
}

fn record_with(
    state: TimerState,
    stopped_at: Option<i64>,
    events: Vec<TimerEvent>,
) -> TimerRecord {
    TimerRecord {
        name: None,
        comment: None,
        timezone: "UTC".to_string(),
        hourly_rate: None,
        created_at: at(1000),
        started_at: at(400),
        stopped_at: stopped_at.map(at),
        state,
        events,
    }
}

#[test]
fn running_record_with_pause_validates() {
    let record = record_with(
        TimerState::Paused,
        None,
        vec![
            event(EventKind::Started, 400),
            event(EventKind::Paused, 700),
        ],
    );
    assert!(validate_record(&record).is_ok());
}

#[test]
fn stopped_record_without_stop_time_is_rejected() {
    let record = record_with(
        TimerState::Stopped,
        None,
        vec![
            event(EventKind::Started, 400),
            event(EventKind::Stopped, 700),
        ],
    );
    assert_eq!(
        validate_record(&record),
        Err(DomainError::InconsistentTimerRecord)
    );
}

#[test]
fn running_record_with_stop_time_is_rejected() {
    let record = record_with(TimerState::Running, Some(700), vec![event(EventKind::Started, 400)]);
    assert_eq!(validate_record(&record), Err(DomainError::InconsistentTimerRecord));
}

#[test]
fn non_chronological_events_are_rejected() {
    let record = record_with(
        TimerState::Running,
        None,
        vec![
            event(EventKind::Started, 400),
            event(EventKind::Paused, 700),
            event(EventKind::Resumed, 600),
        ],
    );
    assert_eq!(
        validate_record(&record),
        Err(DomainError::InconsistentTimerRecord)
    );
}

#[test]
fn event_sequence_not_matching_state_is_rejected() {
    let record = record_with(
        TimerState::Running,
        None,
        vec![
            event(EventKind::Started, 400),
            event(EventKind::Paused, 700),
        ],
    );
    assert_eq!(
        validate_record(&record),
        Err(DomainError::InconsistentTimerRecord)
    );
}

#[test]
fn first_event_must_be_started() {
    let record = record_with(TimerState::Running, None, vec![event(EventKind::Paused, 400)]);
    assert_eq!(validate_record(&record), Err(DomainError::InconsistentTimerRecord));
}
```

Notes for the implementer:
- `use super::*;` keeps working: the child module sees the parent's items and imports exactly as before.
- All 6 test names and both helpers (`at`, `event`, `record_with`) are unchanged; zero coverage change.
- If the later gate reports `FAIL fmt-check`, run `cargo fmt` in the container (allowed by plan PART 1 §7.5 / P2.5.5). Do not hand-fix formatting.

### S1.3 Self-check

- `wc -l src/domain/timer_record.rs src/domain/timer_record_tests.rs` → both ≤ 200 (expect ≈96 and ≈122).
- `grep -n "unwrap(\|expect(\|panic!" src/domain/timer_record_tests.rs` → no matches (none exist in the moved code).

## S2 (RECOMMENDED) — deduplicate repeated snapshot literals in `src/persistence/tests/checkpoint_repository_tests.rs`

The `CheckpointSnapshot { active_timer_id: None, snapshot_state: TimerState::Paused, saved_at: at(1000) }` literal is written 3 times. Extract a 1-param helper (rule-compliant; identical values; no coverage change).

### S2.1 Add helper immediately after `fn open_checkpoint()` (after current line 11):

```rust
fn paused_snapshot(saved_at: i64) -> CheckpointSnapshot {
    CheckpointSnapshot {
        active_timer_id: None,
        snapshot_state: TimerState::Paused,
        saved_at: at(saved_at),
    }
}
```

### S2.2 Replace the three literals

1. In `saved_snapshot_round_trips`, replace lines
   ```rust
    let snapshot = CheckpointSnapshot {
        active_timer_id: None,
        snapshot_state: TimerState::Paused,
        saved_at: at(1000),
    };
   ```
   with:
   ```rust
    let snapshot = paused_snapshot(1000);
   ```
2. In `second_save_overwrites_single_row`, replace lines
   ```rust
    repository
        .save(CheckpointSnapshot {
            active_timer_id: None,
            snapshot_state: TimerState::Paused,
            saved_at: at(1000),
        })
        .unwrap();
   ```
   with:
   ```rust
    repository.save(paused_snapshot(1000)).unwrap();
   ```
   Leave the `replacement` literal (Running@2000) untouched.
3. In `clear_removes_snapshot`, replace lines
   ```rust
    let snapshot = CheckpointSnapshot {
        active_timer_id: None,
        snapshot_state: TimerState::Paused,
        saved_at: at(1000),
    };
   ```
   with:
   ```rust
    let snapshot = paused_snapshot(1000);
   ```
   Leave `unknown_active_timer_is_rejected` (Some(999) literal) untouched — it differs in a field.

### S2.3 Self-check

- Imports `CheckpointSnapshot`, `TimerState`, `at` are all still used elsewhere in the file (replacement literal, `TimerState::Running`, `saved_at: at(2000)`), so no import edits and no unused-import clippy risk.
- Test count and names unchanged (5 tests).

## Decision note for caller (NOT an implementer task)

`fn apply(...)` in `src/persistence/tests/timer_transition_tests.rs` (line 44) has **4 parameters**, violating `max-arguments-per-method.md`. It is test-only and was not prescribed by the plan (implementer-authored dedup, used at 7 call sites).

Every local fix is rule-neutral-or-worse:
- Reshaping to `fn apply(repository: &mut TimerRepository, transition: TimerTransition)` (2 params) forces inline `TimerTransition { timer_id, action, at: at(n) }` construction at all 7 sites → file grows from 168 to ≈220 lines, violating `max-lines-per-file.md`.
- Any partial-DTO variant still needs ≥3 params.

Recommendation: **sanction the 4-param test helper** (consistent with the already-sanctioned plan-internal 3-param exceptions), OR approve a follow-up TODO splitting `timer_transition_tests.rs` (e.g., FK/cascade tests into a second file) so the 2-param reshape fits. Caller decision required; the implementer must not act on this section without it.

## Considered and rejected (do NOT change)

| Candidate | File | Why rejected |
|---|---|---|
| Merge `from_rusqlite`'s 3 helpers (`extract_constraint_message`/`is_constraint_violation`/`message_or_default`) into one guarded match | `storage_error.rs` | Plan §5.2 explicitly prescribes the helper decomposition and the `is_constraint_violation` shape; the redundant `_` arm is cheap defensive safety. Plan adherence > −14 lines. |
| Extract `begin_transaction` helper (used by `save` + `apply_transition`) | `timer_repository.rs` | Bodies are plan-exact; duplication is 2 occurrences of a standard rusqlite idiom; small gain, real plan deviation. |
| Wrap >100-char SQL string literals (`statements.rs` lines 3/10/26, `schema.rs` line 32) via multi-line raw strings | `statements.rs`, `schema.rs` | rustfmt cannot split string literals and the gate passed; splitting changes the plan-mandated byte-exact SQL text (adds whitespace). Cosmetic only. |
| `match <bool>` → `if/else` in `ensure_offset_matches` | `timer_reader.rs` | Plan P2.2.9 #10 dictated the match form (single-section boolean rule style). |
| Tuple `(Option<i64>, String, String)` between `read_checkpoint_columns`/`decode_checkpoint` | `checkpoint_repository.rs` | Plan P2.2.12 dictated it and pre-cleared clippy. |
| Shared normalization lines between `Timer::start`/`Timer::from_record` | `timer.rs` | Both bodies are plan-exact; extracting changes plan code for 2 lines. |
| Unreachable `_ => false` arm in `events_are_chronological` | `timer_record.rs` | Plan-exact; guards `windows` contract cheaply. |

## Acceptance criteria for S1–S2

- [ ] `src/domain/timer_record.rs` ≤ 200 lines, production code byte-identical to before except the removed test block.
- [ ] `src/domain/timer_record_tests.rs` exists, ≤ 200 lines, declares the same 6 `#[test]` fns and 3 helpers.
- [ ] `checkpoint_repository_tests.rs` has the 1-param `paused_snapshot` helper; the 3 Paused@1000 literals are gone; the Running@2000 and Some(999) literals remain.
- [ ] No test added, renamed, removed, or weakened anywhere in this plan.
- [ ] No `#[allow]`, no `Cargo.*` changes, no commit made. Container gate (next workflow step) must still report `ALL CHECKS PASSED` with the same total test count.
