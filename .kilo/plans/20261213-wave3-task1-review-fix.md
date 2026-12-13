# Review Fix Plan — Wave 3 Task 1: Initial Time (Backdating) Input (Cycle A, sub-step 4.3)

> **Reviewed artifact:** commit `f9c55f4` (`feat(app): add initial-time (backdating)
> input for new timers`) on branch `feat/wave3-timer-lifecycle-ui` (HEAD, working tree
> clean except the two untracked planner files).
> **Binding inputs:** implementation plan `20261213-wave3-task1-backdating.md`, front-end
> spec `20261213-wave3-task1-backdating-frontend-spec.md` (V36–V55), TODO Task 1,
> `.agent/project-info/architecture.md`, `.kilo/rules/`.
> **Nature of this document:** fix plan only — no code was modified by the reviewer.

---

## 1. Verdict

The Task 1 implementation **matches the plan and spec in behavior and scope**. One
**blocking** rule violation exists (200-line limit). The two implementer-reported
deviations are adjudicated below; both are **correct** and need no code change. All other
findings are non-blocking observations.

- Blocking (must fix): **F1** — `src/app/app_state_tests.rs` is **207 lines** (> 200).
- Accepted deviation (no action): **D-A** — `window_sizing_tests.rs` single-card `360.0`.
- Accepted deviation (no action): **D-B** — root cause of the 207-line growth in
  `app_state_tests.rs`; fixed by F1.

---

## 2. Blocking fix

### F1 — Split lifecycle-transition tests out of `src/app/app_state_tests.rs`

**Rule violated:** `.kilo/rules/max-lines-per-file.md` — "Code files mustn't exceed 200
lines" (applies to `src/`). The file is 207 lines after the mechanical `zero_segments()`
reflows (it was ~188 before Step 10). Front-end spec **V52** also states "all source/test
files respect 200 lines."

**Chosen approach (consistent with existing convention):** carve the four
`apply_*` transition tests into a dedicated `#[path]` test file, mirroring the existing
`app_state_ticking_tests.rs` / `app_state_ordering_tests.rs` split pattern (each split
file re-declares its tiny helpers — established precedent). This preserves every test
name, timestamp, intent and assertion (plan Step 10 "change NOTHING else").

#### F1.a — Create `src/app/app_state_transition_tests.rs`

Move **verbatim** the four tests currently at `src/app/app_state_tests.rs` lines
119–207:

- `apply_pause_moves_a_running_timer_to_paused`
- `apply_resume_returns_a_paused_timer_to_running`
- `apply_stop_moves_a_running_timer_to_stopped`
- `apply_an_invalid_transition_is_rejected`

New file contents:

```rust
//! `AppState` lifecycle-transition tests (separate file: `app_state_tests.rs` is at its
//! 200-line limit; compiled via `#[path]` from app_state.rs).

use rusqlite::Connection;

use super::*;
use crate::domain::{OffsetSegments, TimerAction};
use crate::persistence::TimerTransition;

fn in_memory_repository() -> TimerRepository {
    TimerRepository::new(Connection::open_in_memory().unwrap()).unwrap()
}

fn sources(repository: TimerRepository) -> AppStateSources {
    AppStateSources {
        repository,
        machine_timezone: "Europe/Lisbon".to_string(),
        database_path: PathBuf::from("unused.sqlite3"),
    }
}

fn zero_segments() -> OffsetSegments {
    OffsetSegments {
        hours: 0,
        minutes: 0,
        seconds: 0,
    }
}

#[test]
fn apply_pause_moves_a_running_timer_to_paused() {
    // …body moved verbatim from app_state_tests.rs lines 120–135…
}

#[test]
fn apply_resume_returns_a_paused_timer_to_running() {
    // …body moved verbatim from app_state_tests.rs lines 138–160…
}

#[test]
fn apply_stop_moves_a_running_timer_to_stopped() {
    // …body moved verbatim from app_state_tests.rs lines 163–178…
}

