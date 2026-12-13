# Simplification Plan — Wave 3 Task 1: Initial Time (Backdating) Input (Cycle A, sub-step 4.3)

> **Caller context:** review of implementation commit `f9c55f4`
> (`feat(app): add initial-time (backdating) input for new timers`) against
> `.kilo/plans/20261213-wave3-task1-backdating.md`. TODO source:
> `.agent/todos/20261209/20261209-todo-5-wave3-timer-lifecycle-ui.md`, Task 1.
> Implementer: **JUNIOR under 50% restriction** — every edit below is fully
> specified; do not redesign, do not deviate, do not touch anything not listed.
> **Simplification only: zero behavior change, zero architecture change.**
> The plan's structural decisions (module split, action payload, gate wiring)
> are fixed and NOT simplified here.

---

## 1. Audit Result (what was reviewed)

All thirteen files touched by `f9c55f4` were read and checked against
`max-lines-per-file`, `max-lines-per-method`, `max-depth`,
`max-arguments-per-method`, `no-commented-code`, `self-documenting-code`.

| File | Lines | Verdict |
|---|---|---|
| `src/app/initial_time_draft.rs` | 137 | OK. All items used (`segments`←tabs, `segments_mut`←input renderer, `reset`←shell, parse/format←renderer). No dead code, no long methods, depth ≤ 2. |
| `src/app/initial_time_input.rs` | 89 | OK. Matches pinned plan code; constants named; `SegmentEdit` param-object honors max-args. No tests (per conventions §8 of the plan). |
| `src/app/tabs.rs` | 142 | OK. Order heading → input → spacing → button → ScrollArea intact. |
| `src/app/tempus_deck_app.rs` | 141 | OK. `create_timer_with` is a 5-line body; reset-on-Ok-only preserved. |
| `src/app/app_state.rs` | 143 | OK. `create_timer` body 12 lines. |
| `src/app/style.rs` | 78 | OK. Exactly the two pinned constants added. |
| `src/app/window_sizing.rs` | 58 | OK. |
| `src/app/app_state_backdating_tests.rs` | 109 | **VIOLATION (dead code):** `fn zero_segments()` (lines 23–29) is defined but never called in the file — the three tests build `OffsetSegments` literals directly. Missed by the gate because `cargo clippy --locked` (dev-checks.sh line 45) does not pass `--all-targets`, so cfg(test) code is not clippy-linted. |
| `src/app/app_state_tests.rs` | **207** | **VIOLATION (200-line hard cap).** The only src file > 200 (verified by tree-wide count). |
| `src/app/app_state_ticking_tests.rs` | 90 | Stale doc comment: says "app_state_tests.rs is at its 200-line limit" (will be false after this fix). |
| `src/app/app_state_ordering_tests.rs` | 130 | Same stale doc comment. |
| `src/app/mod.rs` | 28 | OK (private mods, no re-export — V55 intact). |
| `src/app/window_sizing_tests.rs` | — | OK, numbers only. |

Cross-file duplication found: `in_memory_repository()`, `sources()`, and
`zero_segments()` are copy-pasted verbatim into FOUR `#[path]` test files under
`app_state.rs` (plus a fifth, scope-restricted copy of `zero_segments()` in
`initial_time_draft.rs` inline tests — see §4 keep-list). This is the concrete
fix target mandated by the caller for the 207-line violation.

---

## 2. Required Fix — shared `#[path]` test helpers (touches 6 files)

Create ONE shared fixture module declared from `app_state.rs` (mirrors the
established `#[path]` convention), import it in the four test files, and delete
their local copies. Expected line deltas:

| File | Before | After |
|---|---|---|
| `src/app/app_state_tests.rs` | 207 | ≈185 |
| `src/app/app_state_ticking_tests.rs` | 90 | ≈69 |
| `src/app/app_state_ordering_tests.rs` | 130 | ≈109 |
| `src/app/app_state_backdating_tests.rs` | 109 | ≈88 |
| `src/app/app_state.rs` | 143 | ≈147 |
| `src/app/app_state_test_helpers.rs` | (new) | ≈27 |

