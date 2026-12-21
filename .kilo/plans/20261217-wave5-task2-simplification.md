# Task 2 4.3 — Code Simplification Plan (Layout Orientation, commits `9abdec9` + `13fcb92`)

- **Workflow step:** 4.3 (simplification review → plan only; caller assigns execution)
- **Date:** 2026-12-20
- **Inputs reviewed:** `git show 9abdec9 13fcb92`, current `src/` state, TODO Task 2,
  spec `.kilo/plans/20261217-wave5-task2-orientation-frontend-spec.md`,
  plan `.kilo/plans/20261217-wave5-task2-orientation-implementation.md` (incl. §8 `info_sync` contingency),
  caller-approved success-arm amendment
- **Executor:** junior implementer, 50% restriction — apply EXACTLY the two edits below; no judgment calls, no other files
- **Verdict:** the implementation already mirrors the pinned plan; only 2 trivial, behavior-preserving cleanups are warranted. Nothing here is medium/big; no new TODO needed.

## Baseline confirmation (why the review found so little)

- All Task 2 touched files are within caps: `action_drain.rs` 173, `tempus_deck_app.rs` 193,
  `tempus_deck_app/window.rs` 109, `tabs.rs` 150, `tabs/card_lists.rs` 105, `settings_tab.rs` 152,
  `action_drain/settings.rs` 65, `settings_tests.rs` 134, `settings_test_helpers.rs` 82,
  `orientation_switch_tests.rs` 137, `action_drain/info_sync.rs` 38 (all ≤ 200 lines; bodies ≤ 50).
- Step-6 static invariants hold: `fit_window_to_content` = definition + boot fallback + one
  `apply_orientation_switch` call; `request_repaint` = exactly two shell sites; no hardcoded
  `WindowOrientation::Vertical` boot init; `info_sync.rs` extraction is the pre-authorized §8 fallback.
- `orientation_switch` appears ONLY at: field decl, success arm, 30 `None` literal inits
  (26 pre-existing sites + 4 new tests), the `drain_actions` capture, `apply_orientation_switch`,
  test asserts, and the `#[path]` module decls.
- `StoredTimer` imports added to `action_drain_exit_tests.rs` / `action_drain_pause_all_tests.rs`
  are required after the `info_sync` extraction (glob visibility lost) and ARE used
  (`StoredTimer::id` map calls). Keep.

## Step S1 — remove dead test imports (`src/app/action_drain/settings_tests.rs`)

`rate_snapshot` and `rated_state` were moved verbatim to `settings_test_helpers.rs`; the three
remaining tests in `settings_tests.rs` never call them (only occurrence in the file is the import).
They survived the green gate because `dev-checks.sh` clippy runs the lib target only (no
`--all-targets`) — plan §1 records that known gap.

Exact edit at lines 13–15 — replace:

```rust
use super::settings_test_helpers::{
    all_updates, assert_update_applied, failing_settings_state, rate_snapshot, rated_state,
};
```

with (single line, ≤ 100 columns, rustfmt-stable):

```rust
use super::settings_test_helpers::{all_updates, assert_update_applied, failing_settings_state};
```

No other change in the file; no test body or assertion is touched. Note: this deviates from the
plan §4 Step 2.3 pinned import list — the plan itself listed both names unused there; caller
approval of this plan covers the deviation.

## Step S2 — restore import/mod grouping in `src/app/action_drain.rs`

Commit `9abdec9` appended `use super::window_sizing::WindowOrientation;` as a detached group after
the `crate::` block and separated `mod info_sync;` / `mod settings;` with blank lines, breaking the
file's existing grouping convention (sorted `super::` block, then `crate::` block, then `mod` block).

Exact edit — replace lines 17–24:

```rust
use crate::domain::{OffsetSegments, TimerAction};
use crate::persistence::{TimerDetailsUpdate, TimerTransition};

use super::window_sizing::WindowOrientation;

mod info_sync;

mod settings;
```

with:

```rust
use super::window_sizing::WindowOrientation;
use crate::domain::{OffsetSegments, TimerAction};
use crate::persistence::{TimerDetailsUpdate, TimerTransition};

mod info_sync;
mod settings;
```

i.e. move the `WindowOrientation` import to directly after `use super::tabs::TabAction;` (keeps the
`super::` block alphabetical) and delete the blank lines between the two `mod` declarations.
Nothing else in the file changes.

## Execution rules

- Apply S1 and S2 as two edits in one commit; message: `chore(wave5): drop dead rate-test imports and tidy drain module grouping`.
- Files: `src/app/action_drain/settings_tests.rs`, `src/app/action_drain.rs` only.
- After editing: run `alpine-vm_vm_status`, then the standard gate exactly once
  (`docker compose -f /multi-time-counter/docker-compose.yml run --rm rust sh scripts/dev-checks.sh`);
  required exit code 0 + `ALL CHECKS PASSED`. fmt-only recovery loop per plan Step 8.
- Never stage `logs/`, `dist/`, or `.kilo/plans/*`.

## Candidates considered and REJECTED (do not implement)

1. **Builder/`Default` for the `orientation_switch: None` literal sites** — `ActionDrain` holds
   `&'a mut` borrows, so `Default` is un-derivable; the 30 sites are plan-pinned construction-site
   policy and the Task 1 field precedent. Not worth it; not trivially safe.
2. **Consolidating the six `row.vertical(...)` columns in `settings_tab.rs::show_horizontal_columns`**
   behind an enum-dispatch helper — a helper would nest closure → match → calls (depth 3), violating
   the max-depth rule the pinned flat structure exists to satisfy; the duplication is 6×2 lines and
   the bodies are plan-pinned "EXACTLY" (spec §7: DT2-1 structure is a spec decision).
3. **Simplifying the success-arm guard `if orientation_update.is_some() { self.orientation_switch = orientation_update; }`**
   (e.g. unconditional assign, or `orientation_update.or(self.orientation_switch)`) — the unconditional
   assign breaks the T4 queue-order semantics (a later successful non-orientation update would reset
   the report to `None`); `.or()` is equivalent but less direct. The guard IS the caller-approved
   amendment; keep verbatim.
4. **Flattening the scoped block in `tempus_deck_app.rs::drain_actions`** — NLL would likely allow a
   sequential form, but the block is plan-pinned ("REQUIRED"), documents the borrow boundary, and a
   borrow-check failure would cost the junior implementer a STOP cycle for 3 lines.
5. **De-duplicating the four drain fixtures in `orientation_switch_tests.rs`** — bodies are plan-pinned;
   no function can construct `ActionDrain` over caller-owned locals without 6-param helpers (max-args
   violation) or macros (repo has none).
6. **Visibility trims** (`apply_orientation_switch` `pub(super)`, `info_sync` methods `pub(super)`,
   `TabView/SettingsTabView.orientation` `pub`) — each is the minimum that compiles for its pinned
   call site; all existing param-object fields are `pub`. No over-public members found.
7. **Removing the `is_none` early-return in `render_horizontal_error_column`** (double-checks what
   `render_error_row_if_present` also checks) — the outer check suppresses an empty 520 px column when
   there is no error (DT2-1 "only when Some"); both checks carry distinct meaning.

## Traceability

- No R1–R12 behavior changes: S1 touches only an unused import in a test file; S2 is import/`mod`
  ordering. No spec (V-rows) evidence is invalidated; OP-T2 items unaffected.
- Rule links: self-documenting, no-dead-code, private-members (confirmed compliant), max-lines
  (confirmed), single-section-conditions (guard in settings.rs is single-section).
