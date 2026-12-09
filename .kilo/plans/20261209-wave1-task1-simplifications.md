# Wave 1 — Task 1 Simplification Plan (step 4.3, simplifier half)

> Reviewed: `src/lib.rs` + all 12 files in `src/domain/` against `.kilo/plans/20261209-wave1-task1-domain-model.md` and the context rules.
> Implementer: JUNIOR under 50% restriction. Apply steps 1–3 exactly as written. No other file may change. No commits. Do not run builds (container check runs in 4.6).

## 0. Review verdict

The implementation is rule-compliant and faithful to the plan. Verified:

- All files ≤ 200 lines (largest: `initial_offset.rs` 147). No method > 50 lines. No function > 2 params. Nesting depth ≤ 2.
- No multi-section `if`/`while` conditions; `is_valid_amount` uses `&&` only in a return expression (allowed by plan §3.8).
- No magic numbers in logic (named consts everywhere, incl. `DAYS_PER_ERA - 1` instead of a raw `146_096`).
- All fields private except the two justified DTOs; public API matches plan §3 plus the sanctioned `timer_transitions.rs` split (`apply_transition` is `pub(super)`, as §2 prescribes).
- `unwrap()` only inside `#[cfg(test)]`; no `panic!`/`expect`/`unreachable!`; no `SystemTime`, `egui`, `rusqlite` in `src/domain/`.
- Transition logic exists only in `timer_state.rs::after_action`.
- Caller decisions respected and NOT flagged: String timezone, no `TimerId`, no restore constructor, Timer tests in `timer_transitions.rs`, 1-param `validate_minutes`/`validate_seconds`.

Three small simplifications remain (steps 1–3). Nothing else is worth changing.

---

## Step 1 — `src/domain/elapsed.rs` (tests): remove duplicated request literal

`multiple_pause_cycles_are_all_excluded` rebuilds the whole `TimerStartRequest` literal only because it needs `now = 0`. Generalize the existing helper instead.

1a. In `mod tests`, replace the existing helper:

```rust
    fn started_timer(offset: InitialOffset) -> Timer {
```

with these two helpers (same body, `now` parameterized; the second keeps every other call site working):

```rust
    fn started_timer_at(now: UnixSeconds, offset: InitialOffset) -> Timer {
        let request = TimerStartRequest {
            name: None,
            comment: None,
            timezone: "UTC".to_string(),
            hourly_rate: None,
            initial_offset: offset,
        };
        Timer::start(request, now).unwrap()
    }

    fn started_timer(offset: InitialOffset) -> Timer {
        started_timer_at(at(1_000), offset)
    }
```

1b. In `multiple_pause_cycles_are_all_excluded`, replace these 8 lines:

```rust
        let request = TimerStartRequest {
            name: None,
            comment: None,
            timezone: "UTC".to_string(),
            hourly_rate: None,
            initial_offset: InitialOffset::zero(),
        };
        let mut timer = Timer::start(request, at(0)).unwrap();
```

with this 1 line:

```rust
        let mut timer = started_timer_at(at(0), InitialOffset::zero());
```

Do not touch any assertion or timestamp. `UnixSeconds` is already in scope via `use super::*;`. All other tests keep calling `started_timer(...)`.

## Step 2 — `src/domain/elapsed.rs`: flatten `last_event_at`

Replace the whole function:

```rust
fn last_event_at(timer: &Timer) -> UnixSeconds {
    match timer.events().last() {
        Some(event) => event.at(),
        None => timer.started_at(),
    }
}
```

with:

```rust
fn last_event_at(timer: &Timer) -> UnixSeconds {
    timer
        .events()
        .last()
        .map_or(timer.started_at(), |event| event.at())
}
```

Same behavior, one boilerplate match removed. No `unwrap` is introduced (the `started_at()` fallback is kept — required: `unwrap()` is forbidden in non-test code).

## Step 3 — Blank-line style consistency (mechanical, cosmetic)

`timer.rs`, `timer_transitions.rs` and `initial_offset.rs` pack items with no blank line between them; every other domain file separates items with one blank line. Apply this single rule: **between two adjacent items (struct/impl/fn/test, or methods inside an `impl`/helpers inside `mod tests`) that currently have no blank line, insert exactly one blank line.** Items:

- `src/domain/timer.rs`: before `impl Timer {`, between all methods inside `impl Timer` (15 gaps), before `fn normalize_timezone`, before `fn normalize_optional_text`, before `fn event_kind_for`.
- `src/domain/timer_transitions.rs`: before `impl Timer {`, between `pause`/`resume`/`stop`, before `#[cfg(test)]`, between every helper (`at`, `request_with`, `offset`, `reject`, `out_of_order`) and between `#[test]` items.
- `src/domain/initial_offset.rs`: between `validate_minutes` and `validate_seconds` (the only packed gap in the file).

Constraints: add blank lines only — change no code, remove nothing. Do not add a blank line inside an existing expression or `match` arm. Resulting sizes stay far under the 200-line file limit (excess blank lines are impossible here: rustfmt accepts exactly this style; `cargo fmt --check` in 4.6 must still pass).

---

## Explicit non-goals (do NOT change)

- `validate_minutes`/`validate_seconds` duplication (caller decision), `normalize_timezone`/`event_kind_for`/`record_stop_time` helpers (mandated by plan §3.11), the transition table, `display_name`'s match, all public API surface, `mod.rs`, `lib.rs`, `Cargo.toml`, `main.rs`, and every assertion/test value.

## Expected outcome

- No behavior change, no public API change, no test coverage change (test count stays 32; assertions untouched).
- `elapsed.rs` ≈ 139 lines; rule compliance unchanged (all still green).

## TODO-file proposal for the caller (NOT executed here, NOT a file I created)

- **D-1 (fold into Task 2, which already plans `src/time/`):** `SECONDS_PER_HOUR` and `SECONDS_PER_MINUTE` are duplicated in `iso_date_time.rs` and `initial_offset.rs`. Consolidating them into one shared module requires a 13th file (Task 1 scope is fixed at 12 files per plan §2), so do it when Task 2 creates `src/time/` and moves `format_iso_utc` there (per global plan §1.6).