#[test]
fn apply_an_invalid_transition_is_rejected() {
    // …body moved verbatim from app_state_tests.rs lines 181–207…
}
```

(`PathBuf` is available through `use super::*`, exactly as in
`app_state_ticking_tests.rs` / `app_state_ordering_tests.rs`.)

Estimated size after move: ~122 lines — well under 200.

#### F1.b — Trim `src/app/app_state_tests.rs`

1. Delete the four moved tests (current lines 119–207), leaving the file ending cleanly
   after `create_timer_rejects_an_empty_machine_timezone` (current line 117). Resulting
   file ≈ 117 lines.
2. Remove imports that become unused after the move (the four apply tests were the only
   `TimerAction` / `TimerTransition` users):
   - Domain import: drop `TimerAction` →
     `use crate::domain::{DomainError, InitialOffset, OffsetSegments, Timer, TimerStartRequest, TimerState, UnixSeconds};`
   - Persistence import: drop `TimerTransition` →
     `use crate::persistence::TimerUpdateError;`

(The reviewer confirmed `Timer`, `TimerState`, `DomainError`, `TimerUpdateError`,
`OffsetSegments`, `InitialOffset`, `UnixSeconds` remain used by the remaining tests.)

#### F1.c — Declare the new test module in `src/app/app_state.rs`

Add after the ordering-tests declaration (after the `mod ordering_tests;` block, before or
after `mod backdating_tests;`):

```rust
#[cfg(test)]
#[path = "app_state_transition_tests.rs"]
mod transition_tests;
```

#### F1.d — Verify

1. `alpine-vm_vm_status` → `running | sshReachable: true`.
2. Run
   `docker compose -f /multi-time-counter/docker-compose.yml run --rm rust sh scripts/dev-checks.sh`
   (timeout ≥ 600000 ms).
3. Expected: exit **0**, `ALL CHECKS PASSED`, `fmt-check`/`check`/`test`/`clippy` all
   `PASS`. **Test count must be unchanged** (≈172): the four tests are moved, not added or
   removed.
4. Commit per workflow (no push). Prefer amending the local, unpushed `f9c55f4`, or a
   single small follow-up commit — caller/workflow decides; do **not** push.

---

## 3. Adjudication of implementer-reported deviations

### D-A — `window_sizing_tests.rs` single-card height `320.0 → 360.0`: **CORRECT (no fix)**

Formula (spec R7 / plan Step 2b): `height = WINDOW_FIXED_HEIGHT(144) +
INITIAL_TIME_INPUT_HEIGHT_ESTIMATE(32) + INITIAL_TIME_ACTION_SPACING(8) +
list_height(count)`, then `max(height, MIN_WINDOW_HEIGHT=320)`.

- `count = 1` → `list_height(1) = 176` → `144 + 32 + 8 + 176 = 360` → `max(360, 320) = 360`.

So `content_size(1, 0, None) == (560.0, 360.0)`. The implementation plan's Step 2b table
row said "unchanged (360 → floor 320)", which is arithmetically self-contradictory
(`360 > 320`, so the floor is a no-op). The implementer's `360.0` is the **only** value
consistent with the code formula; keeping `320.0` would make the test fail. **Accepted.**

All other updated numbers were re-derived and match: `(2,0)→548`, `(1,3)→736`,
`(2,5)→1112`, `(100,0,None).1→18972`; `(0,0,None)→320`, `(100,0,Some(800,900))→900`,
`(0,0,Some(400,300))→(400,300)` unchanged. Width row unchanged.

### D-B — `app_state_tests.rs` grew to 207 lines: **real violation; fixed by F1**

The growth (import wrap +1, `zero_segments()` helper +8, six call-site reflows) is the
mechanical Step 10 work. It pushed the file over the hard 200-line ceiling. F1 resolves it
while keeping every test intact. (Plan Step 9 already anticipated per-file `#[path]` splits
for line-budget reasons; this is the same remedy applied to the existing file.)

---

## 4. Non-blocking observations (no fix required)

1. **Stale test name** — `single_card_exactly_meets_the_height_floor` now asserts `360.0`
   (no longer the floor). The plan explicitly restricted Step 2b to numeric expectations
   ("change ONLY these numeric expectations") and Step 10 to "names… untouched", so leaving
   the name follows the plan. Optional future rename only; **do not** change now (would
   deviate from the plan).
2. **`max-arguments` exceptions are plan-sanctioned** — `create_timer(now, initial_segments)`
   (spec R4) and the `InitialTimeInput` / `SegmentEdit` parameter objects (spec R7) are
   approved exceptions; `show_new_timer_button(&mut self, ui, enabled)` counts 2 explicit
   params besides `self`. No violation.
