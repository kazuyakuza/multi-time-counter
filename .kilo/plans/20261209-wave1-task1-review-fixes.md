# Wave 1 — Task 1 Review Fixes (step 4.3, reviewer half)

> Input: `.kilo/plans/20261209-wave1-task1-domain-model.md` (§4, §8) and
> `.agent/todos/20261209/20261209-todo-3-wave1-domain-model-persistence.md` → Task 1.
> Implementer under 50% restriction: apply ONLY the edit below. No scope expansion.
> No commit in this step.

## Findings summary

- Files reviewed: `src/lib.rs` + 12 files in `src/domain/`.
- Evidence: tracked files unchanged (`git diff --stat` empty → `Cargo.toml`, `Cargo.lock`, `src/main.rs` untouched); container log `logs/checks/dev-checks-20261209T224803Z.log` ends with `ALL CHECKS PASSED` (32 tests, clippy `-D warnings` clean).
- Verified OK: ≤200 lines/file, ≤50 lines/method, depth ≤2, private fields except approved DTOs `OffsetSegments`/`TimerStartRequest`, no magic numbers (named consts), single-section `if`/`while` conditions, no commented-out code, no `unwrap`/`expect`/`panic!` in non-test code, transition table only in `timer_state.rs` (other `TimerState::` uses are reads/assignments/tests), no `egui`/`rusqlite`/`SystemTime` in domain, caller-supplied timezone only, public API matches plan §3.
- Caller-approved deviations confirmed present, not flagged: `timezone: String`, no `TimerId`, no restore constructor, Timer tests in `timer_transitions.rs`, 1-param `validate_minutes`/`validate_seconds`.

## FIX-1 [REQUIRED — rule violation] `pause_span_seconds` has 3 parameters

File: `src/domain/elapsed.rs` (lines 44-48).
Problem: `fn pause_span_seconds(events: &[TimerEvent], index: usize, end: UnixSeconds)` passes 3 params, violating `.kilo/rules/max-arguments-per-method.md` (max 2) and plan §4 ("No method has more than 2 parameters"). Plan §3.12 itself prescribed this signature, so this is a plan/rule conflict; the code must still satisfy the project rule.
Secondary benefit: removes the `events[index]` indexing panic path.

### Edit A — replace `paused_seconds` (lines 35-42)

Old:
```rust
fn paused_seconds(events: &[TimerEvent], end: UnixSeconds) -> i64 {
    events
        .iter()
        .enumerate()
        .filter(|(_, event)| event.kind() == EventKind::Paused)
        .map(|(index, _)| pause_span_seconds(events, index, end))
        .sum()
}
```

New:
```rust
fn paused_seconds(events: &[TimerEvent], end: UnixSeconds) -> i64 {
    events
        .iter()
        .enumerate()
        .filter(|(_, event)| event.kind() == EventKind::Paused)
        .map(|(index, event)| {
            let span_end = events
                .get(index + 1)
                .map(|next_event| next_event.at())
                .unwrap_or(end);
            pause_span_seconds(event.at(), span_end)
        })
        .sum()
}
```

### Edit B — replace `pause_span_seconds` (lines 44-48)

Old:
```rust
fn pause_span_seconds(events: &[TimerEvent], index: usize, end: UnixSeconds) -> i64 {
    let pause_at = events[index].at();
    let span_end = events.get(index + 1).map(|event| event.at()).unwrap_or(end);
    span_end.seconds_since(pause_at)
}
```

New:
```rust
fn pause_span_seconds(pause_at: UnixSeconds, span_end: UnixSeconds) -> i64 {
    span_end.seconds_since(pause_at)
}
```

Behavior: identical. Each pause span still ends at the next event timestamp, or at `end` for the open span. `elapsed.rs` stays well under 200 lines; all helpers ≤2 params.

## Apply order & verification

1. Apply Edit A then Edit B in `src/domain/elapsed.rs`. No other file changes.
2. Run the container check:
   `docker compose -f /multi-time-counter/docker-compose.yml run --rm rust sh scripts/dev-checks.sh`
3. Gate: exit 0 and `ALL CHECKS PASSED`; test count stays 32; elapsed tests still green.
4. Do NOT commit (orchestrator handles commit in step 4.6).
