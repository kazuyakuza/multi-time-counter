# Fix Plan: Wave 1 Task 3 — code-review findings

Source review: step 4.3, commits `7dcd02f` and `cd42793`.
Authority: `.kilo/plans/20261209-wave1-task3-persistence.md` (PART 1 §6/§8, P2.7, P2.9).
Scope: only the two findings below. Do NOT change behavior, SQL text, signatures, tests' assertions, or add `#[allow]`.

## Findings summary

| # | File | Rule / plan clause | Severity | Action |
|---|---|---|---|---|
| F1 | `src/domain/timer_record.rs` (211 lines) | `max-lines-per-file` ≤ 200; P2.9 "File ≤ 200 lines including tests" | High (hard rule breach) | MUST FIX |
| F2 | `src/persistence/tests/timer_transition_tests.rs` (`fn apply`, 4 params) | P2.9 "≤ 2 parameters per function"; `max-arguments-per-method` | Low (test-only style) | RECOMMENDED FIX |

Observations with no action (recorded for completeness):
- `src/persistence/mod.rs` declares `#[cfg(test)] mod tests;` before `timer_reader` instead of last; cosmetic, no behavior/rule impact.
- SQL string-literal lines in `schema.rs`/`statements.rs` exceed 100 chars; the plan mandates the exact SQL text and rustfmt cannot wrap string literals, so this is an unavoidable plan conflict, not an implementer error.
- `storage_error.rs` test `constraint_failure_maps_to_constraint_violation` body is 11 physical lines (plan said ≤10) purely due to rustfmt splitting the `ffi::Error` literal; not manually fixable without rustfmt reverting it. No action.
- `build_timer` (3 params) and `fixtures::request` (3 params) exceed 2 params but are explicitly mandated verbatim by P2.2.9 and P2.3; not implementer deviations.

Everything else matches the plan: exact public signatures (P2.2.10–12), exact SQL text (P2.2.2 / §4.2), `StorageError` 5 variants + `Debug` only + `from_rusqlite` associated fn with no `From` impl (§5.1–5.2), 8 named storage-error tests, D1–D14 honored, no production `unwrap`/`expect`/`panic!`, no clock calls, no `#[allow]`, no `From<rusqlite::Error>`, and both commits contain exactly the planned paths (7dcd02f = 7 files; cd42793 = 23 files; no Cargo/`.agent`/`docs` changes; working tree clean except the untracked plan file).

---

## F1 (MUST FIX) — `src/domain/timer_record.rs` exceeds 200 lines

The file is 211 lines. Only the inline `#[cfg(test)] mod tests` block (lines 94–211) makes it exceed 200. Move that block into a sibling test file using the pattern already sanctioned in PART 1 §6 (`#[cfg(test)] #[path = "..."] mod tests;`). This is not a new pattern.

### Edit 1 — create `src/domain/timer_record_tests.rs`

Create the new file with exactly this content (this is the body of the current inline module, without the `mod tests { … }` wrapper):

```rust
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
    let record = record_with(
        TimerState::Running,
        Some(700),
        vec![event(EventKind::Started, 400)],
    );
    assert_eq!(
        validate_record(&record),
        Err(DomainError::InconsistentTimerRecord)
    );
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
    let record = record_with(
        TimerState::Running,
        None,
        vec![event(EventKind::Paused, 400)],
    );
    assert_eq!(
        validate_record(&record),
        Err(DomainError::InconsistentTimerRecord)
    );
}
```

### Edit 2 — `src/domain/timer_record.rs`

Replace the entire inline test block — from line 94 (`#[cfg(test)]`) through line 211 (the module's closing `}`) inclusive — with:

```rust
#[cfg(test)]
#[path = "timer_record_tests.rs"]
mod tests;
```

Resulting file: ~97 lines (production code unchanged). New test file: ~118 lines (< 200).

Do not change the production code (lines 1–93) in `timer_record.rs`.

---

## F2 (RECOMMENDED, low) — `apply` test helper has 4 parameters

In `src/persistence/tests/timer_transition_tests.rs`, `fn apply(repository, timer_id, action, second)` has 4 params, exceeding P2.9's ≤2. Collapse to the existing `TimerTransition` DTO (2 params).

### Edit 1 — replace the helper (current lines 44–52)

Replace:

```rust
fn apply(repository: &mut TimerRepository, timer_id: i64, action: TimerAction, second: i64) {
    repository
        .apply_transition(TimerTransition {
            timer_id,
            action,
            at: at(second),
        })
        .unwrap();
}
```

with:

```rust
fn apply(repository: &mut TimerRepository, transition: TimerTransition) {
    repository.apply_transition(transition).unwrap();
}
```

### Edit 2 — update the seven call sites

Replace each `apply(&mut repository, <id>, <action>, <second>);` with a `TimerTransition` literal, e.g.:

- line 17: `apply(&mut repository, TimerTransition { timer_id: id, action: TimerAction::Pause, at: at(1200) });`
- line 18: `apply(&mut repository, TimerTransition { timer_id: id, action: TimerAction::Resume, at: at(1300) });`
- line 19: `apply(&mut repository, TimerTransition { timer_id: id, action: TimerAction::Stop, at: at(1500) });`
- line 59: `apply(&mut repository, TimerTransition { timer_id: id, action: TimerAction::Stop, at: at(1100) });`
- line 82: `apply(&mut repository, TimerTransition { timer_id: id, action: TimerAction::Pause, at: at(1200) });`
- line 121: `apply(&mut repository, TimerTransition { timer_id: second_id, action: TimerAction::Stop, at: at(1200) });`
- line 158: `apply(&mut repository, TimerTransition { timer_id: id, action: TimerAction::Pause, at: at(1200) });`

Keep all test names, order, and assertions unchanged. The `TimerTransition` import is already present.

---

## Verification after fixes

1. `git status` — expect modified `src/domain/timer_record.rs`, `src/persistence/tests/timer_transition_tests.rs`; untracked `src/domain/timer_record_tests.rs`.
2. Container gate (authoritative): `docker compose -f /multi-time-counter/docker-compose.yml run --rm rust sh scripts/dev-checks.sh` on the Alpine VM. Success = `exitCode` 0 AND output contains `ALL CHECKS PASSED`; confirm `PASS fmt-check`, `PASS check`, `PASS test`, `PASS clippy` in `logs/checks/<newest>.log`.
3. Re-confirm `src/domain/timer_record.rs` ≤ 200 lines and no production `unwrap`/`expect`/`panic!`.
4. Commit only the three files above (host git, single commands, no chaining, no amend/push). Suggested message: `fix(domain): move timer_record tests out of file to respect line limit`.

Do NOT update `.agent/project-structure.md` (Task 5, out of scope) and do NOT touch `Cargo.toml`/`Cargo.lock`.
