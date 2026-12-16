# Plan: Wave 4 Task 1 — Reopen Recompute (Timers Keep Counting While App Is Closed)

> **Source TODO:** `.agent/todos/20261209/20261209-todo-6-wave4-persistence-recovery.md` →
> section "Task 1: Reopen recompute (timers keep counting while app is closed)".
> **Global plan:** `.kilo/plans/20261215-wave4-persistence-recovery.md` (decision **D1** pins the
> approach — this plan does NOT re-derive it; it verifies the chain and encodes the tests).
> **Type:** tests only (D4: no front-end → 4.1b / 4.2–4.6, no 4.1a/4.5a).
> **Branch (already created in step 2, before this task):** `feat/wave4-persistence-recovery`.
> **Version (already bumped in step 3):** 0.3.0 — 4.2 must NOT touch `Cargo.toml`/`Cargo.lock`.

## 0. Scope Summary

Close the two Task 1 bullets with integration tests in `src/app/`:

1. **Bullet 1** — "All start/pause/resume/stop timestamps are persisted at the moment of the
   state change (already guaranteed by Wave 1/3 — verify and strengthen with integration
   tests)."
2. **Bullet 2** — "On app startup, elapsed time for every non-stopped timer is recomputed from
   the persisted timestamps; the UI shows running timers already advanced."

Per D1: boot already loads all timers from SQLite (`main.rs::boot_app_state` → `AppState::new`)
and every frame computes elapsed from stored timestamps via `elapsed_seconds(timer, now)`
(`timer_card.rs::elapsed_text`), so "elapsed keeps counting while closed" is satisfied **by
construction**. Task 1's work = **verify the chain and lock it with integration tests**.
No new UI. No production code expected — and this analysis (§1) proves NO gap, so **no
production change is planned**.

## 1. Gap Analysis (decided; no open questions)

Files read for this analysis: `src/main.rs` (87 lines), `src/app/app_state.rs` (199),
`src/app/app_state_sources.rs` (14), `src/app/app_state_test_helpers.rs` (34),
`src/app/app_state_tests.rs` (185), `src/app/app_state_history_tests.rs` (152),
`src/app/app_state_ticking_tests.rs`, `src/app/timer_card.rs` (189), `src/app/clock.rs` (43),
`src/domain/elapsed.rs` (170), `src/domain/timer_event.rs` (29), `src/domain/mod.rs` (22),
`src/persistence/timer_repository.rs` (188), `src/persistence/stored_timer.rs` (27),
`src/persistence/tests/timer_round_trip_tests.rs` (78),
`src/persistence/tests/timer_transition_tests.rs` (168), `src/app/mod.rs` (47),
`docs/egui-ui-conventions.md` §8, `.agent/project-structure.md`.

### The D1 chain, verified (each link with file:line evidence)

| # | Requirement | Evidence (file:line) |
|---|---|---|
| 1 | Timestamps persisted **at the moment of the state change** | `src/persistence/timer_repository.rs` header comment (lines 19–22: "All timestamps arrive from the caller; persistence never reads a clock"); `save` (33–51) writes the timer row + `Started` event in ONE transaction; `apply_transition` (65–103) dispatches the action with the caller-supplied timestamp, inserts the newest event row (83–90) and updates state + `stopped_at` (91–100) in ONE transaction |
| 2 | Boot loads **all** timers from SQLite | `src/main.rs::boot_app_state` (54–71): data dir → timer connection/repository → `AppState::new`; `src/app/app_state.rs::AppState::new` (40–54) runs `reload_from_db` (56–67) which calls `repository.list_by_state` for `Running`, `Paused` and `Stopped` |
| 3 | Elapsed recomputed **from stored timestamps** every frame | `src/app/timer_card.rs::elapsed_text` (89–94) calls `elapsed_seconds(self.stored_timer.timer(), self.now)`; `now` is the single per-frame clock read (`clock.rs` is the sole `SystemTime::now()` call site) |
| 4 | Elapsed semantics correct while "closed" | `src/domain/elapsed.rs`: `reference_end` (20–26) — stopped → `stopped_at`; paused → last event timestamp (frozen; closing cannot add time); running → `now`; paused spans subtracted (35–48) |
| 5 | Restart mechanism (established precedent) | `src/app/app_state_history_tests.rs::restart_starts_with_empty_temp_and_reloads_removed_rows` (lines 145–146): `let AppState { repository, .. } = state;` → `AppState::new(sources(repository))` — a fresh boot over the SAME in-memory database |

