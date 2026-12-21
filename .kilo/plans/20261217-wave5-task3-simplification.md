# Wave 5 Task 3 — Simplification Plan (Step 4.3) — [CRITICAL]

- **Workflow step:** Task 3, step 4.3 code simplification review; this document is the only artifact it produces (no `src/` edit, no gate run, no commit by the simplifier)
- **Date:** 2026-12-21
- **Branch:** `feat/wave5-settings-hourly-rate` (version `0.4.0`)
- **Reviewed commits:** `19faeec` (A), `555524e` (B) — working tree identical to `555524e` for `src/`
- **Authority:** TODO Task 3; spec `20261217-wave5-task3-hourly-rate-frontend-spec.md` (R1–R17); plan `20261217-wave5-task3-hourly-rate-implementation.md` (D1–D4 pinned); `.kilo/rules/*`
- **Executor:** implementer (junior, under 50% restriction — apply only the pinned edits below, in order; no judgment calls, no scope widening)

## 0. Coordination with the pending review-fix plan (mandatory reading)

`.kilo/plans/20261217-wave5-task3-review-fixes.md` (untracked, NOT yet applied — HEAD still shows both its findings) already pins, in full:

1. Finding 1 — the mode-gate correctness bug (`resolved_rate_for_mode` + `tabs.rs` call-site change + one new test). NOT a simplification; excluded here.
2. Finding 2 — the `action_drain.rs` 201-line cap breach, fixed by removing the `#[cfg(test)] use crate::domain::OffsetSegments;` hack (−3 lines) and adding explicit imports in the two child test files that needed them.

**Order of execution: apply the review-fix plan FIRST (its own commit), then this plan's Steps 1–2.** All anchors below are content-based, so either order compiles; the expected counts assume review-fix already landed. This plan deliberately does NOT re-touch any line owned by the review-fix plan.

## 1. Findings

| # | Severity | Finding | Rule |
|---|---|---|---|
| S1 | MINOR | The five-deep cached-default-amount chain `self.app_state.settings().hourly_rate_defaults().rate().amount()` is duplicated verbatim (7-line wrapped form) in `action_drain.rs::reset_creation_drafts_after_success` and `action_drain/settings.rs::handle_settings_success` | no-duplication; self-documenting; R9/R11 read side |
| S2 | MINOR | `card_rate_row_tests.rs::rated_timer` hand-rolls the zero `OffsetSegments` literal although the shared `app_state::test_helpers::zero_segments()` fixture exists and R16 mandates fixture reuse | R16 "fixtures reuse … where possible"; no-duplication |

S1 additionally buys cap headroom on the file that just breached it: `action_drain.rs` 198 → 192 after the review-fix commit.

## 2. Step 1 — S1: shared cached-default-amount helper on `ActionDrain`

All three edits are content-anchored; keep statement order everywhere (the amount read must stay BEFORE `reconcile_defaults` / `reset` calls — identical evaluation order as today ⇒ behavior-preserving).

### 2.1 `src/app/action_drain/settings.rs` — add the helper

