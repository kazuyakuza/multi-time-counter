# Task 5 Implementation Plan — "Pause all" button + approved FULL Q1 fix

- **Workflow step:** 4.1b (per-task implementation plan; AUTO-APPROVED per caller — do not ask)
- **Date:** 2026-12-14
- **Authority:** `.agent/todos/20261214/20261214-todo-1.md`, Task 5 only
- **Normative front-end spec (AMENDED, AUTHORITATIVE):**
  `.kilo/plans/20261214-feedback-task5-pause-all-frontend-spec.md` — R1–R16 (Pause-all),
  R17–R24 / V27–V36 / OP-T5-9 (user-approved FULL Q1 fix). The amendment precedence
  section of that spec is binding: the full Q1 fix SUPERSEDES every conflicting Q1-A1
  reference. Q1-A1 is HISTORICAL and MUST NOT be implemented.
- **Global plan:** `.kilo/plans/20261214-operator-feedback-batch.md` (decision #6: N queued
  `Apply(Pause)` actions at click time, independent global gate key)

---

## 1. Approved Q1 amendment disposition (planner record)

The full Q1 fix (spec R17–R24) is APPROVED in this plan, as required by R10's
"the 4.1b plan must name Q1-A1 as an approved amendment" — here the approved amendment is
the FULL R17–R24 design, not the superseded Q1-A1:

- `ActionDrain::drain` returns `bool` (`repaint_required`) per the exact R18 matrix.
- The shell requests ONE immediate `ctx.request_repaint()` after the drain iff
  `repaint_required` is true, then runs the existing RUNNING-only 250 ms cadence
  unchanged (R19: exactly TWO application repaint call sites, both post-drain).
- OpenInfo / SaveTimerDetails / OpenHistoryRestoreDialog and every rejected/stale/no-op
  outcome contribute `false` and are NEVER "fixed" locally (R20).