No `#[test]` is added, removed, or renamed — the suite count stays ≈172.

### Step S1 — NEW file `src/app/app_state_test_helpers.rs` (exact content)

```rust
//! Shared in-memory fixtures for the `AppState` test modules compiled via
//! `#[path]` from `app_state.rs`.

use rusqlite::Connection;

use super::*;

pub(super) fn zero_segments() -> OffsetSegments {
    OffsetSegments {
        hours: 0,
        minutes: 0,
        seconds: 0,
    }
}

pub(super) fn in_memory_repository() -> TimerRepository {
    TimerRepository::new(Connection::open_in_memory().unwrap()).unwrap()
}

pub(super) fn sources(repository: TimerRepository) -> AppStateSources {
    AppStateSources {
        repository,
        machine_timezone: "Europe/Lisbon".to_string(),
        database_path: PathBuf::from("unused.sqlite3"),
    }
}
```

Notes (do not "improve"): `use super::*;` reaches `OffsetSegments`,
`TimerRepository`, `AppStateSources` and `PathBuf` through `app_state.rs`'s
own imports (child-module visibility). `pub(super)` = visible to `app_state`
and its four test children; the module stays private (prefer-private-members).

### Step S2 — `src/app/app_state.rs`: append the declaration

At the very bottom, after the existing `mod backdating_tests;` block, add:

```rust

#[cfg(test)]
#[path = "app_state_test_helpers.rs"]
mod test_helpers;
```

Nothing else in the file changes.

### Step S3 — `src/app/app_state_tests.rs` (207 → ≈185)

Apply, in this order (line numbers refer to the CURRENT file at `f9c55f4`):

1. Delete lines 5–6 (`use rusqlite::Connection;` and its following blank line).
2. After line 7 (`use super::*;`) insert:
   ```rust
   use super::test_helpers::{in_memory_repository, sources, zero_segments};
   ```
3. Replace lines 8–11 (the `crate::domain` import) with exactly:
   ```rust
   use crate::domain::{
       DomainError, InitialOffset, Timer, TimerAction, TimerStartRequest, TimerState, UnixSeconds,
   };
   ```
   (`OffsetSegments` drops out — nothing else in this file uses it.)
4. Delete lines 24–43: the three local helper fns `zero_segments`,
   `in_memory_repository`, `sources` plus their trailing blank separators.
   `fn start_request()` (lines 14–22) STAYS — it is unique to this file.
   After deletion the blank line that was line 23 sits directly before the
   first `#[test]` at former line 44.

Do not touch any test body or assertion.

### Step S4 — `src/app/app_state_ticking_tests.rs` (90 → ≈69)

1. Replace lines 1–2 (module doc) with:
   ```rust
   //! Repaint-predicate tests for `AppState::has_running_timers` (compiled via
   //! `#[path]` from `app_state.rs`).
   ```
2. Delete lines 4–5 (`use rusqlite::Connection;` + following blank).
3. After `use super::*;` insert:
   ```rust
   use super::test_helpers::{in_memory_repository, sources, zero_segments};
   ```
4. Replace `use crate::domain::{OffsetSegments, TimerAction};` with
   `use crate::domain::TimerAction;`.
5. Delete lines 10–29 (the three local helper fns + blank separators).

### Step S5 — `src/app/app_state_ordering_tests.rs` (130 → ≈109)

1. Replace lines 1–2 (module doc) with:
   ```rust
   //! `AppState` merged-list ordering tests (compiled via `#[path]` from
   //! `app_state.rs`).
   ```
2. Delete lines 4–5 (`use rusqlite::Connection;` + following blank).
3. After `use super::*;` insert:
   ```rust
   use super::test_helpers::{in_memory_repository, sources, zero_segments};
   ```
4. Replace `use crate::domain::{OffsetSegments, TimerAction};` with
   `use crate::domain::TimerAction;`.
5. Delete lines 10–29 (the three local helper fns + blank separators).
   `active_ids`, `three_timer_state`, `pause`, `resume`, `stop` (former lines
   30+) STAY — they are file-specific.

### Step S6 — `src/app/app_state_backdating_tests.rs` (109 → ≈88)

1. Delete lines 3–4 (`use rusqlite::Connection;` + following blank).
2. After `use super::*;` (former line 5) insert:
   ```rust
   use super::test_helpers::{in_memory_repository, sources};
   ```
   **No `zero_segments` import** — it was dead here (that is the §1 finding).
3. Delete lines 11–30 (`in_memory_repository`, `sources`, and the unused
   `zero_segments` fns + blank separators). The blank former line 10 remains
   before the first `#[test]`.
