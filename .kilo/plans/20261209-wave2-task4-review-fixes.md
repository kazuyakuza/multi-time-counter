# Task 4 (Live Ticking) — Code Review Fix Plan

> Review scope: commit `09b4318` vs `.kilo/plans/20261209-wave2-task4-live-ticking.md`
> (binding T4-D1…T4-D6), frontend spec §5 (V15/V16), TODO Task 4.
> Reviewer did NOT implement, commit, push, or touch the TODO file.
> Basis: `git show 09b4318`; full-file reads; VM compile with
> `cargo check --tests --locked` (exit 0, 1 warning); host greps.

## 1. Verdict

Implementation matches the binding plan on every structural point
(placement, single call site, named constant, in-memory predicate, rendered
order, frozen paused rendering, test set). One defect: an unused test helper
that emits a compiler `dead_code` warning. One informational note (no code
change).

## 2. Findings

| ID | Severity | Location | Finding | Action |
|---|---|---|---|---|
| F1 | Medium | `src/app/app_state_ticking_tests.rs:10-18` | `fn start_request()` is never referenced by any of the four tests (`create_timer` builds its own request internally). Verified: `cargo check --tests --locked` → `warning: function 'start_request' is never used ... lib test generated 1 warning`. The gate still prints `ALL CHECKS PASSED` only because `scripts/dev-checks.sh` runs `cargo clippy` without `--all-targets` (tests are not linted) and `cargo test` does not deny warnings. This is dead code (code-guidelines: no unused members) and would fail the first `clippy --all-targets -D warnings` run. Origin: the helper was instructed by implementation plan T4-D5 Step 2; this fix plan is the authorization to correct that plan defect. | Apply §3 |
| N1 | Informational (no action) | `src/app/app_state_ticking_tests.rs:1-2` | Header says `app_state_tests.rs` "is at its 200-line limit"; it is 188/200 ("near" would be accurate). Wording copied verbatim from the plan; no behavioral impact. | None |

## 3. F1 — Exact fix

In `src/app/app_state_ticking_tests.rs`, delete lines 10–18 (the whole
`start_request` function and the blank line that follows it), leaving the file
header followed directly by `in_memory_repository()`:

```rust
//! Repaint-predicate tests for `AppState::has_running_timers` (separate file:
//! `app_state_tests.rs` is at its 200-line limit; compiled via `#[path]`).

use rusqlite::Connection;

use super::*;
use crate::domain::TimerAction;
use crate::persistence::TimerTransition;

fn in_memory_repository() -> TimerRepository {
    TimerRepository::new(Connection::open_in_memory().unwrap()).unwrap()
}
```

- No other change in this file.
- Do NOT add `#[allow(dead_code)]` (forbidden) and do NOT "use" the helper from
  a test to silence it — the four sanctioned tests must stay byte-identical
  (T4-D5 names and assertions).
- `use super::*;` is a glob: removing the helper introduces no unused-import
  warning (`TimerStartRequest`/`InitialOffset` resolve through the glob and are
  not separately imported).
- No change to `app_state.rs` or `tempus_deck_app.rs`.

## 4. Verification (implementer)

1. VM only (`alpine-vm` MCP; `vm_status` first):
   `docker compose -f /multi-time-counter/docker-compose.yml run --rm rust cargo check --tests --locked`
   → exit 0 AND output free of `warning:` lines.
2. Gate (must pass before any commit):
   `docker compose -f /multi-time-counter/docker-compose.yml run --rm rust sh scripts/dev-checks.sh`
   → exit 0 AND `ALL CHECKS PASSED`.
3. Optional evidence for 4.5a: `git diff --stat` shows only
   `src/app/app_state_ticking_tests.rs` (−9 lines); all four tests still present.
4. Commit (single, gated; suggested message):
   `git -C C:\repo\multi-time-counter commit -am "fix(test): drop unused ticking-test helper"`
   Do not push; do not touch the TODO file; do not stage `logs/` or untracked
   plan files.

## 5. Out of Scope

- No changes to `app_state.rs`, `tempus_deck_app.rs`, `tabs.rs`, `timer_card.rs`,
  `debounce.rs`, `clock.rs`, `domain/`, `persistence/`, `time/`.
- No change to `scripts/dev-checks.sh` (the `--all-targets` clippy gap is a
  tooling observation for 4.5b, not a Task 4 fix).
- No version, dependency, doc, or TODO edits; no push.