### GAP (the only one)

No existing test asserts **elapsed advancement across a restart**:

- `app_state_tests.rs` asserts list placement at boot, never elapsed values of rebooted timers.
- `app_state_history_tests.rs` has the only restart test — it asserts History/temp behavior
  only, never elapsed.
- `persistence/tests/*` assert field/event round trips at the SAME timestamps (no time gap).
- `elapsed.rs` inline tests are domain-only (never go through persistence/boot).

ACTION: new `#[path]` test module `app_state_reopen_recompute_tests.rs` with tests R1–R6 (§4).

### Gap verdict for production code

**No production gap is proven.** Links 1–5 above are complete and already unit/integration
tested at their own layers. Therefore: **no production change in this task**. If any R-test
fails because production behaves differently than the expected values in §4, that IS a proven
gap → STOP rule §8 applies (escalate to the planner; never patch production in 4.2).

## 2. Encoded Mechanism Decisions (implementer must NOT re-choose)

### 2.1 Injection mechanism — THE ONE: synthetic timestamps injected at write time THROUGH the repository-backed `AppState` public API

Every persisted timestamp in this project is caller-supplied (`timer_repository.rs` lines
19–22). So a synthetic timeline is injected through the exact production write path:

- **Start timestamp:** `state.create_timer(UnixSeconds::new(T0), zero_segments())` — creation
  IS start; with the zero offset, `started_at == created_at == T0`, persisted verbatim.
- **Pause/Resume/Stop timestamps:** `state.apply(TimerTransition { timer_id, action, at:
  UnixSeconds::new(T1) })` — the timestamp is persisted verbatim with the event row.

**Explicitly NOT used (and why):** no direct SQL `UPDATE` of stored timestamps and no
`TimerRepository::connection()` accessor in `src/app/` tests. Reasons, in priority order:

1. Boundary rule (`.agent/project-info/architecture.md` Boundary Rules; conventions doc): SQL
   text lives ONLY in `persistence/` — `connection()` is used solely by
   `src/persistence/tests/` today.
2. API injection reaches the same production rows; a SQL mutation would test a write path the
   app never executes at runtime (the app has no "edit timestamps" operation).
3. Repo-wide test convention: fixed synthetic timestamps, never the wall clock
   (`clock.rs` is already unit-tested; `elapsed_seconds` is pure and tested with synthetic
   `now` in `elapsed.rs`).

### 2.2 Simulating "wall-clock advance while the app was closed"

Deterministic and sufficient: create/transition the timers with synthetic timestamps
(§2.1), **restart over the same in-memory database** (§2.3), then evaluate the SAME pure
function the per-frame UI readout uses (`timer_card.rs::elapsed_text` →
`elapsed_seconds`) with a synthetic later `now`. The stored timestamps of the rebooted timer
are identical to what the production reboot would hold; only `now` differs (synthetic vs.
`clock::now_unix()`), and `clock.rs` maps `SystemTime` → `UnixSeconds` monotonically (already
unit-tested). Every assertion is deterministic — no clock reads in tests.

### 2.3 Restart mechanism — THE ONE: destructure-and-reboot over the same connection

Encoded as ONE new shared fixture helper in `app_state_test_helpers.rs` (§5):

```rust
pub(super) fn restart(state: AppState) -> AppState {
    let AppState { repository, .. } = state;
    AppState::new(sources(repository)).unwrap()
}
```

This is the established pattern from `app_state_history_tests.rs` lines 145–146, promoted to
a named helper so all six tests share it (and Task 4 of this wave can reuse it). It works
because `app_state_test_helpers.rs` is a direct child module of `app_state` (declared via
`#[cfg(test)] #[path]` from `app_state.rs`), so the private-field destructure compiles exactly
as it does in `history_tests`. The fresh `AppState::new` re-runs the full production boot read
(`reload_from_db` over the SAME SQLite rows). A NEW geometry store is built by `sources` —
same as every existing test (its settings connection is separate and irrelevant here).