4. Keep the multi-line `crate::domain` import UNCHANGED (`OffsetSegments`,
   `elapsed_seconds`, `DomainError`, `EventKind`, `OffsetSegment`,
   `TimerState`, `UnixSeconds` are all still used by the test bodies).
   No test body changes.

---

## 3. Gate (implementer-run, container; required before commit)

1. `alpine-vm` MCP `vm_status` first (expect running / sshReachable).
2. `docker compose -f /multi-time-counter/docker-compose.yml run --rm rust sh scripts/dev-checks.sh`
   (timeout ≥ 600000 ms).
3. Expected: exit **0**, four `PASS` lines + `ALL CHECKS PASSED`, same ≈172
   tests, none lost. If `fmt-check` fails: run
   `docker compose -f /multi-time-counter/docker-compose.yml run --rm rust cargo fmt`
   then re-run the gate. Import-line placement above follows the existing
   accepted group style; a `cargo fmt` pass settles any residual drift.
4. Spot-check after S3–S6: `rg "fn zero_segments|fn in_memory_repository|fn sources" src/app`
   must show the definitions ONLY in `app_state_test_helpers.rs` and the inline
   `initial_time_draft.rs` tests module.

## 4. Explicitly NOT changed (rejected or deferred)

- `initial_time_input.rs` triple `render_segment` repetition → keep: pinned by
  the plan, interleaved colon labels make a loop less readable, not more.
- `initial_time_draft.rs` inline-test `zero_segments()` (lines 55–61) → keep:
  the module is a sibling of `app_state` and cannot reach its private test
  helper; removing it would invent an export surface (V55 risk).
- `// private per spec R1` comment, module docs in `style.rs`/`window_sizing.rs`
  → keep: terse traceability notes, not commented-out code.
- Production code (`tabs.rs`, `tempus_deck_app.rs`, `app_state.rs` bodies,
  `style.rs`, `window_sizing.rs`, renderer modules) → compliant, no change.

### Future TODO items (do NOT implement in this step; caller to schedule)

1. **Domain `Default` for `OffsetSegments`:** adding `#[derive(Default)]` in
   `src/domain/initial_offset.rs` would let every `zero_segments()` copy
   (including the `initial_time_draft.rs` inline one) collapse to
   `OffsetSegments::default()` and let `InitialTimeDraft` derive `Default`.
   Out of scope here — `src/domain/*` is guarded by the Task 1 plan §2.
2. **Gate hardening:** `dev-checks.sh` clippy lacks `--all-targets`, which is
   how the §1 dead code survived the green gate. Adding `--all-targets` is a
   harness change the Task 1 plan forbids touching; propose for a later wave.
3. **Docs (4.4, docs-specialist):** add a `app_state_test_helpers.rs` one-liner
   to `.agent/project-structure.md`; the original plan §5 "files touched" list
   is superseded for the simplify commit, which adds this one new test file.

## 5. Commit (implementer, after green gate)

Stage exactly: `src/app/app_state.rs`, `src/app/app_state_tests.rs`,
`src/app/app_state_ticking_tests.rs`, `src/app/app_state_ordering_tests.rs`,
`src/app/app_state_backdating_tests.rs`, `src/app/app_state_test_helpers.rs`.
Single commit, message:

```
refactor(app): share AppState test fixtures, fix app_state_tests 200-line overrun
```

No push. No other files (gitignore check per repo rule before staging).