Inside the existing `impl ActionDrain<'_>` block, immediately AFTER the `handle_settings_failure` method (before the block's closing `}`), insert exactly:

```rust
    /// The current cached default hourly-rate amount. Shared by the
    /// defaults-save reconcile arm and the post-create draft reset (R9/R11).
    pub(super) fn cached_default_rate_amount(&self) -> f64 {
        self.app_state.settings().hourly_rate_defaults().rate().amount()
    }
```

Visibility rationale: `pub(super)` = visible inside `action_drain` and its children only — no public API growth (prefer-private-members). Child-module `impl` blocks on `ActionDrain` are the established pattern (`settings.rs`, `info_sync.rs`); the parent can call a `pub(super)` method defined in a child impl block.

### 2.2 `src/app/action_drain/settings.rs` — use it in `handle_settings_success`

Replace:

```rust
            let default_rate_amount = self
                .app_state
                .settings()
                .hourly_rate_defaults()
                .rate()
                .amount();
```

with:

```rust
            let default_rate_amount = self.cached_default_rate_amount();
```

Nothing else in the file changes (line `self.settings_session.reconcile_defaults(...)` and `reconcile_rate(...)` keep their exact current order).

File count: 72 → 71 lines.

### 2.3 `src/app/action_drain.rs` — use it in `reset_creation_drafts_after_success`

Replace:

```rust
        let default_rate_amount = self
            .app_state
            .settings()
            .hourly_rate_defaults()
            .rate()
            .amount();
```

with:

```rust
        let default_rate_amount = self.cached_default_rate_amount();
```

No import changes are required (same-type method call). File count: 198 → 192 (or 201 → 195 if this step were ever applied before the review-fix commit).

## 3. Step 2 — S2: reuse `zero_segments()` in `card_rate_row_tests.rs`

### 3.1 Import block

Replace:

```rust
use super::super::info_window_state::counted_cost;
use super::{rate_row_of, rate_row_text};
use crate::domain::{
    DomainError, InitialOffset, OffsetSegments, Timer, TimerStartRequest, UnixSeconds,
};
```

with:

```rust
use super::super::app_state::test_helpers;
use super::super::info_window_state::counted_cost;
use super::{rate_row_of, rate_row_text};
use crate::domain::{DomainError, InitialOffset, Timer, TimerStartRequest, UnixSeconds};
```

(The fourth line now fits one row without `OffsetSegments`, so rustfmt keeps it folded — fmt-stable.)

### 3.2 `rated_timer` fixture body

Replace:

```rust
    let initial_offset = InitialOffset::from_segments(OffsetSegments {
        hours: 0,
        minutes: 0,
        seconds: 0,
    })
    .unwrap();
```

with:

```rust
    let initial_offset = InitialOffset::from_segments(test_helpers::zero_segments()).unwrap();
```

Path legality (verified): `app_state.rs:168–170` declares `#[cfg(test)] #[path = "app_state_test_helpers.rs"] pub(super) mod test_helpers;` ⇒ visible from every `app` descendant in test builds; `zero_segments` is `pub(crate)` and returns exactly `OffsetSegments { hours: 0, minutes: 0, seconds: 0 }` (byte-identical input ⇒ all six assertions unchanged in value). `action_drain_creation_tests.rs:7` already imports from the same module — precedent.

File count: 77 → 70 lines.

## 4. Considered and REJECTED (do not act on these)

| Candidate | Why rejected |
|---|---|
| Identity helper `creation_row_enabled(creation_enabled)` in `creation_rate_input.rs` | Spec R7 + plan Step 4 PIN both named disabled-state helpers by name; removal is a spec deviation, not a simplification |
| `#[cfg(test)]` domain-import block in `app_state.rs` (182 lines) | Accepted without action by review-fix plan §Reviewed-deviations 2; relocating it would churn 8 pre-existing test files = cross-cutting refactor |
| The 29 mechanical `ActionDrain { … }` fixture literals + `let mut rate_draft` bindings | Plan-pinned D4 ("mechanical, no shared constructor"); no file near the cap (max 180 in `settings_rate_tests.rs`); builder would violate the task instruction |
| Full 9-field drain literals duplicated across the NEW test files (`action_drain_creation_tests.rs` ×3, `settings_rate_tests.rs` ×2) | Matches the established repo fixture style (inline literals in every existing drain test); files well under cap; collapsing them changes test structure without measurable value |
| Double `self.app_state.settings()` read in `tabs.rs::show_creation_controls` | Plan Step 5 pins this exact code shape; the reads are cached-snapshot only; collapsing risks the borrow split for zero gain |
| `show_rate_row` (4 args) / `rate_row_text` (3 args) / `show_rate_row` param growth | Spec-pinned signature exception (plan Step 6 note); param objects pinned by spec §3.1 |
| Reverting `tempus_deck_app/views.rs` | Pre-authorized §6.1 contingency, already accepted by the review; parent at 172 lines with healthy margin |
| Info-window / debounce / style / domain / persistence diffs | Explicitly-unchanged file list (plan §3); zero diff confirmed by review evidence — nothing to simplify |

## 5. Implementation guardrails for the executor

- Files touched by this plan ONLY: `src/app/action_drain.rs`, `src/app/action_drain/settings.rs`, `src/app/card_rate_row_tests.rs`. Any other file appears necessary ⇒ STOP, return to caller.
- No assertion text, no test names, no behavior changes anywhere; Steps 1–2 are pure extract/dedupe.
- Caps after both steps (expected): `action_drain.rs` 192, `action_drain/settings.rs` 71, `card_rate_row_tests.rs` 70 — all ≤200; every body ≤50; depth ≤2; helper has 0 extra args.
- After the edits, verify: `rg -n "hourly_rate_defaults\(\)" src/app/action_drain.rs src/app/action_drain` ⇒ the `rate().amount()` chain exists ONLY inside `cached_default_rate_amount` (the `reconcile_defaults(...)` and `symbol()` reads stay as-is); `rg -n "OffsetSegments" src/app/card_rate_row_tests.rs` ⇒ no matches.
- Container gate (implementer step, not now): `alpine-vm_vm_status` first, then exactly `docker compose -f /multi-time-counter/docker-compose.yml run --rm rust sh scripts/dev-checks.sh`; exit 0 + `ALL CHECKS PASSED`; test count unchanged from the preceding state (388 if run after the review-fix commit — this plan adds zero tests and removes zero).
- Commit (only if the caller assigns it separately from the review-fix commit): read `.gitignore`, `git status`, stage ONLY the three files above, message `refactor(wave5): dedupe cached default-rate read and reuse zero-segments fixture`. Never stage `.kilo/plans/*.md`, `logs/`, or `dist/`. No amend, no push.

## 6. What this plan does NOT do

- Does not fix the mode-gate bug or the 201-line breach themselves (owned by `20261217-wave5-task3-review-fixes.md`).
- Does not modify the spec or implementation plan (planner-owned corrections noted in the review-fix plan stay there).
- Does not touch Task 4 scope, docs, TODO files, `domain/`, `persistence/`, `settings/`, `debounce.rs`, `style.rs`, or any info-window file.