3. **`SegmentEdit` defined inline** (not in a new file as the max-args rule's "when
   possible" suggests) — matches the plan's Step 4 code and keeps a single-consumer private
   helper local. Acceptable under the plan.
4. **Redundant field comment** `// private per spec R1` in `initial_time_draft.rs` — copied
   verbatim from the plan; references the spec rather than the code. Cosmetic; leave as
   authored.
5. **`drain_actions` arm wrapped in a block** (`CreateTimer { … } => { self.create_timer_with(…)
   }`) adds one visual nesting level to that arm. This is the plan's Step 7d code; the
   `for → match → if` skeleton is pre-existing. No new structural-depth concern.

---

## 5. Rules-compliance summary (per file)

| File | Result |
|---|---|
| `src/app/app_state.rs` (143) | OK — egui-free, `create_timer` two explicit args (spec R4 exception), single-section `?` chain, `#[path]` decls appended |
| `src/app/app_state_tests.rs` (207) | **VIOLATION — max-lines-per-file (207 > 200)** → fixed by F1 |
| `src/app/app_state_ticking_tests.rs` (90) | OK |
| `src/app/app_state_ordering_tests.rs` (130) | OK |
| `src/app/app_state_backdating_tests.rs` (109) | OK — 3 tests, matches plan Step 9 |
| `src/app/initial_time_draft.rs` (137) | OK — egui-free, private field, 12 inline tests, private module |
| `src/app/initial_time_input.rs` (89) | OK — thin renderer, private constants, `SegmentEdit` param object, no buttons/DB, `labelled_by` present |
| `src/app/mod.rs` (28) | OK — both modules private, not re-exported (V55) |
| `src/app/style.rs` (78) | OK — exactly two new constants after `WINDOW_FIXED_HEIGHT` (R7) |
| `src/app/window_sizing.rs` (58) | OK — +40 pt before floor/cap, width/order unchanged |
| `src/app/window_sizing_tests.rs` (45) | OK — see D-A |
| `src/app/tabs.rs` (142) | OK — input→space→button outside `ScrollArea`, `mark_creation_used` before queue, copy-at-click, one gate → 4 `add_enabled` sites (V36/V40/V46) |
| `src/app/tempus_deck_app.rs` (141) | OK — draft owned/reset only on `Ok`, one `now_unix()` per drained action, single repaint site untouched (V44/V45/V47) |

Other rules checked: `max-lines-per-method` ≤ 50 (all pass), `max-depth` ≤ 2 (pass; `show`
closure depth 2), `max-arguments` (pass per exceptions above), `no-commented-code` (none),
`prefer-private-members` (draft field private; `pub` only where sibling construction
requires it, matching `TimerCard`), `single-section-boolean-conditions` (`outcome.is_ok()`,
`response.clicked()`, `outcome.is_err()`, `has_running_timers()` — all single), boundary
rules (no egui in `app_state.rs`/`initial_time_draft.rs`; no DB reads in renderers; domain
untouched).

## 6. Scope / correctness confirmation

- `git show f9c55f4 --stat` touches exactly the 13 files listed in plan Step 12; **no**
  changes to `src/domain`, `src/persistence`, `src/time`, `src/main.rs`, `src/lib.rs`,
  `src/app/timer_card.rs`, `src/app/clock.rs`, `src/app/data_dir.rs`,
  `src/app/boot_error.rs`, `src/app/debounce.rs`, `Cargo.toml`, `Cargo.lock` (verified
  empty diff over those paths). **V55 satisfied.**
- Backdating semantics confirmed against domain: `InitialOffset::from_segments` validates
  MM/SS `< 60` and sums via checked ops; `Timer::start` sets `started_at = now − offset`
  and stamps the sole `Started` event with `started_at`; persistence column value is
  `created_at − started_at = offset`. Backdating test arithmetic
  (`now=1_700_000_000`, `01:02:03=3_723`, `started_at=1_699_996_277`, elapsed `3_723`)
  is correct.
- Draft reset only on successful create/save/reload (`if outcome.is_ok()`); errors leave
  the draft intact and defer to the existing defensive reload. Preserved across tab
  switches (owned by shell, passed every frame).
- `Debug`/`PartialEq`/`From<DomainError>` assumptions in the new tests all hold.

## 7. Docs touchpoint for step 4.4 (docs-specialist; not written here)

In addition to the plan §7 list (`initial_time_draft.rs`, `initial_time_input.rs`,
`app_state_backdating_tests.rs`), add to `.agent/project-structure.md` under `app/`:

- `app_state_transition_tests.rs` — `apply`/invalid-transition tests for `AppState`
  (compiled via `#[path]` from app_state.rs).

This new file is introduced by F1 and is not in the original plan §7 enumeration.