## 3. Placement Decisions + Line Budget

| File | Action | Lines before | Lines after (approx) | Limit 200 |
|---|---|---|---|---|
| `src/app/app_state_tests.rs` | add 4-line nested `#[path]` module declaration | 185 | 189 | OK |
| `src/app/app_state_test_helpers.rs` | append `restart` helper (§5) | 34 | 41 | OK |
| `src/app/app_state_reopen_recompute_tests.rs` | NEW file (§4) | 0 | ~145 | OK |

**Why the new module is declared as a NESTED `#[path]` child of the `tests` module
(`app_state_tests.rs`), not directly from `app_state.rs`:** `app_state.rs` is at 199/200
lines — a direct 4-line declaration would exceed the 200-line cap. The nested-child pattern
is established and documented: `src/app/info_window_lifecycle_tests.rs` ("a nested `#[path]`
child declared from `info_window_state_tests.rs`", conventions §8) and
`src/app/action_drain_repaint_test_helpers.rs` (nested child of `action_drain_repaint_tests.rs`).
The grandchild keeps full descendant access to `app_state` internals (same privacy rules as
`history_tests`), needs NO `app/mod.rs` change (the test module lives inside the private
`app_state` subtree), and requires ZERO edits to the 199-line `app_state.rs`.

**Exact insertion into `src/app/app_state_tests.rs`** — after the last `use` line
(`use crate::persistence::{TimerTransition, TimerUpdateError};`, line 10), with one blank line
before and after, mirroring `info_window_state_tests.rs` lines 4–6:

```rust
#[cfg(test)]
#[path = "app_state_reopen_recompute_tests.rs"]
mod reopen_recompute_tests;
```

No other `app_state_tests.rs` content changes. No `mod` line in `src/app/mod.rs`. No change
to `src/app/app_state.rs` at all.

## 4. Exact Test List (R1–R6)

New file: `src/app/app_state_reopen_recompute_tests.rs`. All egui-free, in-memory SQLite
(through the shared `test_helpers` fixtures), NO clock reads, all timestamps synthetic.
Expected math is verified per test.

### 4.1 File header + imports (exact)

```rust
//! Reopen-recompute integration tests (Wave 4 Task 1, decision D1): every
//! start/pause/resume/stop timestamp is persisted at the moment of the state
//! change, and a fresh `AppState` booted over the same database recomputes the
//! elapsed time of every non-stopped timer from the persisted timestamps.

use super::super::AppState;
use super::super::test_helpers::{in_memory_repository, restart, sources, zero_segments};
use crate::domain::{
    EventKind, TimerAction, TimerEvent, TimerState, UnixSeconds, elapsed_seconds,
};
use crate::persistence::{StoredTimer, TimerTransition};
```

Then the local time helpers (exact):

```rust
const STARTED_AT: i64 = 1_700_000_000;
const CLOSED_GAP: i64 = 3_600;

fn at(seconds: i64) -> UnixSeconds {
    UnixSeconds::new(seconds)
}
```

Import notes (do NOT add or remove): `AppState` via `super::super` (the module is private in
`app/mod.rs`, but the grandchild is inside its visibility subtree — same style as
`info_window_lifecycle_tests.rs` line 5); `restart`/`zero_segments`/`in_memory_repository`/
`sources` are `pub(super)` items of `test_helpers`; `elapsed_seconds` is re-exported from
`crate::domain` (`domain/mod.rs` line 14); `TimerEvent::new` is public (`timer_event.rs`
line 18). `Timer` is NOT imported — everything goes through `StoredTimer::timer()` methods.

### 4.2 R1 — `restarted_running_timer_keeps_state_and_advances_elapsed` (Bullet 2: running timers already advanced on startup)

```rust
#[test]
fn restarted_running_timer_keeps_state_and_advances_elapsed() {
    let mut state = AppState::new(sources(in_memory_repository())).unwrap();
    state.create_timer(at(STARTED_AT), zero_segments()).unwrap();
    let timer_id = state.running_timers()[0].id();

    let restarted = restart(state);
    assert_eq!(restarted.running_timers().len(), 1);
    assert_eq!(restarted.paused_timers().len(), 0);
    assert_eq!(restarted.stopped_timers().len(), 0);
    let timer = restarted.running_timers()[0].timer();
    assert_eq!(restarted.running_timers()[0].id(), timer_id);
    assert_eq!(timer.state(), TimerState::Running);
    assert_eq!(timer.started_at(), at(STARTED_AT));
    assert_eq!(elapsed_seconds(timer, at(STARTED_AT + CLOSED_GAP)), Ok(3_600));
    assert_eq!(
        elapsed_seconds(timer, at(STARTED_AT + 2 * CLOSED_GAP)),
        Ok(7_200)
    );
}
```

Math check: zero offset → `started_at == T0`; running counts to `now`: 3 600 s and 7 200 s
later respectively. The second assertion shows the rebooted timer keeps counting (same
behavior the per-frame UI readout produces).

### 4.3 R2 — `restarted_paused_timer_is_frozen_at_its_pause_timestamp` (Bullet 2: closing cannot add time to a PAUSED timer)

```rust
#[test]
fn restarted_paused_timer_is_frozen_at_its_pause_timestamp() {
    let mut state = AppState::new(sources(in_memory_repository())).unwrap();
    state.create_timer(at(STARTED_AT), zero_segments()).unwrap();
    let timer_id = state.running_timers()[0].id();
    state
        .apply(TimerTransition {
            timer_id,
            action: TimerAction::Pause,
            at: at(STARTED_AT + 100),
        })
        .unwrap();

    let restarted = restart(state);
    assert_eq!(restarted.paused_timers().len(), 1);
    assert_eq!(restarted.running_timers().len(), 0);
    let timer = restarted.paused_timers()[0].timer();
    assert_eq!(timer.state(), TimerState::Paused);
    assert_eq!(elapsed_seconds(timer, at(STARTED_AT + 100)), Ok(100));
    assert_eq!(elapsed_seconds(timer, at(STARTED_AT + CLOSED_GAP)), Ok(100));
}
```

Math check: `reference_end` freezes a paused timer at its last event (`elapsed.rs` 20–26), so
a `now` 3 500 s after the pause still yields 100 — the closed gap adds nothing.

### 4.4 R3 — `restarted_running_timer_after_resume_excludes_the_paused_span` (Bullet 2 + retained events)

```rust
#[test]
fn restarted_running_timer_after_resume_excludes_the_paused_span() {
    let mut state = AppState::new(sources(in_memory_repository())).unwrap();
    state.create_timer(at(STARTED_AT), zero_segments()).unwrap();
    let timer_id = state.running_timers()[0].id();
    state
        .apply(TimerTransition {
            timer_id,
            action: TimerAction::Pause,
            at: at(STARTED_AT + 100),
        })
        .unwrap();
    state
        .apply(TimerTransition {
            timer_id,
            action: TimerAction::Resume,
            at: at(STARTED_AT + 200),
        })
        .unwrap();

    let restarted = restart(state);
    assert_eq!(restarted.running_timers().len(), 1);
    let timer = restarted.running_timers()[0].timer();
    assert_eq!(timer.state(), TimerState::Running);
    let kinds: Vec<EventKind> = timer.events().iter().map(TimerEvent::kind).collect();
    assert_eq!(
        kinds,
        [EventKind::Started, EventKind::Paused, EventKind::Resumed]
    );
    assert_eq!(elapsed_seconds(timer, at(STARTED_AT + 3_700)), Ok(3_600));
}
```

Math check: span `T0 .. T0+3 700` = 3 700 s; paused span 100..200 = 100 s excluded → 3 600 s.

### 4.5 R4 — `restarted_stopped_timer_freezes_at_its_stop_timestamp` (Bullet 1: stop timestamp persisted; stopped ignores `now`)

```rust
#[test]
fn restarted_stopped_timer_freezes_at_its_stop_timestamp() {
    let mut state = AppState::new(sources(in_memory_repository())).unwrap();
    state.create_timer(at(STARTED_AT), zero_segments()).unwrap();
    let timer_id = state.running_timers()[0].id();
    state
        .apply(TimerTransition {
            timer_id,
            action: TimerAction::Stop,
            at: at(STARTED_AT + 500),
        })
        .unwrap();

    let restarted = restart(state);
    assert_eq!(restarted.stopped_timers().len(), 1);
    assert_eq!(restarted.running_timers().len(), 0);
    let timer = restarted.stopped_timers()[0].timer();
    assert_eq!(timer.state(), TimerState::Stopped);
    assert_eq!(timer.stopped_at(), Some(at(STARTED_AT + 500)));
    assert_eq!(elapsed_seconds(timer, at(STARTED_AT + CLOSED_GAP)), Ok(500));
}
```

### 4.6 R5 — `restarted_timer_records_every_state_change_timestamp_exactly` (Bullet 1: timestamps persisted AT THE MOMENT of each state change — full lifecycle, exact kinds AND timestamps)

```rust
#[test]
fn restarted_timer_records_every_state_change_timestamp_exactly() {
    let mut state = AppState::new(sources(in_memory_repository())).unwrap();
    state.create_timer(at(STARTED_AT), zero_segments()).unwrap();
    let timer_id = state.running_timers()[0].id();
    state
        .apply(TimerTransition {
            timer_id,
            action: TimerAction::Pause,
            at: at(STARTED_AT + 100),
        })
        .unwrap();
    state
        .apply(TimerTransition {
            timer_id,
            action: TimerAction::Resume,
            at: at(STARTED_AT + 200),
        })
        .unwrap();
    state
        .apply(TimerTransition {
            timer_id,
            action: TimerAction::Stop,
            at: at(STARTED_AT + 300),
        })
        .unwrap();

    let restarted = restart(state);
    let timer = restarted.stopped_timers()[0].timer();
    let expected = [
        TimerEvent::new(EventKind::Started, at(STARTED_AT)),
        TimerEvent::new(EventKind::Paused, at(STARTED_AT + 100)),
        TimerEvent::new(EventKind::Resumed, at(STARTED_AT + 200)),
        TimerEvent::new(EventKind::Stopped, at(STARTED_AT + 300)),
    ];
    assert_eq!(timer.events(), expected.as_slice());
}
```

### 4.7 R6 — `reboot_recomputes_every_non_stopped_timer_in_the_active_view` (Bullet 2: "EVERY non-stopped timer" — running advances AND paused frozen in one rebooted merged view, newest-first retained)

```rust
#[test]
fn reboot_recomputes_every_non_stopped_timer_in_the_active_view() {
    let mut state = AppState::new(sources(in_memory_repository())).unwrap();
    state.create_timer(at(STARTED_AT), zero_segments()).unwrap();
    let running_id = state.running_timers()[0].id();
    state
        .create_timer(at(STARTED_AT + 10), zero_segments())
        .unwrap();
    let paused_id = state.active_timers_newest_first()[0].id();
    state
        .apply(TimerTransition {
            timer_id: paused_id,
            action: TimerAction::Pause,
            at: at(STARTED_AT + 20),
        })
        .unwrap();

    let restarted = restart(state);
    let active_ids: Vec<i64> = restarted
        .active_timers_newest_first()
        .iter()
        .map(StoredTimer::id)
        .collect();
    assert_eq!(active_ids, vec![paused_id, running_id]);
    let running_timer = restarted.running_timers()[0].timer();
    assert_eq!(elapsed_seconds(running_timer, at(STARTED_AT + CLOSED_GAP)), Ok(3_600));
    let paused_timer = restarted.paused_timers()[0].timer();
    assert_eq!(elapsed_seconds(paused_timer, at(STARTED_AT + CLOSED_GAP)), Ok(10));
}
```

Math check: the second timer starts at `T0+10` and pauses at `T0+20` → frozen at 10 s while
`now` is `T0+3 600`; the first (still running) counts the full 3 600 s. Newest-first order
(id descending) survives the reboot.

### 4.8 Formatting constraints for all tests

- One `#[test]` per behavior; no combined mega-tests; `.unwrap()` allowed in tests (repo
  convention).
- rustfmt will reflow; keep `TimerTransition { timer_id, action, at }` literals exactly as in
  §4 (4-space indent, trailing commas). After writing, if only `fmt-check` fails, the single
  `cargo fmt` fallback in §7 applies (once).
- No comments inside test bodies (self-documenting names; the file-level `//!` header only).
- Boolean conditions: none needed. Max args: every helper ≤ 1 param. All new items private
  (`fn at`, `const`s) or `pub(super)` (the `restart` helper, matching the existing helpers).

## 5. `restart` Helper (exact edit to `src/app/app_state_test_helpers.rs`)

Append at the END of the file (after the `sources` function), with one blank line before:

```rust
/// Simulates an app restart over the SAME in-memory database: destructures the
/// state to recover its repository (connection and every persisted row) and
/// boots a fresh `AppState` from it, exactly like the production boot chain
/// (`main.rs::boot_app_state` → `AppState::new` → `reload_from_db`).
pub(super) fn restart(state: AppState) -> AppState {
    let AppState { repository, .. } = state;
    AppState::new(sources(repository)).unwrap()
}
```

Nothing else changes in that file. The destructure pattern is proven to compile in this exact
struct (`app_state_history_tests.rs` line 145); placing it in the helpers (a DIRECT child of
`app_state`) keeps that guarantee for the grandchild test module too.

## 6. Implementer Steps (4.2 — in order; file tools only, NO PowerShell)

**Allowed files (exhaustive):** `src/app/app_state_tests.rs`,
`src/app/app_state_test_helpers.rs`, `src/app/app_state_reopen_recompute_tests.rs` (new).
NOTHING else. In particular NOT: `src/app/app_state.rs`, `src/app/mod.rs`, `src/domain/**`,
`src/persistence/**`, `Cargo.toml`, `Cargo.lock`, the TODO file, `main.rs`, any UI/renderer
file.

**Step 1 — Preflight (STOP on mismatch):**
1.1 `git status` — working tree must contain only untracked/modified plan-artifact files
(`.kilo/plans/*`, docs artifacts). Any unrelated modified `src/` file → STOP and report.
1.2 `git branch --show-current` — MUST be `feat/wave4-persistence-recovery`. Otherwise STOP.
1.3 Read `Cargo.toml` — version MUST already be `0.3.0` (bumped in step 3 of the wave).
Otherwise STOP and report (do NOT bump it yourself).

**Step 2 — Edit `src/app/app_state_tests.rs`:** insert the 3-line module declaration block
from §3 after line 10 (`use crate::persistence::{TimerTransition, TimerUpdateError};`),
blank line before and after. Touch nothing else.

**Step 3 — Edit `src/app/app_state_test_helpers.rs`:** append the `restart` helper (§5) at
the end of the file. Touch nothing else.

**Step 4 — Create `src/app/app_state_reopen_recompute_tests.rs`:** write the file with the
exact header/imports/helpers (§4.1) and the six tests R1–R6 (§4.2–§4.7), in that order.
Real newlines only (never literal `\n`). Keep test names byte-exact.

**Step 5 — Line-count self-check (read tool, `limit: 1`):** confirm each changed/new file
reports ≤ 200 total lines: `app_state_tests.rs` (~189), `app_state_test_helpers.rs` (~41),
`app_state_reopen_recompute_tests.rs` (~145). If any exceeds 200 → STOP (do not split on
your own).

**Step 6 — Container gate (alpine-vm MCP):**
6.1 Call `alpine-vm_vm_status`. Must report the VM running/SSH-reachable; otherwise STOP.
6.2 Call `alpine-vm_vm_run_command` with EXACTLY:
- command: `docker compose -f /multi-time-counter/docker-compose.yml run --rm rust sh scripts/dev-checks.sh`
- timeoutMs: `900000`
6.3 Success = `exitCode == 0` AND output contains `ALL CHECKS PASSED`. The exit code is
authoritative (cargo stderr may be missing from MCP capture; logs land in `logs/checks/`,
gitignored). Expected test count: **268** (current 262 + 6 new).
6.4 If ONLY `fmt-check` fails (`FAIL fmt-check` line), run ONCE:
`docker compose -f /multi-time-counter/docker-compose.yml run --rm rust cargo fmt`
(timeoutMs 900000), then repeat 6.2. Never run `cargo fmt` more than once.
6.5 If `check`, `test` or `clippy` fails: read the failing output/log. If it is a
compile/lint error in the NEW test code (typo, unused import, borrow error), fix ONLY in the
three allowed files and repeat 6.2. If a test's EXPECTED VALUE contradicts the production
behavior → STOP rule §8. Failures in pre-existing code → STOP and report.

**Step 7 — Git (after gate passes):**
7.1 Read `.gitignore`; run `git status`. Verify NO `.gitignore`-matching files would be staged
(`logs/`, `target/`, `dist/` must stay out). Unstage anything accidental; unrelated dirt → STOP.
7.2 Stage EXACTLY (three single `git add` commands):
`src/app/app_state_tests.rs`, `src/app/app_state_test_helpers.rs`,
`src/app/app_state_reopen_recompute_tests.rs`.
7.3 `git diff --cached --stat` — confirm exactly those three files.
7.4 Commit (single command, exact message):
`git commit -m "test(app): lock reopen recompute with restart integration tests"`
7.5 Do NOT amend, push, tag, checkout, merge, or edit the TODO file (the `[DONE]` marking
belongs to the caller's 4.6 step).

**Step 8 — Report to caller:** commit hash, gate result line (`ALL CHECKS PASSED`, exit 0),
files changed, new-test count (6), new total (268).

## 7. Test Build/Run Details

- All Rust work runs in the container (`rust:1.99.1-bookworm`) on the Alpine VM — the host has
  NO Rust/Cargo. `scripts/dev-checks.sh` runs, in order: `cargo fmt --check`,
  `cargo check --locked`, `cargo test --locked`, `cargo clippy --locked -- -D warnings`
  (every check runs even if an earlier one fails).
- Note (recorded repo-wide): clippy runs WITHOUT `--all-targets`, so test code is not
  linted — unused imports in tests would still surface as rustc warnings during
  `cargo test`; write imports exactly as §4.1.
- The new tests live behind `#[cfg(test)]`; they do not affect the release build.

## 8. STOP Rules (mandatory)

- A new test fails because production behaves differently from the §4 expected values → this
  is a PROVEN GAP (contradicts D1's "no production code expected"): STOP, report test name,
  file, expected vs actual, and the production function involved. Do NOT modify production
  code. Do NOT weaken/delete the failing assertion.
- Gate failure in pre-existing code → STOP and report.
- Preflight mismatches (branch, version, dirty tree) → STOP and report.
- Any file would exceed 200 lines → STOP and report.
- `vm_status` reports the VM down → STOP and report.

## 9. Documentation Updates (4.4 of THIS task — MINIMAL only; the big doc pass is Task 4)

Exactly ONE edit, by the docs-specialist in this task's 4.4 step, its own commit:

- `.agent/project-structure.md`: in the `app/` file list, immediately after the
  `app_state_details_tests.rs` entry (line 22), insert one new bullet (same indentation,
  4 spaces + `    - `):

```
    - app_state_reopen_recompute_tests.rs - Wave 4 Task 1 reopen-recompute integration tests via a nested `#[path]` child of the `tests` module (declared from app_state_tests.rs; app_state.rs had no line budget): create running/paused/stopped timers with synthetic timestamps through the AppState API, restart over the same in-memory database with the shared `restart` helper, and assert state/event retention plus elapsed recomputation (running advances by the closed gap, paused and stopped stay frozen)
```

- Commit: `git add .agent/project-structure.md .kilo/plans/20261215-wave4-task1-reopen-recompute.md`
  then `git commit -m "docs: record reopen-recompute test module and Task 1 plan"`.
- Explicitly DEFERRED to Task 4 (per global plan D5): `architecture.md` recovery data-flow,
  `docs/egui-ui-conventions.md` §8 real-examples list, full project-structure refresh.
- If the caller prefers artifact commits at 4.6 (the most recent precedent), the plan file can
  be left unstaged here and committed at 4.6 — the caller decides; either is acceptable.

## 10. Acceptance Criteria (mapped to Task 1 bullets)

| Task 1 bullet | Acceptance | Verified by |
|---|---|---|
| All start/pause/resume/stop timestamps persisted at the moment of the state change (verified + strengthened with integration tests) | Full-lifecycle event log (Started/Paused/Resumed/Stopped) with EXACT kinds and timestamps survives a restart verbatim; `started_at` and `stopped_at` retained | R5, R1 (`started_at`), R4 (`stopped_at`) |
| On startup, elapsed for every non-stopped timer is recomputed from persisted timestamps | Fresh boot over the same DB: RUNNING timer advances by the whole closed gap (and keeps counting), PAUSED stays frozen at its pause timestamp, running-after-resume excludes the paused span | R1, R2, R3 |
| The UI shows running timers already advanced | The card readout calls the SAME `elapsed_seconds(timer, now)` the tests assert (`timer_card.rs::elapsed_text`); `now` comes from the sole `clock.rs` site (already unit-tested) — no UI change per D1 | R1, R6 + §1 evidence rows 3–4 |
| Stopped timers unaffected / state retention on boot | Stopped timer frozen at `stopped_at`, lands in History; every non-stopped timer lands in the merged active view newest-first with correct states | R4, R6 |
| Container gate | `ALL CHECKS PASSED`, exit 0, 268 tests | §6 step 6 |

## 11. Exclusions

- NO production code changes: `src/app/app_state.rs`, `src/app/mod.rs`, `src/main.rs`,
  `src/domain/**`, `src/persistence/**`, all renderer/UI files — untouched.
- No new UI, no dialogs, no checkpoint code (Tasks 2–3), no settings work.
- No `Cargo.toml`/`Cargo.lock` changes, no new dependencies, no version change (0.3.0 already
  set in step 3).
- No branch operations, no push (push happens only in wave step 5), no tag.
- No changes to the TODO file (4.6 step), no CHANGELOG entry (Wave 6 policy).
- No docs beyond §9 (Task 4 does the big doc pass).
- No raw SQL and no `connection()` usage in `src/app/` tests (§2.1).

## 12. Rules Compliance Checklist (for 4.3 reviewer)

- 200-line cap: §3 line budget; reviewer re-verifies with the read tool.
- Single-section boolean conditions: no boolean conditions are added at all.
- Max-2 params: `restart(1)`, `at(1)`; no multi-param helpers introduced.
- Private-by-default: `at`/consts private; `restart` is `pub(super)` like its sibling helpers.
- No commented-out code; no comments inside test bodies; file header `//!` only.
- No per-frame DB reads: untouched (tests read in-memory lists; the only repository calls are
  boot/transition writes, matching production flow).
- Clock discipline: no clock reads in tests; `clock.rs` untouched and remains the sole
  `SystemTime` site.
- Self-documenting names: test names state the behavior; `STARTED_AT`/`CLOSED_GAP` named
  constants (no magic numbers in assertions).
- Boundary rules respected: SQL only in `persistence/`; domain not touched; UI layer not
  touched.

## 13. Code Review Step (4.3 — for the reviewer, not the implementer)

- Confirm the three §6-allowed files are the ONLY changed `src/` files in the commit.
- Confirm test names/paths match §4 exactly (R1–R6, file
  `src/app/app_state_reopen_recompute_tests.rs`, module `reopen_recompute_tests`).
- Confirm the declaration block in `app_state_tests.rs` matches §3 and sits after the imports.
- Confirm `restart` matches §5 verbatim (destructure + `AppState::new(sources(repository))`).
- Confirm §2 mechanisms were followed (no SQL mutation, no `connection()`, no clock reads).
- Confirm all assertions match §4 values (no "adjusted" expectations).
- Confirm §11 exclusions (nothing else changed; `git show --stat <commit>`).

## 14. Implementer Restrictions (4.2 — junior, 50% restriction)

- Execute ONLY §6 steps 1–8 in order; every deviation is a STOP.
- Zero authority over: scope, architecture, production code, other tasks (2–4), branch/version
  operations, the TODO file, docs beyond §9.
- Any ambiguity, gate failure outside the new tests, or proven production gap → STOP and
  return the question/report to the caller. NEVER invent fixes, never weaken assertions.
