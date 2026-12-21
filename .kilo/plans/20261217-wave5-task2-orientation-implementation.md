# Task 2 4.1b — Implementation Plan: Layout Orientation Applies to the Whole App

- **Workflow step:** Wave 5 Task 2, step 4.1b (implementation plan; step 4.2 executes it)
- **Date:** 2026-12-20
- **Executor:** implementer (junior, under 50% restriction — every structural, architectural and scope decision is already encoded here; if something cannot be built exactly as pinned, STOP and return to the planner, never decide locally)
- **Authority (read normatively, in order):**
  - `.agent/todos/20261209/20261209-todo-7-wave5-settings-hourly-rate.md` — **Task 2 only** ("Layout orientation applies to the whole app")
  - `.kilo/plans/20261217-wave5-task2-orientation-frontend-spec.md` (4.1a spec: R1–R12, V1–V12, OP-T2-1..6; §2.2 decisions DT2-1–DT2-3 closed by this plan)
  - `.agent/WORKFLOWS.md`, `.kilo/rules/*`, `docs/egui-ui-conventions.md` §10
- **Branch/version:** `feat/wave5-settings-hourly-rate`, Cargo package **0.4.0** (no version change in this task)
- **PLAN-ONLY step boundary:** this document creates no `src/` files, runs no gate, and commits nothing. It is AUTO-APPROVED by the user. The implementer executes §7 (ordered work items) in step 4.2.

---

## 1. Verified baseline (state of the world at planning time)

Line counts verified by reading every file in this planning session (the implementer MUST re-check with `wc -l` in the container before coding — spec R10):

| File | Lines now | Planned delta | Projected |
|---|---|---|---|
| `src/app/tempus_deck_app.rs` | 183 | +~4 (boot init `let`, drain literal field, scoped-block consume call, ctx param) | ~187 |
| `src/app/tempus_deck_app/window.rs` | 95 | +~15 (new `apply_orientation_switch` + import) | ~110 |
| `src/app/action_drain.rs` | 196 | +2 (import + field w/ one-line doc) | ~198 |
| `src/app/action_drain/settings.rs` | 41 | +~11 (import, classification, success-arm lines, helper fn, 2 test-mod decls) | ~56 |
| `src/app/tabs.rs` | 175 | −~30 (card-list methods move out) +~5 (mod decl, import, field, settings field, doc edit) | ~148 |
| `src/app/tabs/card_lists.rs` | new | — | ~100 |
| `src/app/settings_tab.rs` | 91 | +~45 (orientation field, dispatch, horizontal form + column method) | ~140 |
| `src/app/action_drain/settings_tests.rs` | **200 (AT CAP)** | −~68 (helpers move out) +4 (literals) | ~136 |
| `src/app/action_drain/settings_test_helpers.rs` | new | — | ~80 |
| `src/app/action_drain/orientation_switch_tests.rs` | new | — | ~120 |
| `src/app/action_drain/settings_rate_tests.rs` | 110 | ±0 (import swap only) | 110 |
| `src/app/action_drain_history_tests.rs` | 138 | +4 (literals) | 142 |
| `src/app/action_drain_exit_tests.rs` | 107 | +2 (literals) | 109 |
| `src/app/action_drain_repaint_tests.rs` | 105 | +3 (literals) | 108 |
| `src/app/action_drain_repaint_extra_tests.rs` | 137 | +5 (literals) | 142 |
| `src/app/action_drain_pause_all_tests.rs` | 152 | +4 (literals) | 156 |
| `src/app/window_sizing.rs`, `window_sizing_tests.rs`, `src/main.rs`, `src/app/style.rs`, `src/app/timer_card.rs`, `src/app/settings_choice_controls.rs`, `src/app/settings_hourly_rate.rs`, `src/app/debounce/*`, `src/settings/*` | — | **UNTOUCHED** | — |

Other verified facts:

