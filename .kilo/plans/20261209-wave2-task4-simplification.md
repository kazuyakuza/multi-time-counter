# Task 4 Simplification Plan — Live Ticking (Wave 2)

> 4.3 simplification review output for Task 4 of
> `.agent/todos/20261209/20261209-todo-4-wave2-app-shell-tabs.md`.
> Scope: the Task 4 diff (`09b4318`) in `src/app/app_state.rs`,
> `src/app/app_state_ticking_tests.rs`, `src/app/tempus_deck_app.rs`.
> Implementer: JUNIOR developer under 50% restriction. Every step below is
> fully specified; make ZERO judgment calls. If anything is ambiguous or the
> gate fails and the fix is not listed here, STOP and return to the caller.

## 0. Review verdict

The implementation matches the fixed decisions T4-D1…T4-D6 and the global
D1–D12; all structural aspects (predicate shape, `pub(crate)` visibility,
`update()` tail, constant placement, file sizes ≤ 200, methods ≤ 50 lines,
nesting ≤ 2, ≤ 2 params) are already optimal. **One** genuine simplification
was found; everything else examined was explicitly rejected (see §4 — do NOT
do those things).

## 1. Finding S1 — dead test helper in `app_state_ticking_tests.rs`

- `start_request()` (lines 10–18) is defined but never called in
  `src/app/app_state_ticking_tests.rs`. All four tests create timers through
  `AppState::create_timer`, which builds its own request internally.
- It was copied mechanically because plan T4-D5 listed "the three tiny
  helpers", but only two of the three are actually needed here. T4-D5's
  binding intent (separate file, sanctioned duplication because
  `app_state_tests.rs` is at 188/200 lines) is fully preserved by keeping
  `in_memory_repository` and `sources`; shipping an unused helper is dead
  code, contrary to the repo's no-dead-code direction (`#[allow(dead_code)]`
  is banned; the gate missed the warning only because `dev-checks.sh` runs
  clippy without `--all-targets`).
- This is a pure deletion in a `#[cfg(test)]`-compiled file: zero behavior
  change to production code, zero test-coverage loss.

## 2. Step 1 — Delete `start_request` (the ONLY code change)

File: `src/app/app_state_ticking_tests.rs` (84 lines → 74 lines).

Delete EXACTLY this block, i.e. current lines 10–19 (the function plus the
single blank line that follows it), keeping the blank line ABOVE it (line 9)
so the imports block stays separated from `in_memory_repository` by one
blank line:

```rust
fn start_request() -> TimerStartRequest {
    TimerStartRequest {
        name: None,
        comment: None,
        timezone: "Europe/Lisbon".to_string(),
        hourly_rate: None,
        initial_offset: InitialOffset::zero(),
    }
}
```

Required result after the edit (lines 4–11 of the new file):

```rust
use rusqlite::Connection;

use super::*;
use crate::domain::TimerAction;
use crate::persistence::TimerTransition;

fn in_memory_repository() -> TimerRepository {
    TimerRepository::new(Connection::open_in_memory().unwrap()).unwrap()
}
```

Notes (do not act beyond them):

- Do NOT touch the `use` statements: `TimerStartRequest`/`InitialOffset`
  arrive through the `use super::*;` glob, so no import becomes unused.
- Do NOT touch the module doc header (lines 1–2), the two remaining
  helpers, or any of the four tests.
- Do NOT touch `src/app/app_state_tests.rs` — its `start_request` IS used
  there (4 call sites) and the file is out of Task 4 scope.

## 3. Step 2 — Gate (mandatory before any commit)

Host Windows has no Cargo; run via the `alpine-vm` MCP only:

1. `alpine-vm_vm_status` first; if the VM is down, STOP and report.
2. `docker compose -f /multi-time-counter/docker-compose.yml run --rm rust sh scripts/dev-checks.sh`
3. Acceptance: exit code 0 AND `ALL CHECKS PASSED` in the output.
4. On failure: read the newest `logs/checks/dev-checks-<UTC>.log` (`ls` then
   `cat` on the VM). Only a rustfmt diff in `app_state_ticking_tests.rs` is
   in scope (fix = re-run `cargo fmt` equivalent layout: one blank line
   between items, no trailing whitespace). Any other failure → STOP, return
   to caller. Max 3 attempts.

Windows cross-build is NOT required for this change (it is invisible to
non-test compilation: the deleted code lives in a `#[cfg(test)]` module and
`cargo build` never compiles it).

## 4. Explicitly rejected changes (anti-scope-creep — do NOT do these)

1. **No shared test-fixture module** for `in_memory_repository`/`sources`:
   violates fixed decision T4-D5 and would modify out-of-scope
   `app_state_tests.rs`.
2. **No `fresh_state()` helper** collapsing the repeated
   `AppState::new(sources(in_memory_repository()))`: adds a helper, deviates
   from the fixed file shape, readability gain is marginal.
3. **No loop** over the two `apply(Stop)` blocks in
   `stopped_timers_are_not_reported_running`: sequential form matches the
   house style of `app_state_tests.rs`.
4. **No changes to `tempus_deck_app.rs`**: the `update()` tail, the
   `TICK_INTERVAL_MS` constant, and the doc header are byte-mandated by
   fixed decisions T4-D2/T4-D3.
5. **No visibility changes in `app_state.rs`**: `has_running_timers` is
   already `pub(crate)` (T4-D1); the pre-existing `pub` list getters are
   Task 3 code, out of scope.
6. No file-size, naming, comment, or import reordering changes anywhere.

## 5. Constraints (fixed, from the workflow)

- Zero behavior change; no production-code edits; no new files.
- No redesign of T4-D1…T4-D6 or global D1–D12.
- No Task 5 / docs work, no TODO-file edits, no pushes, no version changes,
  no dependency changes, no `Cargo.lock` churn.
- All files stay ≤ 200 lines (after the edit: 110 / 74 / 90).

## 6. Acceptance checklist

- [ ] `start_request` block (old lines 10–19) deleted; file is 74 lines.
- [ ] Only file changed: `src/app/app_state_ticking_tests.rs`.
- [ ] Gate: `ALL CHECKS PASSED` + exit 0 (cite the log filename).
- [ ] `grep -n start_request src/app/app_state_ticking_tests.rs` → no hits;
      `src/app/app_state_tests.rs` still has its 4 call sites intact.
- [ ] `git status` shows exactly one modified file; no `logs/` staged.