- Q1 status in docs stays OPEN ("full amendment implemented; operator confirmation
  pending") until Windows OP-T5-9 passes (R23).

## 2. High-level approach

1. Production diff, in dependency order: `debounce.rs` (new global gate) →
   `pause_all_button.rs` (new thin renderer) → `tabs.rs` (wrapping action row) →
   `tempus_deck_app.rs` (bool drain + two repaint sites) → `action_drain.rs`
   (bool-returning drain + per-handler contributions) → `mod.rs` (private declaration).
2. Test diff: extend `debounce_tests.rs`; add four new `#[path]` files
   (`action_drain_pause_all_test_helpers.rs`, `action_drain_pause_all_tests.rs`,
   `action_drain_repaint_test_helpers.rs`, `action_drain_repaint_tests.rs`) declared from
   `action_drain.rs`.
3. Container gate on the Alpine VM (no host Cargo).
4. 4.3 review (code-reviewer ∥ code-simplifier) → fix plans → fix cycle.
5. 4.4 documentation (conventions repaint-rule amendment, structure, architecture,
   context) + ONE code+docs commit.
6. 4.5a verification report (V1–V36, OP-T5-1..9 PENDING) → 4.5b adherence report.
7. 4.6 completion: TODO `[DONE]` + artifact commit.

## 3. Git handling (binding)

- Branch: `feat/operator-feedback-batch` already exists and is checked out — VERIFY with
  `git status --short --branch`; NO branch creation/switch/merge/delete in this task.
- NO version bump (step 3 done: 0.2.0). NO push in this task (step 5 only). Push ONLY to
  `origin`, never other remotes.
- Commit model (mirrors Task 4 history, commits `403ab19` / `84385c0`):
  - **4.4 commit (single code+docs commit)** — message
    `feat(app): pause-all in the Running list with accepted-change repaint (Task 5)` —
    contains exactly: all changed/new `src/` files, `docs/egui-ui-conventions.md`,
    `.agent/project-structure.md`, `.agent/project-info/architecture.md`,
    `.agent/project-info/context.md` (which also carries the already-uncommitted Task 4
    4.5b + Task 5 4.1a entries; do NOT untangle them).
  - **4.6 artifact commit** — message
    `docs(process): mark Task 5 [DONE] and track pause-all-q1 spec/plan/report artifacts` —
    contains exactly: the TODO file `[DONE]` edit and the `.kilo/plans/` Task 5 artifacts
    (`...-frontend-spec.md`, `...-pause-all-q1.md`, `...-frontend-verification.md`,
    `...-plan-adherence.md`, plus any 4.3 `...-review-fix.md` / `...-simplify.md`).
- Before every commit: read `.gitignore` (`logs/`, `dist/`, `target/`, `*.log` are the
  relevant rules), run `git status`, stage only the intended files, verify no
  gitignore-matching file is staged. Never `git add -A` blindly.
- If a step fails: commit nothing broken; report back to the caller.

## 4. Environment and gate commands (binding)

- All Rust/Cargo commands run inside the Docker container on the Alpine VM via the
  `alpine-vm` MCP. ALWAYS call `alpine-vm_vm_status` FIRST. The command exit code is
  authoritative; cargo stderr may be missing from captured output.
- Gate (after implementation, and again after any post-review `src/` change):

  ```text
  docker compose -f /multi-time-counter/docker-compose.yml run --rm rust sh scripts/dev-checks.sh
  ```

  Required result: exit code 0 AND `ALL CHECKS PASSED`. Logs land under `logs/checks/`
  (gitignored). Expected test count ≈ 250 + 12 new = ~262 (informational only).

## 5. Project rules encoded for the implementer

- File caps: every source file ≤200 lines, every method/test body ≤50 lines, max nesting
  depth 2, max 2 args (param objects are the sanctioned exception), private-by-default
  members except established param-object `pub` fields, self-documenting names, no
  commented-out code, no magic numbers (reuse `style.rs` tokens; NO new style token).
- Boolean conditions stay single-section: the compound Pause-all enabled predicate goes
  behind the named two-argument helper `pause_all_enabled` (spec §3.2) — never an inline
  `a && b` in an `if`.
- Renderers never mutate `AppState`/repository/clock; actions queue via `TabAction`.
- No new `TabAction` variant, no new `DebounceAction` variant, no sentinel ids, no bulk
  SQL, no schema/SQL/dependency/settings/boot/version change, `app_state.rs` and
  `style.rs` remain byte-untouched.

## 6. Pre-implementation line-budget check (spec R24 — run BEFORE coding)

After the 4.2 pre-flight, count the current files with `cat file | wc -l` (container) or
the read tool, and record the targets below. **If any current count differs by more than
±3 lines from the baseline, STOP and return to the caller instead of coding.**

| File | Baseline | Target after Task 5 | Cap note |
|---|---|---|---|
| `src/app/app_state.rs` | 199 | 199 (UNCHANGED) | at cap — must not grow |
| `src/app/tabs.rs` | 178 | ≈192 | headroom ≤ 8 — if rustfmt pushes > 200, STOP |
| `src/app/debounce.rs` | 112 | ≈126 | — |
| `src/app/action_drain.rs` | 169 | ≈182 | headroom ≤ 18 — if the exact R18 design cannot fit ≤ 200, STOP and return to the planner (do NOT extract/compress locally) |
| `src/app/tempus_deck_app.rs` | 140 | ≈146 | — |
| `src/app/mod.rs` | 45 | ≈47 | — |
| `src/app/debounce_tests.rs` | 148 | ≈182 | — |
| `src/app/style.rs` | 120 | 120 (UNCHANGED) | — |

---

# PHASE 4.2 — Implementation (implementer)

## Step 4.2.0 — Pre-flight

1. Call `alpine-vm_vm_status`; confirm the VM is running and SSH-reachable.
2. Run `git status --short --branch`. Expect branch `feat/operator-feedback-batch`,
   modified `.agent/project-info/context.md` (Task 4 4.5b + Task 5 4.1a entries — leave
   as is) and untracked `.kilo/plans/20261214-feedback-task5-pause-all-frontend-spec.md`
   (leave as is; it commits at 4.6). Do NOT commit yet.
3. Perform the section 6 budget check.
4. Read the spec sections R1–R24 once more; the plan encodes them — no re-interpretation.

## Step 4.2.1 — `src/app/debounce.rs`: independent Pause-all global gate (spec R7)

Exact edits (112 → ≈126 lines):

1. Header doc comment: extend the second line's gate list to mention the Pause-all
   global gate beside creation and the two Restore gates (Task 5).
2. Add the field after `history_restore_last_used`:

   ```rust
   pause_all_last_used: Option<Instant>,
   ```

3. Initialize `pause_all_last_used: None,` in BOTH `new()` and `with_now_fn()`.
4. Add the two methods after `mark_history_restore_used` and before `gate_open`:

   ```rust
   /// `true` while the Pause-all button may be pressed again (independent global
   /// gate; Task 5 spec R7 — never a sentinel timer id, never a DebounceAction key).
   pub fn allow_pause_all(&self) -> bool {
       self.pause_all_last_used
           .is_none_or(|last_used| self.gate_open(last_used))
   }

   pub fn mark_pause_all_used(&mut self) {
       self.pause_all_last_used = Some((self.now_fn)());
   }
   ```

5. Constraints: `BUTTON_DEBOUNCE_MS` stays private/300 ms; `DEBOUNCE_WINDOW` is reused;
   marking Pause-all touches no other gate; no other gate's mark touches Pause-all.

## Step 4.2.2 — NEW `src/app/pause_all_button.rs` (spec R1–R3, R6, §3.2)

Create the file with exactly this contract (≈45 lines; local helper names may differ only
where behavior is unchanged):

```rust
//! Thin egui renderer for the Running tab's `Pause all` button (20261214 Task 5):
//! an always-present ordinary `egui::Button` disabled without RUNNING timers,
//! with a click-time RUNNING-only id capture queued as one `Apply(Pause)` per
//! id in slice order. Rendering only — it owns no persisted or session state,
//! no repository, no clock and no drain access.

use eframe::egui;

use super::debounce::DebounceClock;
use super::tabs::TabAction;
use crate::domain::TimerAction;
use crate::persistence::StoredTimer;

pub struct PauseAllButton<'a> {
    pub running_timers: &'a [StoredTimer],
    pub debounce: &'a mut DebounceClock,
    pub actions: &'a mut Vec<TabAction>,
}

impl PauseAllButton<'_> {
    pub fn show(&mut self, ui: &mut egui::Ui) {
        let gate_open = self.debounce.allow_pause_all();
        let enabled = pause_all_enabled(self.any_running_timer(), gate_open);
        let response = ui.add_enabled(enabled, egui::Button::new("Pause all"));
        if response.clicked() {
            self.queue_pause_all();
        }
    }

    fn any_running_timer(&self) -> bool {
        !self.running_timers.is_empty()
    }

    fn queue_pause_all(&mut self) {
        self.debounce.mark_pause_all_used();
        let running_ids: Vec<i64> =
            self.running_timers.iter().map(StoredTimer::id).collect();
        for timer_id in running_ids {
            self.actions.push(TabAction::Apply {
                timer_id,
                action: TimerAction::Pause,
            });
        }
    }
}

/// Compound enabled predicate (spec R2): both RUNNING presence and the open
/// 300 ms Pause-all gate are required. Named helper keeps boolean conditions
/// single-section.
fn pause_all_enabled(any_running: bool, gate_open: bool) -> bool {
    any_running && gate_open
}
```

Binding details:
- Fields are `pub` exactly like the established param objects (`TimerCard`, `TabView`,
  `ActionDrain`) so `tabs.rs` can construct it literally; everything else private.
- `running_timers` is built from `AppState::running_timers()` ONLY (R3) — never
  `active_timers_newest_first()`, `paused_timers()` or `stopped_timers()`.
- The id `Vec<i64>` is built ONLY on an accepted click (R3/R14); ordinary frames run only
  the emptiness check + one gate predicate.
- `mark_pause_all_used()` runs BEFORE queueing (allow → render → mark → queue, R2/V11).
- The module is declared PRIVATE in `mod.rs` (Step 4.2.6) and never re-exported.

## Step 4.2.3 — `src/app/tabs.rs`: wrapping Running action row (spec R1)

Exact edits (178 → ≈192 lines):

1. Header doc comment line: change "above the "New timer" action" to "above the
   `New timer` + `Pause all` action row (Task 5)".
2. Add import after `initial_time_input`:

   ```rust
   use super::pause_all_button::PauseAllButton;
   ```

3. In `show_creation_controls`, replace the final line
   `self.show_new_timer_button(ui, creation_enabled);` with
   `self.show_running_action_row(ui, creation_enabled);`. The input row and the
   `INITIAL_TIME_ACTION_SPACING` gap stay as-is (R1/R8).
4. Add this method after `show_creation_controls` (before `show_new_timer_button`):

   ```rust
   /// Task 5 (spec R1): one wrapping action row between the initial-time input
   /// and the card `ScrollArea` — `New timer` first, then `Pause all`. The whole
   /// row stays OUTSIDE the scroll region.
   fn show_running_action_row(&mut self, ui: &mut egui::Ui, creation_enabled: bool) {
       ui.horizontal_wrapped(|row_ui| {
           self.show_new_timer_button(row_ui, creation_enabled);
           let mut pause_all = PauseAllButton {
               running_timers: self.app_state.running_timers(),
               debounce: &mut *self.debounce,
               actions: &mut *self.actions,
           };
           pause_all.show(row_ui);
       });
   }
   ```

5. Do NOT touch `TabAction`, `TabView`, `render_active_cards`, History/Settings
   renderers, or any other part of the file. If the formatted file exceeds 200 lines,
   STOP and report to the caller (do not delete comments or unrelated code to fit).

## Step 4.2.4 — `src/app/tempus_deck_app.rs`: accepted-change repaint wiring (spec R17–R19)

Exact edits (140 → ≈146 lines):

1. `drain_actions` returns the drain result:

   ```rust
   fn drain_actions(&mut self, actions: Vec<TabAction>) -> bool {
       let mut drain = ActionDrain {
           app_state: &mut self.app_state,
           initial_time_draft: &mut self.initial_time_draft,
           info_windows: &mut self.info_windows,
           history_restore_dialog: &mut self.history_restore_dialog,
       };
       drain.drain(actions)
   }
   ```

2. In `eframe::App::update`, replace the single drain line and keep everything else in
   order; the render → one drain sequence is unchanged:

   ```rust
   self.show_info_windows(ctx, now, &mut actions);
   self.show_history_restore_dialog(ctx, &mut actions);
   let repaint_required = self.drain_actions(actions);
   // Task 5 spec R19: ONE immediate follow-up frame for an accepted change the
   // drain classified in the R18 matrix, then the unchanged running-only cadence.
   if repaint_required {
       ctx.request_repaint();
   }
   // Repaint-on-tick (D5): scheduled only while at least one timer runs, at
   // TICK_INTERVAL_MS (~4 Hz); paused/stopped/empty frames stay idle otherwise.
   if self.app_state.has_running_timers() {
       ctx.request_repaint_after(Duration::from_millis(TICK_INTERVAL_MS));
   }
   ```

3. Constraints (R19/R21/V31/V32): exactly TWO application repaint call sites, both
   post-drain, in this order; no `request_discard`, no timer/thread, no unconditional
   request, no Pause-all-only predicate, no action pre-scan, no renderer/drain repaint.

## Step 4.2.5 — `src/app/action_drain.rs`: `bool`-returning drain (spec R18, R12/R22 declarations)

Exact edits (169 → ≈182 lines; if the exact design cannot fit ≤200 after rustfmt, STOP
and return to the planner — do NOT extract or compress code):

1. Header doc comment: add one line stating `drain` returns `repaint_required` per the
   Task 5 R18 matrix and never short-circuits.
2. Rewrite `drain` (accumulates with logical OR in queue order; empty vector → `false`):

   ```rust
   pub fn drain(&mut self, actions: Vec<TabAction>) -> bool {
       let mut repaint_required = false;
       for tab_action in actions {
           repaint_required |= match tab_action {
               TabAction::CreateTimer { initial_segments } => {
                   self.drain_create(initial_segments)
               }
               TabAction::Apply { timer_id, action } => self.drain_apply(timer_id, action),
               TabAction::OpenInfo { timer_id } => self.drain_open_info(timer_id),
               TabAction::SaveTimerDetails { update } => self.drain_save_details(update),
               TabAction::RemoveHistoryTimer { timer_id } => {
                   self.drain_remove_history_timer(timer_id)
               }
               TabAction::OpenHistoryRestoreDialog => self.drain_open_history_restore_dialog(),
               TabAction::RestoreRemovedHistoryTimers => {
                   self.drain_restore_removed_history_timers()
               }
           };
       }
       repaint_required
   }
   ```

3. Handler signatures/bodies — every existing behavior, order, error path and
   synchronization is unchanged; only the return value is added (R18 matrix, exact):
   - `fn drain_create(&mut self, initial_segments: OffsetSegments) -> bool` — bind
     `let accepted = outcome.is_ok();` right after `create_timer`; reset the draft iff
     `accepted`; `reload_on_error` + `synchronize_info_windows()` unchanged; return
     `accepted`.
   - `fn drain_apply(&mut self, timer_id: i64, action: TimerAction) -> bool` — same
     pattern: `let accepted = outcome.is_ok();` … return `accepted` after the existing
     reload/sync.
   - `fn drain_open_info(&mut self, timer_id: i64) -> bool` — body unchanged, ends
     `false` (always, accepted/idempotent/unknown alike).
   - `fn drain_save_details(&mut self, update: TimerDetailsUpdate) -> bool` — body
     unchanged, ends `false` (success AND failure).
   - `fn drain_remove_history_timer(&mut self, timer_id: i64) -> bool` — bind
     `let row_moved = self.app_state.remove_history_timer(timer_id);`, keep the existing
     `if row_moved { self.synchronize_info_windows(); }`, return `row_moved`.
   - `fn drain_open_history_restore_dialog(&mut self) -> bool` — body unchanged, ends
     `false`.
   - `fn drain_restore_removed_history_timers(&mut self) -> bool` — read the count
     BEFORE dismissing:

     ```rust
     fn drain_restore_removed_history_timers(&mut self) -> bool {
         let repaint_required = self.app_state.removed_history_timer_count() != 0;
         self.history_restore_dialog.dismiss();
         let _ = self.app_state.restore_removed_history_timers();
         self.synchronize_info_windows();
         repaint_required
     }
     ```

     (`true` even when the ignored reconciliation reload later fails, per R18.)
4. Append the three test-module declarations at the bottom (after the existing
   `history_tests` declaration), keeping existing ones unchanged:

   ```rust
   #[cfg(test)]
   #[path = "action_drain_pause_all_tests.rs"]
   mod pause_all_tests;

   #[cfg(test)]
   #[path = "action_drain_pause_all_test_helpers.rs"]
   mod pause_all_test_helpers;

   #[cfg(test)]
   #[path = "action_drain_repaint_tests.rs"]
   mod repaint_tests;
   ```

## Step 4.2.6 — `src/app/mod.rs`: private declaration (spec §3.1)

1. Add `mod pause_all_button;` in alphabetical position between `initial_time_input` and
   `style`. NO `pub use` for it.
2. Extend the module doc-comment list with "the Running-tab `Pause all` button renderer
   (`pause_all_button`)".

## Step 4.2.7 — `src/app/debounce_tests.rs`: R13 gate tests

Append two tests using the existing `fake_clock()`/`advance()` helpers (148 → ≈182):

```rust
#[test]
fn pause_all_gate_has_the_same_300ms_window() {
    let (mut clock, clock_time) = fake_clock();
    clock.mark_pause_all_used();
    advance(&clock_time, 299);
    assert!(!clock.allow_pause_all());
    advance(&clock_time, 1);
    assert!(clock.allow_pause_all());
}

#[test]
fn pause_all_gate_is_independent_of_other_gates() {
    let (mut clock, _) = fake_clock();
    clock.mark_pause_all_used();
    assert!(clock.allow_creation());
    assert!(clock.allow_history_restore_prompt());
    assert!(clock.allow_history_restore());
    assert!(clock.allow(1, DebounceAction::Transition(TimerAction::Pause)));
    assert!(clock.allow(1, DebounceAction::OpenInfo));
    assert!(clock.allow(1, DebounceAction::SaveDetails));
    assert!(clock.allow(1, DebounceAction::RemoveHistoryTimer));
    let markers: [&dyn Fn(&mut DebounceClock); 7] = [
        &|clock| clock.mark_used(1, DebounceAction::Transition(TimerAction::Pause)),
        &|clock| clock.mark_used(1, DebounceAction::OpenInfo),
        &|clock| clock.mark_used(1, DebounceAction::SaveDetails),
        &|clock| clock.mark_used(1, DebounceAction::RemoveHistoryTimer),
        &|clock| clock.mark_creation_used(),
        &|clock| clock.mark_history_restore_prompt_used(),
        &|clock| clock.mark_history_restore_used(),
    ];
    for mark in markers {
        let (mut other_clock, _) = fake_clock();
        mark(&mut other_clock);
        assert!(other_clock.allow_pause_all());
    }
}
```

All pre-existing tests stay byte-unchanged.

## Step 4.2.8 — NEW `src/app/action_drain_pause_all_test_helpers.rs` (R12)

Sibling test-helper module (declared from `action_drain.rs`, Step 4.2.5) owning the LOCAL
in-memory fixtures (the `app_state` test helpers are unreachable from this module — same
situation as `action_drain_history_tests.rs`). Content contract (≈70 lines; keep each fn
≤15 lines):

The file starts with EXACTLY these imports (mirroring `action_drain_history_tests.rs` —
`use super::*;` reaches the parent `action_drain` module's items and its own imports,
which are visible to child modules; the rest are explicit):

```rust
//! Local in-memory fixtures for the Pause-all drain tests (compiled via `#[path]`
//! from `action_drain.rs`; the app_state test helpers are unreachable here).

use std::path::PathBuf;

use rusqlite::Connection;

use super::*;
use crate::app::app_state_sources::AppStateSources;
use crate::app::window_geometry::WindowGeometryStore;
use crate::domain::{EventKind, UnixSeconds};
use crate::persistence::{SettingsRepository, StoredTimer, TimerRepository, TimerTransition};
```

(`ActionDrain`, `AppState`, `InfoWindows`, `InitialTimeDraft`,
`HistoryRestoreDialogState`, `TabAction`, `TimerAction`, `OffsetSegments`,
`TimerDetailsUpdate` all arrive through `use super::*;` — do not re-import them.)

Exact helper functions — every one declared `pub(super)` (the sibling test module reaches
them through `super::pause_all_test_helpers::*;`):

- `pub(super) fn local_repository() -> TimerRepository` — `TimerRepository::new(Connection::open_in_memory().unwrap()).unwrap()`.
- `pub(super) fn local_sources(repository: TimerRepository) -> AppStateSources` — separate in-memory
  `SettingsRepository`, `WindowGeometryStore::new(settings)`, timezone `"Europe/Lisbon"`,
  `PathBuf::from("unused.sqlite3")` (copy the Task 4 pattern verbatim).
- `pub(super) fn local_state() -> AppState` — `AppState::new(local_sources(local_repository())).unwrap()`.
- `pub(super) fn create_running(state: &mut AppState, at: UnixSeconds) -> i64` —
  `state.create_timer(at, OffsetSegments { hours: 0, minutes: 0, seconds: 0 }).unwrap();`
  then return `state.active_timers_newest_first()[0].id()` (creation puts it first).
- `pub(super) fn pause_in_place(state: &mut AppState, timer_id: i64, at: UnixSeconds)` —
  `state.apply(TimerTransition { timer_id, action: TimerAction::Pause, at }).unwrap();`.
- `pub(super) fn stop_in_place(state: &mut AppState, timer_id: i64, at: UnixSeconds)` — same with
  `TimerAction::Stop`.
- `pub(super) fn running_ids(state: &AppState) -> Vec<i64>` —
  `state.running_timers().iter().map(StoredTimer::id).collect()`.
- `pub(super) fn active_ids(state: &AppState) -> Vec<i64>` — same over
  `active_timers_newest_first()`.
- `pub(super) fn event_kinds(state: &AppState, timer_id: i64) -> Vec<EventKind>` —
  `state.stored_timer_by_id(timer_id).unwrap().timer().events().iter().map(|event| event.kind()).collect()`.
- `pub(super) fn paused_event_count(state: &AppState, timer_id: i64) -> usize` —
  `event_kinds(state, timer_id).iter().filter(|kind| **kind == EventKind::Paused).count()`.

Do NOT modify `action_drain_history_tests.rs`.

## Step 4.2.9 — NEW `src/app/action_drain_pause_all_tests.rs` (R12 — three named tests)

Header imports (exact): `use super::*;` (brings `ActionDrain`, `AppState`, `TabAction`,
`TimerAction`, `InfoWindows`, `InitialTimeDraft`, `HistoryRestoreDialogState`,
`OffsetSegments`, `TimerTransition`, `StoredTimer` from the parent module) +
`use super::pause_all_test_helpers::*;` + `use crate::domain::{EventKind, TimerState};`
(NOT covered by the parent glob — `action_drain.rs` does not import them). Each test
constructs the full
four-field `ActionDrain` literal locally (real `InfoWindows::default()`,
`InitialTimeDraft::default()`, `HistoryRestoreDialogState::default()`) — do NOT add a
multi-arg drain-construction helper (max-args rule; ActionDrain is the param object).

1. `pause_all_batch_pauses_only_running_and_persists_each_pause` — exact test name as
   required by spec R12. Body (≤50 lines):
   - `local_state()`; `create_running` three timers at `UnixSeconds::new(1_700_000_000)`,
     `..._100`, `..._200` → ids A < B < C (ascending creation).
   - `pause_in_place(B)` at `..._300`; snapshot `event_kinds(B)` BEFORE the batch.
   - Build the action vector FROM `running_ids(&state)` in slice order (this proves the
     R3 batch contract at drain level):

     ```rust
     let actions: Vec<TabAction> = running_ids(&state)
         .iter()
         .map(|&timer_id| TabAction::Apply {
             timer_id,
             action: TimerAction::Pause,
         })
         .collect();
     ```

   - Drain; assert `repaint_required` is `true`; `running_ids` empty;
     `state.has_running_timers()` false; `active_ids` == `[C, B, A]` (order unchanged
     newest-first); `event_kinds(B)` equals the pre-snapshot exactly; `paused_event_count`
     == 1 for A and for C.

2. `empty_pause_all_batch_is_noop` — create one timer, `pause_in_place` it, create a
   second and `stop_in_place` it; snapshot `active_ids`, visible stopped ids and both
   `event_kinds`; drain `Vec::new()`; assert `false` result and byte-identical
   ids/events, zero running. Then, in the SAME test, `local_state()` fresh (completely
   empty), drain an empty vector, assert `false` — the R12 "completely empty state"
   case without a second large test.

3. `stale_pause_after_stop_reloads_and_batch_continues` — create two RUNNING timers A, B;
   drain exactly `[Stop(A), Pause(A), Pause(B), Pause(B)]` in that order; assert A is
   `TimerState::Stopped` with `paused_event_count(A) == 0`, B is Paused with
   `paused_event_count(B) == 1`, and processing continued after both invalid Pause
   attempts (proves error/reload/continue, NOT a silent no-op).

## Step 4.2.10 — NEW `src/app/action_drain_repaint_test_helpers.rs` (R22)

Nested helper declared from the repaint test FILE (spec R22). Same local-fixture pattern
as Step 4.2.8 (own file, own copies; do not import the pause-all helper module); every
helper `pub(super)`; file starts with the same import block as Step 4.2.8
(`use super::*;` reaches the `repaint_tests` module's items, which include the
`action_drain` module's imports) plus these extra helpers:

- `pub(super) fn create_stopped(state: &mut AppState, at: UnixSeconds) -> i64` —
  `create_running` then `stop_in_place`; return the id.
- `pub(super) fn visible_stopped_ids(state: &AppState) -> Vec<i64>` — over `stopped_timers()`.
- `pub(super) fn local_details_update(timer_id: i64, name: &str) -> TimerDetailsUpdate` —
  `TimerDetailsUpdate { timer_id, name: name.to_string(), comment: String::new() }`.

Everything else mirrors Step 4.2.8.

## Step 4.2.11 — NEW `src/app/action_drain_repaint_tests.rs` (R22 — seven named tests)

File declares its helper:

```rust
#[cfg(test)]
#[path = "action_drain_repaint_test_helpers.rs"]
mod repaint_test_helpers;
```

and starts with the same exact import trio as Step 4.2.9 (`use super::*;` +
`use super::repaint_test_helpers::*;` + `use crate::domain::{EventKind, TimerState};`).
Seven tests, each ≤50 lines, each constructing the `ActionDrain` literal locally:

1. `accepted_create_and_apply_require_repaint` — drain
   `[CreateTimer { initial_segments: zero segments }]` → `true` and one RUNNING timer
   exists; then drain `[Apply { timer_id, action: TimerAction::Pause }]` → `true` and no
   RUNNING timer remains (each success performed its existing persisted mutation).
2. `rejected_create_and_stale_apply_do_not_require_repaint` — drain
   `[CreateTimer { initial_segments: OffsetSegments { hours: 0, minutes: 60, seconds: 0 } }]`
   → `false`, no timer exists (the draft is NOT reset — draft untouched); then
   `create_running` + `pause_in_place`, drain `[Apply { Pause same id }]` → `false` and
   `paused_event_count` unchanged (no unintended event).
3. `remove_and_restore_report_actual_acceptance` — two `create_stopped`; drain
   `[Remove(A)]` → `true`; drain `[Remove(A)]` again → `false`; drain
   `[RestoreRemovedHistoryTimers]` → `true` (pre-drain removed count 1) and temp empty;
   drain `[RestoreRemovedHistoryTimers]` again → `false`.
4. `open_info_never_requires_repaint` — `create_running`; drain `[OpenInfo(id)]` →
   `false` AND assert `windows.is_open(id)` is true (accepted session change does not
   alter the exclusion); drain `[OpenInfo(id)]` again → `false`; drain
   `[OpenInfo(unknown_id)]` → `false`.
5. `save_details_never_requires_repaint` — `create_running`; drain
   `[SaveTimerDetails { update: local_details_update(id, "Renamed") }]` → `false` AND the
   persisted name is now `Some("Renamed")` via `stored_timer_by_id` (success behavior
   intact); then drain `[SaveTimerDetails { update: local_details_update(unknown_id, "X") }]`
   → `false` and that timer's state unchanged (failure behavior intact).
6. `open_restore_dialog_never_requires_repaint` — `create_stopped` + drain
   `[Remove(id)]` + drain `[OpenHistoryRestoreDialog]` → `false` AND
   `dialog.is_open()` true; then a fresh `local_state()` with empty temp: drain
   `[OpenHistoryRestoreDialog]` → `false` AND dialog stays closed.
7. `empty_and_mixed_drains_combine_acceptance` — drain `Vec::new()` → `false`;
   drain `[OpenInfo(known), SaveTimerDetails(success), OpenHistoryRestoreDialog]` →
   `false` (all excluded/no-op); drain `[OpenInfo(known), Apply { Pause }]` (or one
   accepted Remove) → `true` and the later actions still drained; then drain an empty
   vector again → `false` — the drain-level no-self-loop witness (R21).

Shell request delivery, frame visibility and idle behavior are NOT asserted here
(R22: operator/static-wiring evidence only; no egui context in these tests).

## Step 4.2.12 — Container gate

1. `alpine-vm_vm_status` first.
2. Run the section 4 gate command with a generous timeout (e.g. 900000 ms).
3. Exit code 0 AND `ALL CHECKS PASSED` required. On failure: read
   `logs/checks/` outputs via `cat` on the VM (allowlisted prefix), fix only
   plan-deviations, re-run. If the failure is a structural deviation (e.g. a file over
   200 lines), STOP and report to the caller.
4. Verify the line-budget table from section 6 against the formatted files.

# PHASE 4.3 — Code Review & Simplification (code-reviewer ∥ code-simplifier)

1. code-reviewer: review the diff against this plan and spec R1–R24; deviations and
   errors go into `.kilo/plans/20261214-feedback-task5-review-fix.md`.
2. code-simplifier: simplification opportunities into
   `.kilo/plans/20261214-feedback-task5-simplify.md` (only where behavior-unchanged and
   cap-safe; anything extensive becomes a TODO escalation, never a silent rewrite).
3. Both MUST respect: no repaint/debounce redesign, no new style token, no test-name
   changes, no file-cap violations. If no fix is required, return "not required" to the
   caller.
4. Implementer applies approved fixes; any `src/` change re-runs the section 4 gate
   before 4.4. Max 3 cycles, then escalate to the caller.

# PHASE 4.4 — Documentation (docs-specialist)

Docs-only edits + the single code+docs commit. Scope limited to directly affected
material (spec R15/R23/R24).

1. `docs/egui-ui-conventions.md`:
   - **§6 REPLACE ENTIRELY** with the normative R23 substance (quote the five spec
     bullets verbatim: single post-render drain returning `repaint_required`; one
     immediate `ctx.request_repaint()` iff true; separate sole
     `request_repaint_after(TICK_INTERVAL_MS)` guarded by `has_running_timers()`;
     never request for OpenInfo/SaveTimerDetails/OpenHistoryRestoreDialog/rejected/
     stale/no-op/empty drain; no busy-loop invariant + clock discipline). Update the
     "Real examples" line to `src/app/tempus_deck_app.rs::update` (the TWO post-drain
     call sites) and keep the `has_running_timers` example. Replace the old Q1 sentence
     with: Q1 is addressed by the accepted-change immediate repaint; Windows operator
     confirmation PENDING (OP-T5-9); container evidence is not runtime proof.
   - §3: add the Running action-row bullet (initial-time row → gap → one
     `horizontal_wrapped` row `New timer` then `Pause all`, outside the scroll area;
     always rendered, disabled without RUNNING timers, never hidden).
   - §5: add the Pause-all independent global gate
     (`allow_pause_all`/`mark_pause_all_used`, 300 ms, never a sentinel key, independent
     of creation/Restore/per-timer gates) and add it to the mandatory pattern list; add
     the call-site example `src/app/pause_all_button.rs::show`.
   - §7: amend the fixed update-order line to "one action drain → one immediate
     `ctx.request_repaint()` iff the drain returned `repaint_required` → running-only
     250 ms cadence"; add a Pause-all note: NO new TabAction variant — the button queues
     one `Apply(Pause)` per click-time RUNNING id in ascending persisted-creation
     (`ORDER BY id`) slice order; per-Apply drain timestamps; stale/invalid Pause errors
     roll back only that timer's transaction and the drain continues.
   - §8: add real-example lines for `src/app/pause_all_button.rs` (untested renderer),
     `src/app/action_drain_pause_all_tests.rs` / `..._test_helpers.rs` and
     `src/app/action_drain_repaint_tests.rs` / `..._test_helpers.rs` (declared from
     `action_drain.rs`).
   - §9: update the Q1 gap entry to the "full amendment implemented; operator
     confirmation pending; do not patch during validation" wording.
2. `.agent/project-structure.md`: add the `pause_all_button.rs` entry; amend the
   `tabs.rs` line (wrapping action row), `debounce.rs` line (Pause-all gate),
   `action_drain.rs` line (bool `repaint_required` + the new `#[path]` declarations),
   and the `tempus_deck_app.rs` line (two post-drain repaint sites).
3. `.agent/project-info/architecture.md`: Data Flow item 4 gains the two-call-site
   arrangement and R18 classification; Working Notes: replace the repaint cadence rule
   with the amended two-site rule (no text left saying paused/stopped frames never
   request repaint WITHOUT qualifying the accepted-change immediate request); add
   Pause-all to the debounce rule; Q1 wording per R23 ("implemented; operator
   confirmation pending").
4. `.agent/project-info/context.md`: prepend a Task 5 4.2–4.4 entry (what was built,
   gate result, test count); set Q1 to "full amendment implemented; operator
   confirmation pending — Q1 stays OPEN"; add OP-T5-1..9 PENDING pointer to the 4.5a
   report; adjust Immediate Next Steps (operator checklist, then Task 6).
5. Code comments: only refresh the touched files' header doc comments if a behavior
   statement became stale (they were updated in 4.2); no broad comment pass
   (self-documenting-code rule).
6. If any `src/` file changed in this phase, re-run the section 4 gate BEFORE committing.
7. **Commit (section 3):** stage exactly the section 3 file list; message
   `feat(app): pause-all in the Running list with accepted-change repaint (Task 5)`.
   Run `git status` first and confirm no gitignored path (e.g. `logs/`) is staged.

# PHASE 4.5a — Front-end verification (frontend-specialist)

- Create `.kilo/plans/20261214-feedback-task5-frontend-verification.md`.
- Record PASS/FAIL with file/line or test-log evidence for V1–V26 and V27–V36 (GUI-only
  items remain PENDING operator evidence); add OP-T5-1..OP-T5-9 as PENDING.
- Q1 wording gate (R23): "full amendment implemented; operator confirmation pending" —
  never "fixed"/"closed" until OP-T5-9 Windows evidence; never claim OpenInfo/
  SaveDetails/dialog same-frame rendering (R20).
- Diffs between spec and implementation become fix items for the caller.

# PHASE 4.5b — Plan adherence (architector)

- Incorporate the 4.5a report; check this plan's adherence; write
  `.kilo/plans/20261214-feedback-task5-plan-adherence.md`; deviations that are
  unacceptable get a change proposal (new plan file), never a silent patch.

# PHASE 4.6 — Task completion (implementer)

1. Edit `.agent/todos/20261214/20261214-todo-1.md`: change the Task 5 heading to
   `### Task 5: "Pause all" button in the Running list [DONE]` — NOTHING else in the
   file changes (overwrite-prevention rule).
2. Artifact commit (section 3): stage the TODO file and the Task 5 `.kilo/plans/`
   artifacts (the 4.1a spec, this plan, 4.5a report, 4.5b report, and any 4.3 fix/
   simplify plans); message
   `docs(process): mark Task 5 [DONE] and track pause-all-q1 spec/plan/report artifacts`.
3. Verify `git status` is clean of this task's files (unrelated pending work stays).

---

## 7. Verification matrix — plan vs. original task

Original Task 5 = Pause-all button (placement, click-time RUNNING-only semantics,
state-valid disabled, debounced, persisted per-timer transitions) + approved FULL Q1 fix
(R17–R24). Mapping:

| Task requirement | Covered by |
|---|---|
| Button in Running tab near creation controls | R1 → Step 4.2.2/4.2.3 |
| Every RUNNING timer paused, others untouched | R3/R5 → Steps 4.2.2, 4.2.5, tests 4.2.9 |
| State-valid disabled without RUNNING timers | R2 → `pause_all_enabled` helper |
| Debounced like other actions | R7 → Steps 4.2.1, 4.2.7 |
| Persisted transitions per timer as usual | R4/R5 → existing `drain_apply` reused, test 4.2.9-1 |
| FULL Q1 fix (immediate post-drain repaint, R18 matrix, exclusions, no busy-loop) | R17–R21 → Steps 4.2.4/4.2.5 |
| egui-free accepted-change + Pause-all + debounce tests | R12/R13/R22 → Steps 4.2.7–4.2.11 |
| Docs: conventions repaint amendment, structure, architecture, context Q1 note | R23/R15 → Phase 4.4 |
| Container gate; caps/rules; no unrelated changes | R14/R24 → sections 5, 6, 12 |
| Operator evidence OP-T5-1..9 PENDING | R16 → Phases 4.5a/4.6 |

## 8. Prohibited in this task

- Implementing Q1-A1 or any repaint workaround beyond R17–R21.
- Changes to `app_state.rs`, `style.rs`, domain, persistence, `main.rs`, window helpers,
  `History` remove/restore behavior, window sizing, card restyle, Settings, dependency,
  schema/SQL, version, boot/exit.
- Creating TODO files for deferred fixes (report to caller instead — overwrite-prevention
  rule).
- Branch operations, version bump, push, changelog entries (Wave 6), README edits
  (Wave 6).