- `TempusDeckApp.orientation: WindowOrientation` exists but is hardcoded `Vertical` (`tempus_deck_app.rs:71`); `WindowOrientation` is the existing alias of `settings::LayoutOrientation` (`window_sizing.rs:11`). No second enum, no rename.
- `fit_window_to_content` is a **private** `fn` in the child module `tempus_deck_app/window.rs:34` — the parent cannot call it, so the switch-consume method must live IN that child (avoids widening visibility of `fit_window_to_content`; `pub(super)` on the NEW method only).
- `ActionDrain` is constructed as a struct literal in exactly **26 sites**: 1 production (`tempus_deck_app.rs:84`) + 25 test sites (4 `action_drain_history_tests.rs`, 2 `action_drain_exit_tests.rs`, 4 `action_drain/settings_tests.rs`, 3 `action_drain/settings_rate_tests.rs`, 5 `action_drain_repaint_extra_tests.rs`, 4 `action_drain_pause_all_tests.rs`, 3 `action_drain_repaint_tests.rs`). Adding a field requires adding one line to every literal (same precedent as Task 1's `settings_session`/`exit_behavior` fields).
- `action_drain/settings_tests.rs` is exactly **200 lines** — it cannot accept one more line. The R9 orientation tests therefore require the cap-forced extraction pinned in §4 step 2 (the task prompt allows "no new test files **unless cap-forced**").
- `drain_settings_update` (`action_drain/settings.rs`) takes `update` **by value** into `app_state.update_settings(update)`; the orientation value must be copied out BEFORE the move (same pattern as the existing `updates_defaults` `matches!`).
- `TabView` has no orientation field today; `tabs.rs` renders fixed `ScrollArea::vertical()` lists and delegates Settings to `SettingsTabView` (fixed vertical form, 91 lines).
- Orientation debounce gate already exists: `allow_layout_orientation` / `mark_layout_orientation_used` (`debounce/settings.rs:39-47`). No new gate.
- `app_state.settings().layout_orientation()` is the cached accessor used by `with_state` already (for hourly defaults, `tempus_deck_app.rs:63`).
- `launch_size` fallback is the VERTICAL formula with `screen: None` (`window_sizing.rs:86-97`) and `main.rs::initial_window_size` uses it — both stay frozen (R1).
- Two existing repaint sites in the shell (`tempus_deck_app.rs:159-169`); the orientation path reuses the drain's `repaint_required` classification and adds none (R3).
- Git state verified: branch `feat/wave5-settings-hourly-rate`; working tree has exactly ONE untracked file — `.kilo/plans/20261217-wave5-task2-orientation-frontend-spec.md` (the 4.1a spec, committed at step 4.6, **NOT** staged by Task 2's commits) plus this plan file (also a 4.6 artifact).
- Gate: `scripts/dev-checks.sh` runs `cargo fmt --check`, `check --locked`, `test --locked`, `clippy --locked -- -D warnings` (lib target, no `--all-targets` — known gap, do not fix here). MCP caveat: cargo stderr may be missing from captured VM output — the **exit code is authoritative**; logs under `logs/checks/` (gitignored).

---

## 2. DT2-1 / DT2-2 / DT2-3 — PINNED (mandatory 4.1b outputs)

The spec's recommended options are adopted; each was checked against the actual code for contradictions. None found.

### DT2-1 — Settings-tab horizontal arrangement: **recommended option adopted**

- **Horizontal:** `egui::ScrollArea::both()` containing ONE `horizontal_wrapped` row of **self-contained vertical section columns** inside `settings_tab.rs::show_horizontal_form`. Column composition and order (left-to-right = Task 1 R1 top-to-bottom reading order; About right-most/last):
  1. Time display
  2. Layout
  3. Exit behavior
  4. Hourly rate
  5. Error row — **only when `session.error()` is `Some`**, as its own narrow column between Hourly rate and About (reading order preserved)
  6. About (right-most/last)
- Each content column is wrapped in `row.vertical(|column| ...)` and pinned to `column.set_min_width(style::CARD_WIDTH_TARGET);` (frozen 520 token reused — **no new token**, R6). This uniform width bounds the hourly symbol editor's `desired_width(ui.available_width())` and keeps columns readable; the row wraps onto further lines when columns exceed the width (that is what `horizontal_wrapped` is for).
- **Inner wrapping of the hourly section:** unchanged — `SettingsHourlyRateView::render` is called as-is inside its column (mode checkbox, conditional symbol/rate editors and Save button stack vertically; its rows wrap naturally within the column). No edit to `settings_hourly_rate.rs`.
- The tab selector row (Running | History | Settings) stays outside every Settings container — it already does (`tabs.rs::show_selector_row` runs before tab dispatch); no change needed, only documented.
- **Vertical:** the existing Task 1 vertical `ScrollArea::vertical()` form is kept **byte-identical** — it becomes `show_vertical_form` with the exact current body of `show`.
- No content, label, control, gate, draft, error-row, or About-last change in either orientation.

### DT2-2 — Orientation-switch transport: **recommended option adopted**

- New **parent-public field** on `ActionDrain` (all fields are `pub`, matching the existing param-object style):

  ```rust
  /// Accepted `SettingsUpdate::LayoutOrientation` reported to the shell;
  /// `Some(new)` only after the complete dual save succeeds, else `None`.
  pub orientation_switch: Option<WindowOrientation>,
  ```

- Initialized `None` at EVERY construction site (fresh `ActionDrain` per frame in production ⇒ "consumed and reset per drain" is satisfied by construction).
- Set to `Some(new)` **only** in the settings **success** path (`action_drain/settings.rs`), alongside the existing exit-copy/error/reconcile handling.
- Consumed by the shell immediately after `drain.drain` returns: `tempus_deck_app/window.rs::apply_orientation_switch(&mut self, ctx, Option<WindowOrientation>)` assigns `self.orientation` then calls the existing `fit_window_to_content(ctx)` **exactly once**.
- Contradiction check: this requires one added line in 26 struct literals (mechanical, Task 1 precedent) and `action_drain.rs` grows 196 → ~198 (fits). The alternative "drain outcome struct" would change `drain`'s `bool` return — explicitly forbidden by the spec; the `&mut self.orientation` alternative would hand a shell field to the drain — rejected.

### DT2-3 — Horizontal card-list container: **recommended option adopted**

- `egui::ScrollArea::both()` containing ONE **non-wrapped** `scroll_ui.horizontal` row of the SAME cards (Running: `active_timers_newest_first()`; History: `stopped_timers()`), matching the frozen `horizontal_content_size` / `row_width(count)` formulas exactly. `horizontal_wrapped` card rows are rejected (they contradict both frozen estimates — spec §2.1.5).
- **Empty-state labels pinned:** `"No active timers."` / `"No stopped timers."` render INSIDE the scroll container in BOTH orientations (matches today's vertical behavior; in Horizontal the label appears inside the both-axes area, no row is built).
- Creation input row, `New timer`/`Pause all` action row, and the conditional `Restore` row (+ its `HISTORY_ACTION_SPACING` gap) stay OUTSIDE every scroll container in both orientations — they already are, and the dispatch below keeps them before the container call.
- Contradiction check: none — the extraction `tabs/card_lists.rs` is the R10-sanctioned answer to the `tabs.rs` cap.

---

## 3. Component contracts (spec §3 mapping)

| File | Task 2 responsibility |
|---|---|
| `src/app/tempus_deck_app.rs` | `with_state` initializes `orientation` from the cached settings; `drain_actions` gains `ctx` and, in a scoped block, captures `(repaint_required, drain.orientation_switch)` and calls `apply_orientation_switch` after the drain borrow ends. No other change. |
| `src/app/tempus_deck_app/window.rs` | New `pub(super) fn apply_orientation_switch` — the ONLY runtime mutation of `self.orientation` + the single non-boot `fit_window_to_content` call site. `fit_window_to_content` itself untouched. |
| `src/app/action_drain.rs` | The DT2-2 field + its import. Nothing else. |
| `src/app/action_drain/settings.rs` | Copy the orientation out of the update before the move; on success set `self.orientation_switch`; new free fn `orientation_update_of`; two new `#[path]` test-mod declarations. |
| `src/app/tabs.rs` | `TabView.orientation` field (read-only copy of the shell field), `mod card_lists;`, per-list dispatch calls, Settings orientation pass-through. |
| `src/app/tabs/card_lists.rs` | NEW private child of `tabs`: per-orientation card-list containers + `CardList` enum + egui-free empty-label test. |
| `src/app/settings_tab.rs` | Orientation field + DT2-1 dispatch (vertical byte-identical / horizontal column row). |
| Tests | 4 new drain tests in `orientation_switch_tests.rs`; helpers extracted to `settings_test_helpers.rs`; `window_sizing_tests.rs` UNTOUCHED (no new pure sizing decision exists — R8). |

---

## 4. Ordered work items (execute in step 4.2, in this exact order)

> Working rule throughout: re-check `wc -l` on every touched file before coding; keep every `src/` file ≤200 lines, bodies ≤50 lines, nesting ≤2, ≤2 method params, private-by-default, single-section boolean conditions, no commented-out code, no magic numbers. Never compress unrelated code, delete tests, or widen visibility beyond the pinned `pub(super)`/`pub` field.

### Step 1 — Drain transport field + settings classification + all 26 literal sites

1. `src/app/action_drain.rs`:
   - Add import (after the existing `use` block): `use super::window_sizing::WindowOrientation;`
   - Add to the `ActionDrain` struct, after `pub exit_behavior:`:
     ```rust
     /// Accepted `SettingsUpdate::LayoutOrientation` reported to the shell;
     /// `Some(new)` only after the complete dual save succeeds, else `None`.
     pub orientation_switch: Option<WindowOrientation>,
     ```
2. `src/app/action_drain/settings.rs` — rewrite the impl block exactly:
   ```rust
   pub(super) fn drain_settings_update(&mut self, update: SettingsUpdate) -> bool {
       let updates_defaults = matches!(update, SettingsUpdate::HourlyRateDefaults(_));
       let orientation_update = orientation_update_of(&update);
       let outcome = self.app_state.update_settings(update);
       match outcome {
           Ok(()) => {
               self.handle_settings_success(updates_defaults);
               self.orientation_switch = orientation_update;
           }
           Err(error) => self.handle_settings_failure(error),
       }
       true
   }
   ```
   plus, below the impl block (free fn, private):
   ```rust
   /// The orientation carried by a layout update; reported to the shell only
   /// after the full dual save succeeds.
   fn orientation_update_of(update: &SettingsUpdate) -> Option<WindowOrientation> {
       match update {
           SettingsUpdate::LayoutOrientation(orientation) => Some(*orientation),
           _ => None,
       }
   }
   ```
   and add the import `use super::super::window_sizing::WindowOrientation;` at the top.
   (`handle_settings_success` keeps its single `updates_defaults` parameter — max-args rule holds.)
3. Add `orientation_switch: None,` as the LAST field of **all 26** `ActionDrain {` struct literals (1 prod in `tempus_deck_app.rs::drain_actions`, 25 test sites listed in §1). No other edit in the test files yet.
4. Sanity checkpoint: this state alone must compile in the container (`docker compose -f /multi-time-counter/docker-compose.yml run --rm rust sh -c "cargo check --locked"`) — permitted intermediate check, NOT the gate.

### Step 2 — Cap-forced test reorganization + the four R9 drain tests

`action_drain/settings_tests.rs` is at exactly 200 lines, so R9's "extend settings_tests.rs, no new file" is cap-forced into the extraction below (sanctioned by spec R10; the task brief allows "no new test files unless cap-forced").

1. Create `src/app/action_drain/settings_test_helpers.rs` — move the six `pub(super)` helper fns VERBATIM from `settings_tests.rs` (lines 19–86): `all_updates`, `assert_update_applied`, `failing_settings_state`, `rated_state`, `rate_snapshot` — with their doc header:
   ```rust
   //! Shared fixtures for the `#[path]` children of `action_drain/settings.rs`
   //! (cap-forced extraction from `settings_tests.rs`; mirrors
   //! `pause_all_test_helpers.rs`). Real in-memory SQLite.
   ```
   Visibility: `pub(super)` exactly as today (visible to the sibling `#[path]` children of `settings.rs`).
2. `src/app/action_drain/settings.rs` — declare it (bottom of file, after the existing test-mod declarations):
   ```rust
   #[cfg(test)]
   #[path = "settings_test_helpers.rs"]
   mod settings_test_helpers;
   ```
3. `src/app/action_drain/settings_tests.rs` — delete the six helper fns; replace their uses with `use super::settings_test_helpers::{all_updates, assert_update_applied, failing_settings_state, rated_state, rate_snapshot};` (keep the still-needed `use rusqlite::Connection;` for the failure test's `expected_connection`). Do NOT alter any test body or assertion.
4. `src/app/action_drain/settings_rate_tests.rs` — swap `use super::settings_tests::{rate_snapshot, rated_state};` → `use super::settings_test_helpers::{rate_snapshot, rated_state};`. Nothing else.
5. Create `src/app/action_drain/orientation_switch_tests.rs` — the four R9 tests, declared in `settings.rs` as:
   ```rust
   #[cfg(test)]
   #[path = "orientation_switch_tests.rs"]
   mod orientation_switch_tests;
   ```
   Test file skeleton (bodies pinned; reuse the helper imports exactly as `settings_rate_tests.rs` does):
   - Header doc: `//! Orientation-switch reporting tests (Task 2 R9): the drain reports the accepted `LayoutOrientation` switch exactly once, only on success, and never touches timers or other fields.` Third `#[path]` child of `action_drain/settings.rs` (cap-forced split).`
   - Imports: mirror `settings_rate_tests.rs` (`use super::super::pause_all_test_helpers::{create_running, event_kinds, local_state, running_ids}; use super::super::*; use super::settings_test_helpers::failing_settings_state; use super::*;` plus `crate::settings::{ExitBehavior, LayoutOrientation, SettingsUpdate}` and `crate::domain::UnixSeconds`).
   - Each test builds the drain literal with `orientation_switch: None` (all seven fields).
   - **T1 `accepted_orientation_update_reports_switch_and_requires_repaint`:** `local_state()`; capture `running_ids`/`event_kinds` before; drain `[UpdateSettings(LayoutOrientation(Horizontal))]`; assert drain returned `true`; `drain.orientation_switch == Some(LayoutOrientation::Horizontal)`; `drain.app_state.settings().layout_orientation() == Horizontal`; ids and event kinds unchanged; second `drain(Vec::new())` returns `false`.
   - **T2 `failed_orientation_update_preserves_value_and_reports_no_switch`:** `failing_settings_state()`; drain `[UpdateSettings(LayoutOrientation(Horizontal))]`; assert returned `true` (error presentation needs the follow-up frame, R2); `drain.orientation_switch == None`; cached orientation still `Vertical`; `drain.settings_session.error().is_some()`.
   - **T3 `non_orientation_update_reports_no_switch`:** `local_state()`; drain `[UpdateSettings(HourlyRateMode(true))]`; returned `true`; `drain.orientation_switch == None`.
   - **T4 `queued_orientation_and_exit_updates_drain_in_order`:** `local_state()`; one drain call with `[UpdateSettings(LayoutOrientation(Horizontal)), UpdateSettings(ExitBehavior(StopAll))]`; assert `drain.orientation_switch == Some(Horizontal)`, exit copy refreshed to `StopAll`, error cleared; then on the SAME drain a second call with `[UpdateSettings(LayoutOrientation(Vertical))]` reports `Some(Vertical)` (last accepted orientation wins).

### Step 3 — Shell boot orientation init + post-drain consume-and-fit

1. `src/app/tempus_deck_app.rs`:
   - In `with_state`, after the `settings_session` binding, add:
     ```rust
     let orientation = app_state.settings().layout_orientation();
     ```
     and replace the struct field init `orientation: WindowOrientation::Vertical,` with `orientation,` (two-arg signature kept — R1/V1).
   - Replace `drain_actions` exactly (the scoped block is REQUIRED: `drain` holds `&mut` reborrows of shell fields and must be dropped before `self` is used again):
     ```rust
     fn drain_actions(&mut self, ctx: &egui::Context, actions: Vec<TabAction>) -> bool {
         let (repaint_required, orientation_switch) = {
             let mut drain = ActionDrain {
                 app_state: &mut self.app_state,
                 initial_time_draft: &mut self.initial_time_draft,
                 info_windows: &mut self.info_windows,
                 history_restore_dialog: &mut self.history_restore_dialog,
                 settings_session: &mut self.settings_session,
                 exit_behavior: &mut self.exit_behavior,
                 orientation_switch: None,
             };
             let repaint_required = drain.drain(actions);
             (repaint_required, drain.orientation_switch)
         };
         self.apply_orientation_switch(ctx, orientation_switch);
         repaint_required
     }
     ```
   - Update the `update` call site: `let repaint_required = self.drain_actions(ctx, actions);` (no line-count change).
   - Update the module doc header's first paragraph minimally to mention boot orientation init and the post-drain orientation switch (self-documenting; ±1 line).
2. `src/app/tempus_deck_app/window.rs`:
   - Extend the import to include `WindowOrientation`:
     `use crate::app::window_sizing::{constrain_size, content_size, minimum_size, SizeConstraints, TimerCounts, WindowOrientation};`
   - Add after `fit_window_to_content` (comment exactly):
     ```rust
     /// Task 2 (spec R2): the ONLY runtime mutation of the shell orientation
     /// and the single non-boot fit site — consume the drain's accepted
     /// orientation-switch report once, then fit through the frozen hook.
     pub(super) fn apply_orientation_switch(
         &mut self,
         ctx: &egui::Context,
         switch: Option<WindowOrientation>,
     ) {
         if let Some(orientation) = switch {
             self.orientation = orientation;
             self.fit_window_to_content(ctx);
         }
     }
     ```
   - Everything else in `window.rs` (`apply_initial_window_size_once`, `capture_geometry_snapshot`, `monitor_screen`, `send_constrained_size`, `timer_counts`) is UNTOUCHED (R3/R7/V3).

### Step 4 — Whole-app arrangement dispatch: `tabs.rs` + new `tabs/card_lists.rs`

1. Create `src/app/tabs/card_lists.rs` (private child of `tabs`) with EXACTLY this shape:
   ```rust
   //! Card-list containers dispatched by the shell orientation (Task 2 R4):
   //! `Vertical` keeps the existing stacked `ScrollArea::vertical` lists,
   //! `Horizontal` renders the SAME cards in ONE non-wrapped row inside
   //! `ScrollArea::both` (DT2-3). Empty-state labels stay inside the scroll
   //! container in both orientations; creation/action/Restore rows are
   //! rendered by `tabs.rs` before these methods run, so they stay outside
   //! every container (R4).

   use eframe::egui;

   use super::timer_card::TimerCard;
   use super::window_sizing::WindowOrientation;
   use super::TabView;
   use crate::persistence::StoredTimer;

   /// Which stored list a card container renders; owns the per-list empty label.
   #[derive(Clone, Copy)]
   enum CardList {
       Active,
       Stopped,
   }

   impl CardList {
       fn empty_label(self) -> &'static str {
           match self {
               CardList::Active => "No active timers.",
               CardList::Stopped => "No stopped timers.",
           }
       }
   }

   impl<'a> TabView<'a> {
       pub(super) fn show_active_card_list(&mut self, ui: &mut egui::Ui) {
           self.show_card_list(ui, CardList::Active);
       }

       pub(super) fn show_stopped_card_list(&mut self, ui: &mut egui::Ui) {
           self.show_card_list(ui, CardList::Stopped);
       }

       /// Orientation dispatch (R4): same cards, same order, different container.
       fn show_card_list(&mut self, ui: &mut egui::Ui, list: CardList) {
           match self.orientation {
               WindowOrientation::Vertical => self.show_stacked_cards(ui, list),
               WindowOrientation::Horizontal => self.show_card_row(ui, list),
           }
       }

       /// Vertical arrangement, unchanged from the pre-Task 2 rendering.
       fn show_stacked_cards(&mut self, ui: &mut egui::Ui, list: CardList) {
           egui::ScrollArea::vertical().show(ui, |scroll_ui| {
               self.render_cards(scroll_ui, list);
           });
       }

       /// DT2-3: ONE non-wrapped card row inside a both-axes scroll area; when
       /// the row width exceeds the capped window it scrolls horizontally
       /// without height growth (R8, OP-T2-5).
       fn show_card_row(&mut self, ui: &mut egui::Ui, list: CardList) {
           egui::ScrollArea::both().show(ui, |scroll_ui| {
               scroll_ui.horizontal(|row_ui| {
                   self.render_cards(row_ui, list);
               });
           });
       }

       fn render_cards(&mut self, ui: &mut egui::Ui, list: CardList) {
           let stored_timers = self.timers_of(list);
           if stored_timers.is_empty() {
               ui.label(list.empty_label());
               return;
           }
           for stored_timer in stored_timers {
               let mut card = TimerCard {
                   stored_timer,
                   now: self.now,
                   segment_visibility: self.app_state.settings().segment_visibility(),
                   debounce: &mut *self.debounce,
                   actions: &mut *self.actions,
               };
               card.show(ui);
           }
       }

       /// Reads through the `&'a AppState` field so the returned slice's
       /// lifetime is independent of the `&mut self` borrow (same borrow
       /// structure as the pre-Task 2 `render_cards` call sites).
       fn timers_of(&self, list: CardList) -> &'a [StoredTimer] {
           match list {
               CardList::Active => self.app_state.active_timers_newest_first(),
               CardList::Stopped => self.app_state.stopped_timers(),
           }
       }
   }

   #[cfg(test)]
   mod tests {
       use super::CardList;

       #[test]
       fn empty_labels_match_the_pinned_texts() {
           assert_eq!(CardList::Active.empty_label(), "No active timers.");
           assert_eq!(CardList::Stopped.empty_label(), "No stopped timers.");
       }
   }
   ```
   Borrow-critical detail (do NOT "simplify"): `timers_of` must be a method on `TabView<'a>` returning `&'a [StoredTimer]` so the card loop can then mutably borrow `self.debounce`/`self.actions`; reading the slice through a `&TabView` helper would tie its lifetime to `self` and fail to compile.
2. `src/app/tabs.rs`:
   - Module doc header: update to state that card-list containers live in the private child `card_lists` and are dispatched per orientation (Task 2 R4); selector/creation/action/Restore rows stay outside every container.
   - Add `mod card_lists;` immediately after the doc header, before the `use` block (same placement style as `tempus_deck_app.rs`).
   - Add `use super::window_sizing::WindowOrientation;`; DELETE now-unused `use super::timer_card::TimerCard;` and `use crate::persistence::StoredTimer;`.
   - `TabView` gains (after `pub selected:`):
     ```rust
     pub orientation: WindowOrientation,
     ```
   - Replace `render_running_tab` body with:
     ```rust
     fn render_running_tab(&mut self, ui: &mut egui::Ui) {
         self.show_creation_controls(ui);
         self.show_active_card_list(ui);
     }
     ```
   - Replace `render_history_tab` body with:
     ```rust
     fn render_history_tab(&mut self, ui: &mut egui::Ui) {
         self.show_restore_controls(ui);
         self.show_stopped_card_list(ui);
     }
     ```
   - DELETE `render_active_cards` and `render_cards` (moved into `card_lists.rs`).
   - In `render_settings_tab`, add one field to the `SettingsTabView` literal: `orientation: self.orientation,`.
   - `show_selector_row`, `show_creation_controls`, `show_running_action_row`, `show_new_timer_button`, `show_restore_controls`, `render_settings_tab` bodies otherwise UNTOUCHED.

### Step 5 — Settings tab DT2-1 dispatch (`settings_tab.rs`)

1. Add `use super::window_sizing::WindowOrientation;` and the field `pub orientation: WindowOrientation,` (after `pub app_state:`).
2. Update the module doc header to state both arrangements (vertical Task 1 form byte-identical; horizontal = DT2-1 column row).
3. Replace `show` and add the three methods EXACTLY:
   ```rust
   pub fn show(&mut self, ui: &mut egui::Ui) {
       match self.orientation {
           WindowOrientation::Vertical => self.show_vertical_form(ui),
           WindowOrientation::Horizontal => self.show_horizontal_form(ui),
       }
   }

   /// Task 1 vertical form, byte-identical (DT2-1).
   fn show_vertical_form(&mut self, ui: &mut egui::Ui) {
       egui::ScrollArea::vertical().show(ui, |scroll| {
           self.render_time_display_section(scroll);
           scroll.add_space(style::SETTINGS_SECTION_SPACING);
           self.render_layout_section(scroll);
           scroll.add_space(style::SETTINGS_SECTION_SPACING);
           self.render_exit_behavior_section(scroll);
           scroll.add_space(style::SETTINGS_SECTION_SPACING);
           self.render_hourly_rate_section(scroll);
           self.render_error_row_if_present(scroll);
           scroll.add_space(style::SETTINGS_SECTION_SPACING);
           self.render_about_section(scroll);
       });
   }

   /// DT2-1 horizontal arrangement: ONE horizontal_wrapped row of
   /// self-contained vertical section columns inside `ScrollArea::both`,
   /// fixed reading order = Task 1 R1 top-to-bottom, About right-most/last.
   /// Every column is at least CARD_WIDTH_TARGET wide (frozen token reuse,
   /// no new token); the row wraps when columns exceed the width.
   fn show_horizontal_form(&mut self, ui: &mut egui::Ui) {
       egui::ScrollArea::both().show(ui, |scroll| {
           scroll.horizontal_wrapped(|row| {
               self.show_horizontal_columns(row);
           });
       });
   }

   /// The six DT2-1 columns at nesting depth ≤ 2 (max-depth rule).
   fn show_horizontal_columns(&mut self, row: &mut egui::Ui) {
       row.vertical(|column| {
           column.set_min_width(style::CARD_WIDTH_TARGET);
           self.render_time_display_section(column);
       });
       row.vertical(|column| {
           column.set_min_width(style::CARD_WIDTH_TARGET);
           self.render_layout_section(column);
       });
       row.vertical(|column| {
           column.set_min_width(style::CARD_WIDTH_TARGET);
           self.render_exit_behavior_section(column);
       });
       row.vertical(|column| {
           column.set_min_width(style::CARD_WIDTH_TARGET);
           self.render_hourly_rate_section(column);
       });
       self.render_horizontal_error_column(row);
       row.vertical(|column| {
           column.set_min_width(style::CARD_WIDTH_TARGET);
           self.render_about_section(column);
       });
   }

   fn render_horizontal_error_column(&mut self, row: &mut egui::Ui) {
       if self.session.error().is_none() {
           return;
       }
       row.vertical(|column| {
           column.set_min_width(style::CARD_WIDTH_TARGET);
           self.render_error_row_if_present(column);
       });
   }
   ```
   All existing section renderers, `choice_controls`, `render_error_row_if_present`, `render_about_section`, and `section_label` stay UNTOUCHED. Note: `show_horizontal_form`/`show_horizontal_columns` must NOT take `self` closures as arguments (the borrow would conflict) — the pinned structure above avoids it.
4. `src/app/settings_tab.rs` must remain ≤200 lines; if the pinned shape lands over 200 (it projects ~140), STOP — do not improvise an extraction.

### Step 6 — Static self-verification (before the gate)

Run these read-only checks and confirm each (fix nothing silently — a mismatch is a STOP condition):

- `rg -n "fit_window_to_content" src/app` → exactly: the definition (`window.rs`), the `apply_initial_window_size_once` fallback call, and the call inside `apply_orientation_switch`. No other site (V3).
- `rg -n "request_repaint" src/app/tempus_deck_app.rs` → exactly the two existing sites (R3).
- `rg -n "WindowOrientation::Vertical" src/app/tempus_deck_app.rs` → zero hits (no hardcoded boot orientation, V1).
- `rg -n "orientation_switch" src` → field decl, `drain_settings_update` success arm, the 26 literal inits, the drain_actions capture, `apply_orientation_switch` — and nothing else.
- `git diff --stat src/app/style.rs src/main.rs src/app/window_sizing.rs src/app/window_sizing_tests.rs src/app/timer_card.rs src/app/settings_hourly_rate.rs src/app/debounce src/settings` → EMPTY (V6/V7/V8; `window_sizing_tests.rs` has NO additions — R8: no new pure sizing decision exists in this task).
- `rg -n "mod card_lists|mod settings_test_helpers|mod orientation_switch_tests" src` → one declaration each, in `tabs.rs` / `action_drain/settings.rs`.

### Step 7 — Commits (meaningful messages; no push; no amend)

Read `.gitignore`, then run `git status --porcelain` before EACH commit. Stage ONLY the files listed per commit. NEVER stage `.kilo/plans/*.md` (the 4.1a spec and this plan are committed at step 4.6) and never `logs/checks/` or `dist/`.

- **Commit A** — drain transport + boot init + consume-and-fit + tests:
  - Files: `src/app/tempus_deck_app.rs`, `src/app/tempus_deck_app/window.rs`, `src/app/action_drain.rs`, `src/app/action_drain/settings.rs`, `src/app/action_drain/settings_tests.rs`, `src/app/action_drain/settings_rate_tests.rs`, `src/app/action_drain/settings_test_helpers.rs` (new), `src/app/action_drain/orientation_switch_tests.rs` (new), `src/app/action_drain_history_tests.rs`, `src/app/action_drain_exit_tests.rs`, `src/app/action_drain_repaint_tests.rs`, `src/app/action_drain_repaint_extra_tests.rs`, `src/app/action_drain_pause_all_tests.rs`
  - Message: `feat(settings): boot orientation init and drain-reported orientation switch`
- **Commit B** — whole-app arrangement:
  - Files: `src/app/tabs.rs`, `src/app/tabs/card_lists.rs` (new), `src/app/settings_tab.rs`
  - Message: `feat(layout): render running, history and settings in the chosen orientation`
- **Contingency commit C** (only if the gate in Step 8 fails after A+B): fixes as a new commit `fix(wave5): resolve Task 2 gate findings` — never amend, never force.

### Step 8 — Implementation gate (exactly once; the ONLY allowed failure-recovery loop is fmt-only)

1. Call the `alpine-vm_vm_status` MCP tool FIRST (must report running/SSH-reachable).
2. Run EXACTLY:
   ```text
   docker compose -f /multi-time-counter/docker-compose.yml run --rm rust sh scripts/dev-checks.sh
   ```
   via the `alpine-vm_vm_run_command` MCP tool. Required: **exit code 0** and `ALL CHECKS PASSED` (fmt-check, locked check, all tests, clippy). Host Cargo is PROHIBITED. Exit code is authoritative even if stderr is missing from the captured VM output (logs under `logs/checks/`).
3. If ONLY `cargo fmt --check` fails: run once `docker compose -f /multi-time-counter/docker-compose.yml run --rm rust sh -c "cargo fmt"` (documented fallback, Wave 4 Task 2 precedent), then re-run the gate. Any other failure: fix in `src/` (still within this plan's boundaries), create Commit C, and re-run the gate once.
4. Container success is NEVER Windows GUI/resize/monitor evidence. OP-T2-1..6 stay PENDING.

---

## 5. Test plan summary (R8/R9)

| Suite | Action | Content |
|---|---|---|
| `src/app/action_drain/orientation_switch_tests.rs` (new, cap-forced) | 4 new tests T1–T4 | §4 Step 2 — accepted switch reported + cached value updated + timers untouched; failed save reports no switch + preserves value + records error; non-orientation update reports no switch; two queued updates drain in order with independent fields. |
| `src/app/action_drain/settings_test_helpers.rs` (new) | extraction only | six `pub(super)` fixture fns moved VERBATIM; no assertion changes. |
| `src/app/action_drain/settings_tests.rs` | literals only | existing 3 tests byte-identical in behavior; imports re-pointed. |
| `src/app/tabs/card_lists.rs` `#[cfg(test)]` | 1 new test | pinned empty-label texts (egui-free arrangement-decision test). |
| `src/app/window_sizing_tests.rs` | **UNTOUCHED** | R8: no new pure sizing decision is introduced; the switch decision lives in `window.rs` (egui-coupled). |
| All other suites | literal additions only | 25 `orientation_switch: None,` lines; zero behavior edits; suites remain authoritative and unweakened. |

No new test dependencies; no new test files beyond the two cap-forced ones above.

## 6. Requirements traceability (implementer's static obligations)

| Req | Where satisfied |
|---|---|
| R1 (boot init, launch sizing frozen) | Step 3.1 (`with_state`), Step 6 checks; `main.rs`/`window_sizing.rs` untouched |
| R2 (accepted switch + one fit; failure semantics) | Step 1 (`settings.rs` success-only set), Step 3.2 (`apply_orientation_switch`); failure sets nothing, `repaint_required` still `true` (drain returns `true` for every settings outcome — frozen Task 1 R17) |
| R3 (re-fit exclusivity, two repaint sites) | Step 6 static checks — only boot fallback + `apply_orientation_switch` call `fit_window_to_content`; no-op radio queues nothing (existing `settings_choice_controls.rs:89` `clicked() && !selected`) |
| R4 (whole-app arrangement, no forks) | Step 4 (`tabs.rs` + `card_lists.rs`), Step 5 (DT2-1); identical content/order/empty labels |
| R5 (gate reuse, renderer discipline) | No debounce change; renderers only queue `TabAction`s |
| R6 (zero new tokens) | `style.rs` untouched; only reuses `CARD_WIDTH_TARGET`, `SETTINGS_SECTION_SPACING`, `CARD_SPACING` |
| R7 (persistence/geometry unchanged) | No edit in `settings/*`, geometry pipeline, `on_exit` |
| R8 (sizing math frozen) | `window_sizing.rs` + its tests untouched |
| R9 (tests) | §5 table |
| R10 (caps/boundaries) | §1 projection table + pinned extractions + STOP rule |
| R11 (gate) | Step 8 |
| R12 (docs later, scope) | §7 below; TODO untouched; Tasks 3/4 untouched; no version/changelog/roadmap/brief change; no push |

## 7. Documentation handoff list for step 4.4 (executed LATER by the docs agent — NOT by the Task 2 implementer)

1. `docs/egui-ui-conventions.md` §10 (reserved Wave 5 hook paragraph): the hook is now CALLED once per accepted orientation change via `apply_orientation_switch` (boot fit path unchanged; exactly two fit call sites total); the per-orientation tab arrangements (vertical stacked lists unchanged; horizontal = one non-wrapped card row inside `ScrollArea::both`; Settings = DT2-1 column row with `CARD_WIDTH_TARGET` min-width columns); zero new tokens.
2. `.agent/project-info/architecture.md` Data Flow / §10 hook: orientation flow — cached boot init in `with_state` → renderer queues `SettingsUpdate::LayoutOrientation` behind the 300 ms gate → dual save (SQLite + portable file) → drain classifies `orientation_switch` → shell assigns `self.orientation` + `fit_window_to_content` once → the drain's follow-up frame re-renders all three tabs; geometry capture/clean-exit write operate on whichever orientation is active.
3. `.agent/project-structure.md`: add `src/app/tabs/card_lists.rs`, `src/app/action_drain/orientation_switch_tests.rs`, `src/app/action_drain/settings_test_helpers.rs`; refresh touched-file line counts; version stays 0.4.0.

## 8. STOP conditions for the implementer

- Any touched file would exceed 200 lines after the pinned changes (beyond the pinned contingency in Step 1 note below), or any pinned borrow pattern does not compile as written.
- Any pinned check in Step 6 mismatches.
- Anything outside the §4 file list seems necessary (e.g. `window_sizing.rs`, `main.rs`, `style.rs`, `debounce`, `settings/*`, `timer_card.rs`) — that is a specification deviation; STOP and return to the planner (spec §2.2/R10).
- Contingency if `action_drain.rs` lands over 200 lines after Step 1 (it projects 198): extract `reload_on_error` + `synchronize_info_windows` (lines 147–175) verbatim into a new `#[path]` child `src/app/action_drain/info_sync.rs` as a private `impl ActionDrain<'_>` block, and update NOTHING else. This is the only pre-authorized fallback extraction.
