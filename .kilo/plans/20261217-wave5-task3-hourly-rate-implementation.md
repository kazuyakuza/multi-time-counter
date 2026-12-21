# Task 3 4.1b — Implementation Plan: Hourly Rate Mode (Per-Timer Behavior)

- **Workflow step:** Wave 5 Task 3, step 4.1b (implementation plan; step 4.2 executes it)
- **Date:** 2026-12-21
- **Executor:** implementer (junior, under 50% restriction — every structural, architectural and scope decision is already encoded here; if something cannot be built exactly as pinned, STOP and return to the planner, never decide locally)
- **Authority (read normatively, in order):**
  - `.agent/todos/20261209/20261209-todo-7-wave5-settings-hourly-rate.md` — **Task 3 only** ("Hourly rate mode (per-timer behavior)"); Task 4 is NOT in scope
  - `.kilo/plans/20261217-wave5-task3-hourly-rate-frontend-spec.md` (4.1a spec: R1–R17, V1–V18, OP-T3-1..5; §2.2 decisions D1–D4 closed by this plan)
  - `.agent/WORKFLOWS.md`, `.kilo/rules/*`
- **Branch/version:** `feat/wave5-settings-hourly-rate`, Cargo package **0.4.0** (no version change in this task)
- **PLAN-ONLY step boundary:** this document creates no `src/` files, runs no gate, and commits nothing. It is AUTO-APPROVED by the user. The implementer executes §4 (ordered work items) in step 4.2.

---

## 1. Verified baseline (state of the world at planning time)

Line counts verified by reading/counting every file in this planning session (the implementer MUST re-check with `wc -l` inside the container before coding — Step 0):

| File | Lines now | Planned delta | Projected |
|---|---|---|---|
| `src/app/app_state.rs` | 199 | −22 (creation body moves out) +1 (`mod creation;`) +4 (new test-mod decl) | ~182 |
| `src/app/app_state/creation.rs` | new | — | ~40 |
| `src/app/app_state_creation_tests.rs` | new | — | ~110 |
| `src/app/timer_creation.rs` | new | — | ~20 |
| `src/app/creation_rate_draft.rs` | new | — | ~55 |
| `src/app/creation_rate_draft_tests.rs` | new | — | ~115 |
| `src/app/creation_rate_input.rs` | new | — | ~80 |
| `src/app/card_rate_row.rs` | new | — | ~60 |
| `src/app/card_rate_row_tests.rs` | new | — | ~100 |
| `src/app/action_drain.rs` | 171 | +2 imports, +1 field, +~3 (match arm), +~12 (`drain_create` rewrite + reset helper), +4 (new test-mod decl) | ~193 |
| `src/app/action_drain/settings.rs` | 65 | +~4 (reconcile arm + amount copy) | ~69 |
| `src/app/action_drain/settings_rate_tests.rs` | 113 | +1 literal line, +~40 (2 new tests) | ~155 |
| `src/app/action_drain/settings_tests.rs` | 132 | +4 (literals) | ~136 |
| `src/app/action_drain/orientation_switch_tests.rs` | 137 | +4 (literals) | ~141 |
| `src/app/action_drain_creation_tests.rs` | new | — | ~110 |
| `src/app/action_drain_exit_tests.rs` | 110 | +2 (literals) | ~112 |
| `src/app/action_drain_history_tests.rs` | 142 | +4 (literals) | ~146 |
| `src/app/action_drain_repaint_tests.rs` | 108 | +3 (literals) +2 (`CreateTimer` args) | ~113 |
| `src/app/action_drain_repaint_extra_tests.rs` | 142 | +5 (literals) | ~147 |
| `src/app/action_drain_pause_all_tests.rs` | 157 | +4 (literals) | ~161 |
| `src/app/tempus_deck_app.rs` | 193 | +7 (import, field, seed binding, 2 literal fields, destructure, TabView field) | **200 (AT CAP)** |
| `src/app/tabs.rs` | 150 | +~12 (import, field, rate-row call block, payload resolution) | ~162 |
| `src/app/tabs/card_lists.rs` | 105 | +2 (state capture + param field) | ~107 |
| `src/app/timer_card.rs` | 190 | +3 (import, param field, one call) | ~193 |
| `src/app/mod.rs` | ~86 | +4 (mod decls; split A/B) + doc sentence | ~91 |

Other verified facts:

- `ActionDrain {` struct literals exist at **exactly 30 sites**: 1 production (`tempus_deck_app.rs:88`) + 29 test sites across **8 fixture files** — `action_drain_exit_tests.rs` (2), `action_drain_history_tests.rs` (4), `action_drain/orientation_switch_tests.rs` (4), `action_drain/settings_rate_tests.rs` (3), `action_drain_repaint_extra_tests.rs` (5), `action_drain_pause_all_tests.rs` (4), `action_drain/settings_tests.rs` (4), `action_drain_repaint_tests.rs` (3). Matches the spec's "~30 sites/8 fixture files" (D4).
- `TabAction::CreateTimer { initial_segments }` appears at exactly 3 sites: the `drain` match arm (`action_drain.rs:45`), the queue push (`tabs.rs:116`), and **two** test literals in `action_drain_repaint_tests.rs` (lines 35, 67).
- `AppState::create_timer` (`app_state.rs:120–137`) is the only production creation path; `hourly_rate: None` is hardcoded in the `TimerStartRequest` literal.
- `app_state.rs` already declares non-test children as plain `mod settings;` etc. (files under `src/app/app_state/`); `mod creation;` follows the same pattern.
- `HourlyRateDefaults` (`src/settings/hourly_rate_defaults.rs`) is `pub(crate)` with `symbol() -> &str` and `rate() -> HourlyRate`; reachable via `AppState::settings().hourly_rate_defaults()` (`app_state/settings.rs:11`, `pub(crate)`). `crate::app` descendants can use it directly.
- `counted_cost(timer: &Timer, now: UnixSeconds) -> Result<Option<f64>, DomainError>` is a free `pub fn` in `info_window_state.rs:183` (`Ok(None)` without a rate; `rate × counted_seconds/3600`; `elapsed_seconds` error propagates as `Err`).
- `Timer` (`src/domain/timer.rs`): `pub fn start(request: TimerStartRequest, now: UnixSeconds) -> Result<Timer, DomainError>` and `pub fn hourly_rate(&self) -> Option<HourlyRate>`; **no rate mutator exists** (only `rename`/`set_comment`/`apply_transition` mutate).
- `TimerCard {` is constructed at exactly ONE site (`tabs/card_lists.rs:74`) — the new `money_symbol` param has a single call-site update.
- `HourlyRate` (`src/domain/hourly_rate.rs:9`): `new(amount: f64) -> Result<HourlyRate, DomainError>` — rejects non-finite and negative; `amount() -> f64`.
- `style::TIMER_TIMESTAMP_TEXT_SIZE: f32 = 16.0` exists (`style.rs:40`); the card `timestamp_label` helper already applies it.
- `ActionDrain` fixture files import `crate::app` items via `use super::super::*;` glob (e.g. `settings_rate_tests.rs:10`) — `CreationRateDraft` becomes available through the existing globs in the files that have one; the others use explicit imports (rule pinned in Step 3.3).
- The Task 2 contingency extraction `action_drain/info_sync.rs` already exists (`mod info_sync;` at `action_drain.rs:21`) — `reload_on_error`/`synchronize_info_windows` are child-impl methods; the new `drain_create` calls them unchanged.
- Git state verified: branch `feat/wave5-settings-hourly-rate`; working tree has exactly ONE untracked file — `.kilo/plans/20261217-wave5-task3-hourly-rate-frontend-spec.md` (the 4.1a spec, committed at step 4.6, **NOT** staged by Task 3's commits; this plan file is likewise a 4.6 artifact).
- Gate: `scripts/dev-checks.sh` runs `cargo fmt --check`, `check --locked`, `test --locked`, `clippy --locked -- -D warnings`. MCP caveat: cargo stderr may be missing from captured VM output — the **exit code is authoritative**; logs under `logs/checks/` (gitignored). Expect ≥365 existing tests passing plus every new test.

---

## 2. D1–D4 — PINNED (mandatory 4.1b outputs)

The spec's recommended options are adopted; each was checked against the actual code for contradictions. None found.

### D1 — Money-symbol source: **recommended option adopted**

- Card and any display read the symbol from the **current cached** `app_state.settings().hourly_rate_defaults().symbol()` (D1 scope: the card row; the info window is D2). The stored per-timer value remains the **amount only**; the `currency_symbol` column stays the constant `NULL` it is inserted as today. No schema change, no insert/read change.
- Symbol changes (a later `HourlyRateDefaults` save) **never alter any stored amount** — the symbol is not persisted per timer and no code path writes `currency_symbol`. Task 1 already retains defaults while the mode is off, so rated timers always have a displayable symbol.
- Contradiction check: none — `INSERT_TIMER_SQL` already inserts `currency_symbol` as constant `NULL` and the rehydrated `Timer` carries only `Option<HourlyRate>`.

### D2 — Info-window symbol unification: **recommended option adopted (leave unchanged)**

- The info-window rows keep rendering the bare amount (`Hourly rate: 25.00 / hour`, `Cost: 12.50` / `Cost: unavailable`). **Zero** info-window code changes in Task 3 (verification-only for the 4.5a verifier). The rate/cost *presence semantics* are frozen: rows only when a rate exists, `Cost: unavailable` on `Err`. The optional unification may be a later wave; not planned here.

### D3 — Launch height estimate: **recommended option adopted (no constant change)**

- No change to `WINDOW_VERTICAL_CHROME` / `INITIAL_TIME_INPUT_HEIGHT_ESTIMATE` / any `window_sizing.rs` constant. The conditional creation rate row adds ≈32 px of Running-tab chrome **only while the mode is enabled**; the frozen estimates already being approximate, this is recorded as an **accepted estimate-drift risk** (~32 px when the mode is on, zero when off). Not tuned in Task 3. `window_sizing.rs` and its tests remain untouched.

### D4 — ActionDrain fixture adaptation: **recommended option adopted (mechanical, no shared constructor needed)**

- All **29 test literal sites across the 8 fixture files** (counts in §1) gain one mechanical field line: `creation_rate_draft: &mut rate_draft,` directly after their `initial_time_draft: ...` line, with a `let mut rate_draft = CreationRateDraft::new(0.0);` binding just above the literal. The production site (`tempus_deck_app.rs`) gains `creation_rate_draft: &mut self.creation_rate_draft,`.
- Rechecked counts (§1) show **no touched fixture file exceeds 200 lines** after the addition (max: `action_drain_pause_all_tests.rs` 157 → ~161) ⇒ **no shared fixture constructor is required**.
- Pre-authorized fallback ONLY: if a recheck in the container disproves a projection and a fixture file would exceed 200 lines, add ONE private helper `fn rate_drain_fixture(...) -> ActionDrain` in that file (or, for the two `action_drain/settings.rs` children, in the existing helpers child `settings_test_helpers.rs` as `pub(super) fn rate_drain_fixture(...)`) and use it only in the overflowing file. Anything beyond that: STOP.

---

## 3. Component contracts (spec §3 mapping)

| File | Task 3 responsibility |
|---|---|
| `src/app/timer_creation.rs` (new) | egui-free DTO `TimerCreation { initial_segments: OffsetSegments, hourly_rate: Option<f64> }` — public fields (DTO exception, like `TimerStartRequest`), `without_rate(initial_segments)`. No behavior. |
| `src/app/app_state/creation.rs` (new) | Private child of `app_state`: holds `create_timer` (unchanged two-arg signature, delegates with `TimerCreation::without_rate`) and `create_rated_timer` (validate → request build → `Timer::start` → save → reload). |
| `src/app/creation_rate_draft.rs` (new) | egui-free shell-owned session draft `CreationRateDraft { use_rate: bool, rate_value: f64 }` with the pinned method set (§4 Step 2). |
| `src/app/creation_rate_input.rs` (new) | Thin renderer for the creation rate row (param object `CreationRateInput<'a>`); renders checkbox + symbol label + DragValue; queues nothing. |
| `src/app/card_rate_row.rs` (new) | Crate-private card rate/total row: pure builder `rate_row_text`, pure decision `rate_row_of`, thin renderer `show_rate_row`. Reuses `counted_cost`; no cost math of its own. |
| `src/app/tab_action.rs` | `CreateTimer` gains `hourly_rate: Option<f64>`; doc comment updated ("rate decision copy; `None` = unchecked/unrated"). |
| `src/app/tabs.rs` | `TabView` gains `pub creation_rate_draft: &'a mut CreationRateDraft`; `show_creation_controls` renders `CreationRateInput` between the initial-time row and the `INITIAL_TIME_ACTION_SPACING` gap when the cached mode is enabled; `show_new_timer_button` resolves the payload via `resolved_rate()` into the extended variant. |
| `src/app/tempus_deck_app.rs` | Owns `creation_rate_draft: CreationRateDraft`, seeded in `with_state` from the cached default rate; passes it to `TabView` and `ActionDrain`. |
| `src/app/action_drain.rs` | Gains `pub creation_rate_draft: &'a mut CreationRateDraft`; `drain_create(creation: TimerCreation)` calls `create_rated_timer`; on success the named helper resets BOTH drafts; failure preserves both. |
| `src/app/action_drain/settings.rs` | On successful `HourlyRateDefaults`, additionally `creation_rate_draft.reconcile_rate(default_rate_amount)` beside the existing `reconcile_defaults`. Mode/segment/orientation/exit successes never touch the creation draft. |
| `src/app/app_state.rs` | Declares `mod creation;` + the new test mod; loses the two creation method bodies. Public API unchanged for callers. |
| `src/app/timer_card.rs` | Param object gains `pub money_symbol: &'a str`; `render_timestamps` calls `card_rate_row::show_rate_row` immediately after the `From:` label and before the optional `To:` label. Nothing else. |
| `src/app/tabs/card_lists.rs` | `render_cards` captures `let app_state: &'a AppState = self.app_state;` (Task 2 precedent, borrow-independent) and passes `money_symbol: app_state.settings().hourly_rate_defaults().symbol()` into the single `TimerCard` literal — zero per-card allocation. |
| `src/app/mod.rs` | Declares the new modules privately (commit A: `creation_rate_draft`, `timer_creation`; commit B: `creation_rate_input`, `card_rate_row`); doc header gains one sentence. |
| Test fixtures | Mechanically per D4; plus the two `CreateTimer` literal args in `action_drain_repaint_tests.rs`. No assertion is weakened. |

**Explicitly unchanged files (no diff allowed):** `debounce.rs` (at its 200-line cap — zero changes), `src/app/style.rs`, `src/app/info_window_details.rs`, `src/app/info_window_state.rs` (`counted_cost` reused, not edited), `src/app/initial_time_draft.rs`, `src/app/initial_time_input.rs`, `src/app/settings_hourly_rate.rs`, `src/app/settings_session.rs`, `src/app/window_sizing.rs` (+ its tests), `src/main.rs`, all of `src/domain/`, all of `src/persistence/`, all of `src/settings/`, `src/app/tempus_deck_app/*`.

---

## 4. Ordered work items (execute in step 4.2, in this exact order)

> Working rule throughout: re-check `wc -l` on every touched file before coding (Step 0); keep every `src/` file ≤200 lines, bodies ≤50 lines, nesting ≤2, private-by-default, single-section boolean conditions (multi-section predicates get named helpers, pinned below), no commented-out code, no magic numbers. Never compress unrelated code, delete tests, or widen visibility beyond the pinned `pub`/`pub(crate)`/`pub(super)` items.

### Step 0 — Line-count recheck (mandatory, before any coding)

Inside the container (`alpine-vm_vm_status` first, then `alpine-vm_vm_run_command`):

```sh
docker compose -f /multi-time-counter/docker-compose.yml run --rm rust sh -c "wc -l src/app/app_state.rs src/app/action_drain.rs src/app/action_drain/settings.rs src/app/tabs.rs src/app/tabs/card_lists.rs src/app/timer_card.rs src/app/tempus_deck_app.rs src/app/action_drain_*tests.rs src/app/action_drain/*_tests.rs src/app/action_drain/settings.rs"
```

Every count must match §1 within a few lines. A file already at/over cap that §1 projects under cap ⇒ STOP (per R15 — escalate, do not compress). Also `git status --porcelain` must show ONLY the 4.1a spec file untracked.

### Step 1 — `timer_creation.rs` + `app_state/creation.rs` + `app_state.rs` slim-down

1. Create `src/app/timer_creation.rs`:
   ```rust
   //! egui-free DTO for one rated creation (Task 3 R12); the per-timer rate
   //! decision is copied at click time. Public fields per the DTO exception.

   use crate::domain::OffsetSegments;

   #[derive(Debug, Clone, PartialEq)]
   pub struct TimerCreation {
       pub initial_segments: OffsetSegments,
       pub hourly_rate: Option<f64>,
   }

   impl TimerCreation {
       /// The legacy unrated creation payload.
       pub fn without_rate(initial_segments: OffsetSegments) -> Self {
           Self { initial_segments, hourly_rate: None }
       }
   }
   ```
2. Create `src/app/app_state/creation.rs` (private child — plain `impl AppState` block):
   ```rust
   //! `AppState` creation methods (moved from `app_state.rs` for the file cap,
   //! Task 3 R15). The per-timer rate decision is validated by `Timer::start`
   //! at the domain boundary; nothing auto-fills from settings (R12).

   use crate::domain::{InitialOffset, OffsetSegments, Timer, TimerStartRequest, UnixSeconds};
   use crate::persistence::TimerUpdateError;

   use super::super::timer_creation::TimerCreation;
   use super::AppState;

   impl AppState {
       /// Existing creation path, unchanged for callers (R12): delegates with no rate.
       pub fn create_timer(
           &mut self,
           now: UnixSeconds,
           initial_segments: OffsetSegments,
       ) -> Result<(), TimerUpdateError> {
           self.create_rated_timer(now, TimerCreation::without_rate(initial_segments))
       }

       /// Rated creation path (R12): identical to the legacy path except the
       /// `hourly_rate` field taken from the caller's decision.
       pub fn create_rated_timer(
           &mut self,
           now: UnixSeconds,
           creation: TimerCreation,
       ) -> Result<(), TimerUpdateError> {
           let initial_offset = InitialOffset::from_segments(creation.initial_segments)?;
           let request = TimerStartRequest {
               name: None,
               comment: None,
               timezone: self.machine_timezone.clone(),
               hourly_rate: creation.hourly_rate,
               initial_offset,
           };
           let timer = Timer::start(request, now)?;
           self.repository.save(&timer)?;
           self.reload_from_db()?;
           Ok(())
       }
   }
   ```
3. `src/app/app_state.rs`:
   - Add `mod creation;` after `mod checkpointing;` (alphabetical: before `exit_behavior`).
   - DELETE lines 116–137 (the creation doc comment + the whole `create_timer` method) — the bodies now live in the child.
   - Add the new test mod declaration at the bottom (after `history_tests`):
     ```rust
     #[cfg(test)]
     #[path = "app_state_creation_tests.rs"]
     mod creation_tests;
     ```
   - No import changes are needed (removed imports must be pruned: `InitialOffset`, `Timer`, `TimerStartRequest`, `UnixSeconds`, `TimerUpdateError` may become unused in the parent — delete exactly the now-unused ones from the `use` lines; `OffsetSegments` stays if still referenced, which it will not be — remove it too. Keep everything still used.)
   - Sanity checkpoint (permitted intermediate check, NOT the gate): `cargo check --locked` in the container must pass before continuing.

### Step 2 — `creation_rate_draft.rs` (+ tests)

Create `src/app/creation_rate_draft.rs`:
```rust
//! Shell-owned session draft for the per-timer rate decision (Task 3 R9):
//! seeded at boot from the cached default rate, reconciled on a successful
//! defaults save, reset (checked + current default amount) only after a full
//! create/save/reload success — mirroring `InitialTimeDraft` and
//! `SettingsSession::reconcile_defaults`. Egui-free; never persisted.

use crate::domain::HourlyRate;

pub struct CreationRateDraft {
    use_rate: bool,
    rate_value: f64,
}

impl CreationRateDraft {
    /// Boot/seed state: the decision starts CHECKED with the given amount (R2).
    pub fn new(default_rate: f64) -> Self {
        Self { use_rate: true, rate_value: default_rate }
    }

    pub fn use_rate(&self) -> bool {
        self.use_rate
    }

    pub fn set_use_rate(&mut self, use_rate: bool) {
        self.use_rate = use_rate;
    }

    pub fn rate_value(&self) -> f64 {
        self.rate_value
    }

    /// Mutable access for the input renderer only.
    pub fn rate_value_mut(&mut self) -> &mut f64 {
        &mut self.rate_value
    }

    /// The per-timer decision copied at click time (R2/R10): `None` when
    /// unchecked or when `HourlyRate::new` rejects (defensive — the custom
    /// parser makes an invalid checked commit unreachable through the UI).
    pub fn resolved_rate(&self) -> Option<f64> {
        if !self.use_rate {
            return None;
        }
        HourlyRate::new(self.rate_value).ok().map(|rate| rate.amount())
    }

    /// Successful `HourlyRateDefaults` save: the amount follows the new
    /// default; the checked flag is untouched (R9).
    pub fn reconcile_rate(&mut self, default_rate: f64) {
        self.rate_value = default_rate;
    }

    /// Full create/save/reload success: back to checked + default amount (R9).
    pub fn reset(&mut self, default_rate: f64) {
        *self = Self::new(default_rate);
    }
}
```
Create `src/app/creation_rate_draft_tests.rs` — plain `#[cfg(test)] mod tests` INSIDE `creation_rate_draft.rs` is NOT used; instead the suite is a `#[path]` child declared at the bottom of `creation_rate_draft.rs`:
```rust
#[cfg(test)]
#[path = "creation_rate_draft_tests.rs"]
mod tests;
```
Required tests (egui-free, exact names):
- `new_seeds_checked_with_the_default_amount` — `use_rate()` true, `rate_value()` equals the seed.
- `resolved_rate_is_none_when_unchecked` — `set_use_rate(false)` ⇒ `None` even with a valid amount.
- `resolved_rate_is_some_when_checked_and_valid` — 25.0 ⇒ `Some(25.0)`.
- `resolved_rate_is_none_when_checked_but_invalid` — set `rate_value_mut()` to `-1.0` ⇒ `None`.
- `set_use_rate_changes_only_the_flag` — flipping keeps the amount.
- `reconcile_rate_changes_only_the_amount` — after `set_use_rate(false)` + edit, `reconcile_rate(7.5)` keeps the flag `false` and sets 7.5.
- `reset_restores_checked_and_default_after_dirty_edits` — unchecked + 99.0 ⇒ `reset(25.0)` ⇒ checked + 25.0.

### Step 3 — Action plumbing: `tab_action.rs`, `action_drain.rs`, `action_drain/settings.rs`, all 30 literal sites

1. `src/app/tab_action.rs` — replace the variant + doc:
   ```rust
   /// New timer with a copy of the initial HH/MM/SS draft offset and the
   /// per-timer rate decision copy; `None` = unchecked/unrated.
   CreateTimer {
       initial_segments: OffsetSegments,
       hourly_rate: Option<f64>,
   },
   ```
2. `src/app/action_drain.rs`:
   - Add imports (alphabetical, beside the existing ones): `use super::creation_rate_draft::CreationRateDraft;` and `use super::timer_creation::TimerCreation;`.
   - Add the field to `ActionDrain`, directly after `pub initial_time_draft: &'a mut InitialTimeDraft,`:
     ```rust
     pub creation_rate_draft: &'a mut CreationRateDraft,
     ```
   - Replace the match arm:
     ```rust
     TabAction::CreateTimer { initial_segments, hourly_rate } => {
         self.drain_create(TimerCreation { initial_segments, hourly_rate })
     }
     ```
   - Replace `drain_create` exactly:
     ```rust
     /// Rated create path (R11): one drain-time `now` read; BOTH creation
     /// drafts reset to their seeded values ONLY after the full
     /// create/save/reload success (V44/V45); errors keep both drafts and
     /// reload defensively.
     fn drain_create(&mut self, creation: TimerCreation) -> bool {
         let outcome = self.app_state.create_rated_timer(now_unix(), creation);
         let accepted = outcome.is_ok();
         if accepted {
             self.reset_creation_drafts_after_success();
         }
         self.reload_on_error(&outcome);
         self.synchronize_info_windows();
         accepted
     }

     /// V44/V45 reset for BOTH creation drafts: initial time to 00:00:00 and
     /// the rate decision to checked + the current default amount (R9/R11).
     fn reset_creation_drafts_after_success(&mut self) {
         let default_rate_amount = self
             .app_state
             .settings()
             .hourly_rate_defaults()
             .rate()
             .amount();
         self.initial_time_draft.reset();
         self.creation_rate_draft.reset(default_rate_amount);
     }
     ```
   - Add the new test mod declaration at the bottom (after `repaint_tests`):
     ```rust
     #[cfg(test)]
     #[path = "action_drain_creation_tests.rs"]
     mod creation_tests;
     ```
3. `src/app/action_drain/settings.rs` — inside `handle_settings_success`, replace the `if updates_defaults { ... }` block exactly:
   ```rust
   if updates_defaults {
       let default_rate_amount = self
           .app_state
           .settings()
           .hourly_rate_defaults()
           .rate()
           .amount();
       self.settings_session
           .reconcile_defaults(self.app_state.settings().hourly_rate_defaults());
       self.creation_rate_draft.reconcile_rate(default_rate_amount);
   }
   ```
   (Copy the amount BEFORE the `reconcile_defaults` move-into call, exactly as pinned above. Mode/segment/orientation/exit successes and every failure arm stay untouched.)
4. The 30 literal sites (D4): in EVERY `ActionDrain {` literal from §1's list, add directly after the `initial_time_draft: ...` line:
   - Production (`tempus_deck_app.rs`): `creation_rate_draft: &mut self.creation_rate_draft,` (the shell field is created in Step 5; add the literal line NOW and create the field in the same batch below — see the ordering note; do NOT leave the tree uncompilable between steps: perform this edit together with Step 5 before any check).
   - Test fixtures: add `let mut rate_draft = CreationRateDraft::new(0.0);` just above the literal and `creation_rate_draft: &mut rate_draft,` after the `initial_time_draft` line.
   - Import rule: fixture files that already contain `use super::super::*;` need no new import; all other fixture files add `use super::super::creation_rate_draft::CreationRateDraft;` beside their existing `use` block.
5. `src/app/action_drain_repaint_tests.rs` — additionally update the TWO `TabAction::CreateTimer` literals (lines ~35, ~67) with the new argument `hourly_rate: None,` (mechanical D4; no assertion change).
6. Sanity checkpoint: `cargo check --locked` in the container must pass (requires Step 5 shell ownership to be in place first — the check order is: finish Steps 1–5, then check once).

### Step 4 — `creation_rate_input.rs` (thin renderer)

Create `src/app/creation_rate_input.rs`:
```rust
//! Thin renderer for the Running-tab creation rate row (Task 3 R7): checkbox
//! `Hourly rate`, read-only symbol label, one DragValue. Mutates ONLY the
//! shell-owned draft; queues nothing — the payload resolves at the `New timer`
//! click (R10). Disabled states reuse the single creation gate (R8).

use eframe::egui;

use crate::domain::HourlyRate;

use super::creation_rate_draft::CreationRateDraft;

/// Behavior constants (not style tokens), mirroring the Task 1 pattern (R7/R13).
const CREATION_RATE_DECIMALS: usize = 2;
const CREATION_RATE_DRAG_SPEED: f64 = 0.25;
const CREATION_RATE_LABEL: &str = "Hourly rate";

/// Param-object exception to the max-args rule.
pub struct CreationRateInput<'a> {
    pub draft: &'a mut CreationRateDraft,
    pub money_symbol: &'a str,
    pub creation_enabled: bool,
}

impl CreationRateInput<'_> {
    pub fn show(&mut self, ui: &mut egui::Ui) {
        let draft = self.draft;
        let money_symbol = self.money_symbol;
        let creation_enabled = self.creation_enabled;
        ui.horizontal_wrapped(|row| {
            let mut checked = draft.use_rate();
            let checkbox = row.add_enabled(
                creation_row_enabled(creation_enabled),
                egui::Checkbox::new(&mut checked, CREATION_RATE_LABEL),
            );
            draft.set_use_rate(checked);
            row.label(egui::RichText::new(money_symbol));
            let editor = egui::DragValue::new(draft.rate_value_mut())
                .speed(CREATION_RATE_DRAG_SPEED)
                .range(0.0..=f64::MAX)
                .update_while_editing(false)
                .custom_parser(try_parse_rate)
                .labelled_by(checkbox.id);
            row.add_enabled(
                rate_editor_enabled(creation_enabled, draft.use_rate()),
                editor,
            );
        });
    }
}

/// Named helper (single-section boolean rule): the checkbox is gated ONLY by
/// the reused creation gate, independent of `use_rate` (R8).
fn creation_row_enabled(creation_enabled: bool) -> bool {
    creation_enabled
}

/// Named helper: the editor is additionally closed while unchecked; unchecked
/// leaves it visible but greyed (layout-stable, R7).
fn rate_editor_enabled(creation_enabled: bool, use_rate: bool) -> bool {
    use_rate && creation_enabled
}

/// Accepts only text that parses to `f64` AND passes `HourlyRate::new`, so
/// negative/NaN/infinite/malformed commits are impossible (R7).
fn try_parse_rate(text: &str) -> Option<f64> {
    let amount = text.parse::<f64>().ok()?;
    HourlyRate::new(amount).ok().map(|rate| rate.amount())
}
```

### Step 5 — `tabs.rs` + shell ownership (`tempus_deck_app.rs`)

1. `src/app/tabs.rs`:
   - Add import: `use super::creation_rate_draft::CreationRateDraft;` and `use super::creation_rate_input::CreationRateInput;` (alphabetical order).
   - `TabView` gains, after `pub initial_time_draft: &'a mut InitialTimeDraft,`:
     ```rust
     pub creation_rate_draft: &'a mut CreationRateDraft,
     ```
   - Replace `show_creation_controls` exactly:
     ```rust
     /// Creation gate is checked once per frame and drives the three segment
     /// editors AND the `New timer` button (V46) — and now the rate controls
     /// (R8). Input/rate rows and spacing stay outside the card `ScrollArea`.
     fn show_creation_controls(&mut self, ui: &mut egui::Ui) {
         let creation_enabled = self.debounce.allow_creation();
         let mut input = InitialTimeInput {
             draft: self.initial_time_draft,
             creation_enabled,
         };
         input.show(ui);
         if self.app_state.settings().hourly_rate_mode_enabled() {
             let mut rate_input = CreationRateInput {
                 draft: self.creation_rate_draft,
                 money_symbol: self
                     .app_state
                     .settings()
                     .hourly_rate_defaults()
                     .symbol(),
                 creation_enabled,
             };
             rate_input.show(ui);
         }
         ui.add_space(style::INITIAL_TIME_ACTION_SPACING);
         self.show_running_action_row(ui, creation_enabled);
     }
     ```
   - Replace `show_new_timer_button` exactly:
     ```rust
     fn show_new_timer_button(&mut self, ui: &mut egui::Ui, enabled: bool) {
         let response = ui.add_enabled(enabled, egui::Button::new("New timer"));
         if response.clicked() {
             self.debounce.mark_creation_used();
             self.actions.push(TabAction::CreateTimer {
                 initial_segments: self.initial_time_draft.segments(),
                 hourly_rate: self.creation_rate_draft.resolved_rate(),
             });
         }
     }
     ```
   - Update the module doc header minimally: mention the conditional creation-rate row between the initial-time input and the action row, rendered only while the mode is enabled (±2 lines).
2. `src/app/tempus_deck_app.rs`:
   - Add import: `use super::creation_rate_draft::CreationRateDraft;` (alphabetical).
   - Add the struct field after `initial_time_draft: InitialTimeDraft,`:
     ```rust
     creation_rate_draft: CreationRateDraft,
     ```
   - In `with_state`, after the `settings_session` binding, add:
     ```rust
     let creation_rate_draft =
         CreationRateDraft::new(app_state.settings().hourly_rate_defaults().rate().amount());
     ```
     and the field init `creation_rate_draft,` in the struct literal.
   - In `drain_actions`, add to the `ActionDrain` literal: `creation_rate_draft: &mut self.creation_rate_draft,` (Step 3.4 production site).
   - In the `update` destructuring `let Self { app_state, debounce, selected_tab, initial_time_draft, settings_session, .. } = self;` add `creation_rate_draft` to the pattern (before `settings_session`), and to the `TabView` literal after `initial_time_draft,`:
     ```rust
     creation_rate_draft,
     ```
   - Update the module doc header minimally (the shell owns a second creation draft, seeded at boot from the cached default rate) (±2 lines).
   - **This file projects to exactly 200 lines (AT CAP).** If the container `wc -l` after these edits shows >200, apply the ONLY pre-authorized contingency (§6) — nothing else.

### Step 6 — Card rate row: `card_rate_row.rs`, `timer_card.rs`, `tabs/card_lists.rs`

1. Create `src/app/card_rate_row.rs`:
   ```rust
   //! Crate-private card rate/total row (Task 3 R5): one read-only Body label
   //! at the timestamp tier, rendered only when the timer has a rate. The live
   //! total reuses `counted_cost` verbatim — Running recomputes per frame,
   //! Paused freezes (counted time excludes the current pause), Stopped is
   //! final; `Ok(None)`/`Err` render `unavailable`. No cost math here.

   use eframe::egui;

   use super::info_window_state::counted_cost;
   use super::style;
   use crate::domain::{DomainError, Timer, UnixSeconds};

   /// Same precision as the info-window rows (D2 may unify later; R5).
   const MONEY_DECIMAL_PLACES: usize = 2;

   /// Pure text builder (R5, pinned format). The `cost_result` is passed in so
   /// every outcome — including `Err` — is testable egui-free.
   pub fn rate_row_text(
       money_symbol: &str,
       rate_amount: f64,
       cost_result: Result<Option<f64>, DomainError>,
   ) -> String {
       let rate_part = format!(
           "{symbol} {rate:.prec$}/h",
           symbol = money_symbol,
           rate = rate_amount,
           prec = MONEY_DECIMAL_PLACES
       );
       let total_part = match cost_result {
           Ok(Some(cost)) => format!(
               "{symbol} {cost:.prec$}",
               symbol = money_symbol,
               cost = cost,
               prec = MONEY_DECIMAL_PLACES
           ),
           Ok(None) | Err(_) => "unavailable".to_string(),
       };
       format!("Rate: {} — Total: {}", rate_part, total_part)
   }

   /// Pure early-return decision (R4/R16.6): `None` without a rate — no row
   /// content exists anywhere for unrated timers, even while the mode is on.
   fn rate_row_of(timer: &Timer, now: UnixSeconds, money_symbol: &str) -> Option<String> {
       let rate = timer.hourly_rate()?;
       Some(rate_row_text(money_symbol, rate.amount(), counted_cost(timer, now)))
   }

   /// Thin renderer: one ordinary Body label at the From/To text tier (R5/R13);
   /// display-only, no interaction, no debounce key, queues nothing.
   pub fn show_rate_row(
       ui: &mut egui::Ui,
       timer: &Timer,
       now: UnixSeconds,
       money_symbol: &str,
   ) {
       if let Some(text) = rate_row_of(timer, now, money_symbol) {
           ui.label(egui::RichText::new(text).size(style::TIMER_TIMESTAMP_TEXT_SIZE));
       }
   }
   ```
   Note: `show_rate_row` and `rate_row_text` carry the spec-pinned 3/4-arg signatures (spec §3.1/R5 normative — accepted signature exception, same precedent as the pinned `TimerCard` param object).
2. Create `src/app/card_rate_row_tests.rs` — a `#[path]` child declared at the bottom of `card_rate_row.rs`:
   ```rust
   #[cfg(test)]
   #[path = "card_rate_row_tests.rs"]
   mod tests;
   ```
   Required tests (egui-free; build the timer via `Timer::start(TimerStartRequest { name: None, comment: None, timezone: "UTC".to_string(), hourly_rate: Some(25.0), initial_offset: InitialOffset::from_segments(zero_segments).unwrap() }, UnixSeconds::new(1_000))`):
   - `rated_running_row_matches_the_pinned_format` — `rate_row_text("¤", 25.0, counted_cost(&timer, UnixSeconds::new(2_800)))` equals `"Rate: ¤ 25.00/h — Total: ¤ 12.50"` (1800 counted seconds).
   - `zero_cost_still_formats_two_decimals` — `now == started_at` ⇒ `"Rate: ¤ 25.00/h — Total: ¤ 0.00"`.
   - `cost_error_renders_unavailable` — `rate_row_text("¤", 25.0, Err(DomainError::InvalidHourlyRate))` ⇒ `"Rate: ¤ 25.00/h — Total: unavailable"`.
   - `absent_cost_renders_unavailable` — `rate_row_text("¤", 25.0, Ok(None))` ⇒ `"... Total: unavailable"`.
   - `no_rate_timer_produces_no_row` — a timer started with `hourly_rate: None`; `rate_row_of(...)` is `None` (assert via the private fn — the tests module is a child, so it CAN call the private `rate_row_of`).
   - `symbol_is_display_only` — a different symbol (`"$"`) changes the text but never the amount-bearing parts beyond the symbol slot.
3. `src/app/timer_card.rs`:
   - Add import: `use super::card_rate_row;` (alphabetical).
   - `TimerCard` gains, after `pub segment_visibility: SegmentVisibility,`:
     ```rust
     pub money_symbol: &'a str,
     ```
   - `render_timestamps` becomes exactly:
     ```rust
     fn render_timestamps(&self, ui: &mut egui::Ui) {
         let timer = self.stored_timer.timer();
         ui.label(timestamp_label(format!(
             "From: {}",
             format_human_utc(timer.started_at())
         )));
         card_rate_row::show_rate_row(ui, timer, self.now, self.money_symbol);
         if let TimerState::Stopped = timer.state() {
             ui.label(timestamp_label(stopped_row_text(timer)));
         }
     }
     ```
   - Update the module doc header's first line to mention the optional rate/total row (±1 line). NOTHING else changes.
4. `src/app/tabs/card_lists.rs` — inside `render_cards`, before the `TimerCard` literal, add (Task 2 borrow precedent):
   ```rust
   let app_state: &'a AppState = self.app_state;
   let money_symbol = app_state.settings().hourly_rate_defaults().symbol();
   ```
   and add `money_symbol,` to the `TimerCard` literal. Update the module doc header by one clause (cards may carry the rate/total row) (±1 line). Nothing else changes.

### Step 7 — Module declarations (`src/app/mod.rs`)

- Commit A set (alphabetical): `mod card_rate_row;` is commit B; add in commit A: `mod creation_rate_draft;` (after `crash_recovery_dialog_state`), `mod timer_creation;` (before `tabs`).
- Commit B set: `mod card_rate_row;` (after `boot_error`), `mod creation_rate_input;` (after `creation_rate_draft`).
- Doc header: extend the module-map sentence with `the per-timer creation-rate draft (`creation_rate_draft`), its renderer (`creation_rate_input`), the card rate/total row (`card_rate_row`), the rated-creation DTO (`timer_creation`)` (one line edit).

### Step 8 — Tests (all egui-free, real in-memory SQLite where a repository is needed)

1. `src/app/app_state_creation_tests.rs` (declared in Step 1.3) — mirror the import style of `app_state_tests.rs` (helpers via the existing `pub(super) mod test_helpers`). Four tests:
   - `create_rated_timer_persists_rate_and_reloads` — `AppState::new(test_helpers::sources(test_helpers::in_memory_repository()))`; `create_rated_timer(UnixSeconds::new(1_000), TimerCreation { initial_segments: test_helpers::zero_segments(), hourly_rate: Some(25.0) })` ⇒ `Ok`; `running_timers()[0].timer().hourly_rate()` is `Some` with `amount() == 25.0`; `test_helpers::restart(state)` preserves the amount.
   - `create_rated_timer_without_rate_stores_none` — same with `hourly_rate: None` ⇒ `hourly_rate()` is `None`.
   - `create_rated_timer_rejects_an_invalid_rate_and_creates_nothing` — `hourly_rate: Some(-1.0)` ⇒ `Err`; `running_timers()` empty; `paused_timers()`/`stopped_timers()` empty.
   - `legacy_create_timer_still_stores_none` — `create_timer(UnixSeconds::new(1_000), test_helpers::zero_segments())` ⇒ `Ok` with `hourly_rate()` `None` (no call-site churn — R12).
2. `src/app/action_drain_creation_tests.rs` (declared in Step 3.2) — mirror the import style of `action_drain_repaint_tests.rs` (`use super::super::pause_all_test_helpers::local_state; use super::super::*; use super::*;` as applicable). Three tests, each building the full drain literal (all 9 fields) with a seeded dirty draft where stated:
   - `rated_create_reaches_the_domain` — `local_state()`; drain `[CreateTimer { initial_segments: zero, hourly_rate: Some(40.0) }]` ⇒ returned `true`; `drain.app_state.active_timers_newest_first()[0].timer().hourly_rate()` is `Some` with amount 40.0; after success `rate_draft.use_rate()` is `true` and `rate_draft.rate_value()` is `0.0` (reset to the current default), and the initial draft is all-zero.
   - `create_timer_success_resets_both_drafts` — dirty drafts (rate unchecked + 9.9; initial draft nonzero) → success → BOTH reset (checked + 0.0; zero segments).
   - `create_timer_failure_preserves_both_drafts` — invalid segments payload (`initial_segments` with `minutes: 60`, rejected by `InitialOffset::from_segments`) + `hourly_rate: Some(7.0)` ⇒ drain returned `false`; both drafts byte-identical to pre-drain (`use_rate == false`, `rate_value == 9.9`, segments unchanged).
3. `src/app/action_drain/settings_rate_tests.rs` — add the literal line (Step 3.4) and TWO new tests (reuse `local_state`/`rated_state`/`rate_snapshot` from `settings_test_helpers`):
   - `defaults_save_success_reconciles_the_creation_rate_draft` — dirty draft (`set_use_rate(false)`, 99.0); build the defaults candidate via the session (pattern of the existing `hourly_defaults_success_reconciles_only_defaults_drafts`); drain `HourlyRateDefaults(candidate)` ⇒ `rate_draft.rate_value()` equals the saved default amount and `use_rate()` is STILL `false` (amount only — R9).
   - `mode_toggle_never_touches_the_creation_draft` — dirty draft; drain `HourlyRateMode(true)` then `HourlyRateMode(false)`; draft byte-identical (R1/R4/R9).
   - The existing three tests pass unchanged (their rate draft is seeded checked+0.0 by the fixture binding).
4. Existing suites: NO assertion is edited anywhere. All 29 fixture literals get the mechanical line; `action_drain_repaint_tests.rs` also gets the two `hourly_rate: None,` args.
5. Static immutability proof (verification step, not a test): run in the repo
   - `rg -n "hourly_rate" src/domain/timer.rs` → the field is written ONLY inside `start` and `from_record`;
   - `rg -n "fn .*rate|rate_mut" src/domain src/persistence` → no rate mutator/update exists and none was added;
   - `git diff --stat src/domain src/persistence src/settings src/app/debounce src/app/style.rs src/app/info_window_details.rs src/app/info_window_state.rs src/app/initial_time_draft.rs src/app/initial_time_input.rs src/app/window_sizing.rs src/main.rs` → EMPTY (V3/V6/V8/V13).

### Step 9 — Static self-verification (before the gate)

Run these read-only checks and confirm each (a mismatch is a STOP condition):

- `rg -n "create_rated_timer" src` → definition (`app_state/creation.rs`), call in `drain_create`, and the new tests — nothing else.
- `rg -n "creation_rate_draft" src/app/tempus_deck_app.rs` → exactly: import, struct field, with_state binding, drain literal, destructure pattern, TabView literal.
- `rg -n "hourly_rate" src/app/tabs.rs` → exactly the two payload lines in `show_new_timer_button` (and no rate rendering on cards from tabs.rs).
- `rg -n "mark_creation_used" src/app` → exactly the existing single site (`tabs.rs`) — one mark per accepted click (R8).
- `rg -n "counted_cost" src/app` → definition (`info_window_state.rs`), the info-window renderer sites, and the new `card_rate_row.rs` import — nothing else.
- `rg -n "mod creation_rate|mod timer_creation|mod card_rate_row" src/app/mod.rs` → exactly the four declarations.
- `git diff --stat src/app/debounce src/app/style.rs src/app/info_window_details.rs src/app/info_window_state.rs src/app/initial_time_draft.rs src/app/initial_time_input.rs src/app/settings_hourly_rate.rs src/app/settings_session.rs src/app/window_sizing.rs src/domain src/persistence src/settings src/main.rs` → EMPTY.
- `wc -l` every touched/new `src/` file → all ≤200 per §1 projections.

### Step 10 — Commits (meaningful messages; no push; no amend; NO gate between commits)

Read `.gitignore`, then run `git status --porcelain` before EACH commit. Stage ONLY the files listed per commit. NEVER stage `.kilo/plans/*.md` (the 4.1a spec and this plan are committed at step 4.6) and never `logs/checks/` or `dist/`. Per-task plan AUTO-APPROVED — no user prompt before committing.

- **Commit A** — creation plumbing (drain payload, rated AppState path, shell draft ownership, fixtures):
  - Files: `src/app/timer_creation.rs` (new), `src/app/creation_rate_draft.rs` (new), `src/app/creation_rate_draft_tests.rs` (new), `src/app/app_state/creation.rs` (new), `src/app/app_state.rs`, `src/app/app_state_creation_tests.rs` (new), `src/app/tab_action.rs`, `src/app/action_drain.rs`, `src/app/action_drain/settings.rs`, `src/app/action_drain/settings_tests.rs`, `src/app/action_drain/settings_rate_tests.rs`, `src/app/action_drain/orientation_switch_tests.rs`, `src/app/action_drain_creation_tests.rs` (new), `src/app/action_drain_exit_tests.rs`, `src/app/action_drain_history_tests.rs`, `src/app/action_drain_repaint_tests.rs`, `src/app/action_drain_repaint_extra_tests.rs`, `src/app/action_drain_pause_all_tests.rs`, `src/app/tempus_deck_app.rs`, `src/app/tabs.rs`, `src/app/mod.rs` (commit-A declarations only)
  - Message: `feat(settings): per-timer hourly rate decision captured at creation`
- **Commit B** — rendering (creation rate row + card rate/total row):
  - Files: `src/app/creation_rate_input.rs` (new), `src/app/card_rate_row.rs` (new), `src/app/card_rate_row_tests.rs` (new), `src/app/timer_card.rs`, `src/app/tabs/card_lists.rs`, `src/app/mod.rs` (commit-B declarations)
  - Message: `feat(cards): live hourly-rate row on creation and timer cards`
- **Contingency commit C** (only if the gate in Step 11 fails after A+B): fixes as a NEW commit `fix(wave5): resolve Task 3 gate findings` — never amend, never force.

Rationale for the split (Task 1/2 precedent): commit A is the egui-free plumbing that compiles and passes all suites on its own (payload + rated creation + draft lifecycle); commit B adds the two UI surfaces. One gate runs once after commit B.

### Step 11 — Implementation gate (exactly once; the ONLY allowed failure-recovery loop is fmt-only)

1. Call the `alpine-vm_vm_status` MCP tool FIRST (must report running/SSH-reachable).
2. Run EXACTLY:
   ```text
   docker compose -f /multi-time-counter/docker-compose.yml run --rm rust sh scripts/dev-checks.sh
   ```
   via the `alpine-vm_vm_run_command` MCP tool. Required: **exit code 0** and `ALL CHECKS PASSED` (fmt-check, locked check, all tests, clippy). Host Cargo is PROHIBITED. Exit code is authoritative even if stderr is missing from the captured VM output (logs under `logs/checks/`). Expect the ≥365 existing tests plus every new test from §5.
3. If ONLY `cargo fmt --check` fails: run once `docker compose -f /multi-time-counter/docker-compose.yml run --rm rust sh -c "cargo fmt"`, then re-run the gate. Any other failure: fix in `src/` (still within this plan's boundaries), create Commit C, and re-run the gate once.
4. Container success is NEVER Windows GUI evidence. OP-T3-1..5 stay PENDING.

---

## 5. Test plan summary (R16)

| Suite | Action | Content |
|---|---|---|
| `src/app/creation_rate_draft_tests.rs` (new) | 7 tests | seed/resolved_rate matrix/flag-only setters/reconcile/reset (Step 2). |
| `src/app/app_state_creation_tests.rs` (new) | 4 tests | rated persistence + reload/restart; unrated stores `None`; invalid rate rejected with nothing created; legacy `create_timer` unchanged (Step 8.1). |
| `src/app/action_drain_creation_tests.rs` (new) | 3 tests | payload reaches the domain; success resets BOTH drafts; failure preserves BOTH drafts + repaint false (Step 8.2). |
| `src/app/action_drain/settings_rate_tests.rs` | +2 tests +1 literal line | defaults-save reconciles the creation draft (amount only); mode toggle never touches it (Step 8.3). |
| `src/app/card_rate_row_tests.rs` (new) | 6 tests | pinned format, zero cost, `Err`/`Ok(None)` ⇒ `unavailable`, no-rate ⇒ no row, symbol is display-only (Step 6.2). |
| 8 fixture files | literal additions only | 29 `creation_rate_draft: &mut rate_draft,` lines + 2 `hourly_rate: None,` args; zero behavior edits; suites remain authoritative and unweakened (D4). |
| Existing domain/persistence/debounce/settings suites | **UNTOUCHED** | R3: editability/transition/round-trip suites prove lifecycle immutability and rehydration; debounce suites prove zero gate change. |

No new test dependencies; the only new test files are the five above (all `#[path]` children beside their owners, ≤200 lines each, bodies ≤50).

## 6. Cap management (R15) — projections, STOP rule, pre-authorized contingencies

Every touched/new file's projection is in §1. STOP RULE: before each step, recheck `wc -l`; if a file's actual count would exceed 200 after the pinned changes and no contingency below covers it — STOP and return to the planner. Do NOT widen visibility, add a sentinel/gate in `debounce.rs`, alter the schema, add a domain rate setter, or compress unrelated code.

Pre-authorized contingencies (ONLY these):

1. **`tempus_deck_app.rs` projects to exactly 200 (AT CAP).** If it lands at 201+, extract the two view-constructor helpers `show_info_windows` and `show_history_restore_dialog` (lines ~104–130) VERBATIM into a new `#[path]` child `src/app/tempus_deck_app/views.rs` as a `pub(super)` `impl TempusDeckApp` block, declare `mod views;` in the parent, and update NOTHING else (the call sites in `impl eframe::App` keep calling `self.show_info_windows(...)` / `self.show_history_restore_dialog(...)`). This is the single fallback; anything more: STOP.
2. **D4 fixture overflow** (not expected — max projected 161): the named `rate_drain_fixture` helper rule in §2 D4, used only in the overflowing file.
3. **`action_drain.rs` lands over 200** (projects ~193): STOP — do not extract (its `info_sync` extraction already exists; a second extraction is not pre-authorized here).

## 7. Documentation handoff list for step 4.4 (executed LATER by the docs agent — NOT by the Task 3 implementer)

1. `docs/egui-ui-conventions.md`: the creation-rate row contract (checkbox label exactly `Hourly rate`, read-only symbol label, DragValue constants `CREATION_RATE_DECIMALS`/`CREATION_RATE_DRAG_SPEED`, `.range`/`.update_while_editing(false)`/`.custom_parser`/`.labelled_by(checkbox.id)`), the named disabled helpers, the draft lifecycle (seed at boot checked + default; reconcile amount-only on defaults-save success; reset both drafts only after create/save/reload success), the payload/drain flow (`CreateTimer` two-field payload → `TimerCreation` → `create_rated_timer`), the card row format `Rate: ¤ 25.00/h — Total: ¤ 12.50` with `unavailable` semantics, and the debounce-reuse note (single creation gate; `debounce.rs` unchanged).
2. `.agent/project-info/architecture.md`: module map adds `creation_rate_draft`, `creation_rate_input`, `card_rate_row`, `timer_creation`, `app_state/creation` (+ the three new test files); creation data flow extension (TabAction::CreateTimer → TimerCreation → AppState::create_rated_timer → Timer::start → repository save/reload); display wiring (card_rate_row reuses `counted_cost`; info-window wiring verified complete, unchanged); D1 (symbol from cached defaults, `currency_symbol` stays NULL, symbol changes never alter stored amounts), D2 (info-window rows unchanged), D3 (accepted ≈32 px estimate-drift risk while the mode is on).
3. `.agent/project-structure.md`: add the new files; refresh line counts of all touched files; version stays 0.4.0.

## 8. STOP conditions for the implementer

- Any touched/new file would exceed 200 lines and no §6 contingency covers it, or any pinned borrow pattern does not compile as written.
- Any pinned check in Steps 0/8.5/9 mismatches.
- Anything outside the §4 file list seems necessary (e.g. `debounce.rs`, `style.rs`, `info_window_*.rs`, `window_sizing.rs`, `main.rs`, `domain/`, `persistence/`, `settings/`, `initial_time_input.rs`) — that is a specification deviation; STOP and return to the planner (spec R15/§2.1.10).
- The domain needs a rate change API, or persistence needs a rate/symbol write — specification deviation; STOP (R3/D1).
- TODO file edits, Task 4 deliverables (consolidated audits, docs agent execution), changelog/roadmap/brief changes, a version bump, or a push — none of these belong to this step; STOP if they seem necessary.
