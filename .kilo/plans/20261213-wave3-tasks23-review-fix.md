# Review Fix Plan — Wave 3 Tasks 2+3: Info Window + Data Visibility (Cycle B, sub-step 4.3)

> **Caller context:** step 4.3 code-review half of Cycle B in
> `.kilo/plans/20261213-wave3-timer-lifecycle-ui.md`.
> Reviewed artifact: commit `9448e63`
> (`feat(app): add per-timer info window with name/comment editing`).
> Binding inputs: `.kilo/plans/20261213-wave3-tasks23-info-window.md` (19 steps),
> `.kilo/plans/20261213-wave3-tasks23-info-window-frontend-spec.md` (R10–R21,
> V56–V84), and `.kilo/rules/`.
> Branch: `feat/wave3-timer-lifecycle-ui`.
> This plan authorizes exactly ONE code fix. It does NOT implement it (4.4 owns
> execution) and does NOT cover Tasks 4–5.

---

## 1. Review outcome summary

The implementation is functionally correct and spec-conformant on every
correctness axis examined:

- Persistence path: `TabAction::SaveTimerDetails` → `ActionDrain::drain_save_details`
  → `AppState::update_details` → `TimerRepository::update_details` (single
  transaction, loads the row, calls only `rename`/`set_comment`, writes only
  `name`/`comment`, commits). UI never touches SQLite directly; no clock read on
  Save/Open (V69/V70/V77).
- Unknown-id save fails as `TimerUpdateError::Storage(StorageError::MissingRow)`
  via `load_timer_for_update` → `load_existing`, confirmed by
  `update_details_fails_for_an_unknown_id`.
- Debounced explicit Save (dirty AND `SaveDetails` gate), idempotent
  `OpenInfo`, one window per timer (`BTreeMap` key), close discards drafts,
  `synchronize_info_windows` refreshes snapshots after every Create/Apply/Save
  and closes only genuinely absent ids.
- Task 3 visibility preserved: `render_name`/`render_timestamp` unchanged;
  Stopped cards show Started+Stopped and no lifecycle buttons; Info is the only
  History edit route.
- `git grep show_viewport src/` empty; one `request_repaint_after` call site
  (running-only); one display `now_unix()` per frame + one per drained
  Create/Apply only.
- 21 files touched = exactly the Step 19 list (V84); no `.md`, no `Cargo.toml`,
  no domain/time/schema edits.

One mandatory defect remains:

- **F1 (required):** `src/app/info_window.rs` is **236 lines**, exceeding the
  hard 200-line cap in `.kilo/rules/max-lines-per-file.md` (and the plan's
  ≈190-line target). The container gate does not enforce this rule, so a green
  gate does not catch it.

No other code fix is required.

---

## 2. Adjudication of the implementer's 5 reported local fixes

| # | Fix | Verdict |
|---|---|---|
| 1 | `open_timer` precomputes `name_draft`/`comment_draft` before `entry().or_insert_with` | **Acceptable.** The plan's inline `name_draft: timer.name()...` after moving `timer` into the same struct literal is a use-after-move; precomputing is behaviour-identical (drafts read once, discarded when the entry already exists). |
| 2 | `let mut view` in `show_info_windows` | **Acceptable.** `InfoWindowView::show(&mut self, ..)` requires a mutable binding; the plan text `let view` was a typo. |
| 3 | Clippy borrow adjustments in `InfoWindowView::show` (`debounce,` / `actions,` instead of `&mut *debounce` / `&mut *actions`) | **Acceptable.** Reborrow coercion; identical semantics. |
| 4 | `#[allow(dead_code)]` on `InfoWindows::is_open` | **Acceptable, retain.** The plan (Step 10) explicitly fixes `is_open` in the public surface and the egui-free tests call it; it is dead only in non-test builds. Keeping the plan-mandated method with the attribute is the minimal fix. No action. |
| 5 | Alphabetical `mod timer_details_update;` placement in `persistence/mod.rs` | **Acceptable.** `tests` < `timer_details_update` < `timer_reader` ordering is correct. |

None of these is a structural deviation from the 19 steps; all are local
compile/lint corrections within the plan's Step 18 latitude.

---

## 3. Required fix — F1: split `info_window.rs` under the 200-line cap

### 3.1 Scope

- Modify: `src/app/info_window.rs` (remove the readonly-detail/event renderers).
- Add: `src/app/info_window_details.rs` (private; the extracted renderers).
- Modify: `src/app/mod.rs` (declare the new private module).
- No behaviour, layout, ordering, text, or constant-value change. Pure file
  decomposition, exactly the plan §4 `#[path]`/split precedent used elsewhere.

### 3.2 New file `src/app/info_window_details.rs` (target ≈ 80 lines)

Egui-only renderer; no state mutation, no AppState/repository/clock access
(unchanged responsibility, R12/V72). Extract verbatim the current bodies of
`render_readonly_details`, `render_stopped_row`, `render_rate_and_cost_rows`,
and `render_events` (lines 180–236 of the current `info_window.rs`) plus the
`MONEY_DECIMAL_PLACES` constant, as methods of a param object so the
max-args rule (≤2 params, `&mut self` + `ui`) holds.

```rust
//! Readonly presentation half of the per-timer info window: the fixed-UTC
//! Started/Stopped/Timezone/rate/cost rows and the complete ordered
//! pause/resume event list (R14/R16). Split from `info_window` to keep both
//! renderer files within the 200-line rule. Rendering only — no state
//! mutation, AppState, repository or clock access.

use eframe::egui;

use super::info_window_state::{counted_cost, InfoWindowSession};
use super::style;
use crate::domain::{EventKind, Timer, TimerState, UnixSeconds};
use crate::time::format_iso_utc;

/// Money formatting precision for rate and cost (R16 formatting constant,
/// not a `style.rs` visual metric).
const MONEY_DECIMAL_PLACES: usize = 2;

/// Param-object (max-args rule) for one session's readonly details and events.
pub(super) struct InfoDetails<'a> {
    session: &'a InfoWindowSession,
    now: UnixSeconds,
}

impl<'a> InfoDetails<'a> {
    pub(super) fn new(session: &'a InfoWindowSession, now: UnixSeconds) -> Self {
        Self { session, now }
    }

    /// R14 order: separator + Started/Stopped/Timezone/rate/cost, then
    /// separator + the pause/resume event list.
    pub(super) fn show(&mut self, ui: &mut egui::Ui) {
        self.render_readonly_details(ui);
        self.render_events(ui);
    }

    fn render_readonly_details(&mut self, ui: &mut egui::Ui) {
        let timer = self.session.timer();
        ui.add_space(style::INFO_WINDOW_SECTION_SPACING);
        ui.separator();
        ui.label(format!("Started: {}", format_iso_utc(timer.started_at())));
        render_stopped_row(ui, timer);
        ui.label(format!("Timezone: {}", timer.timezone()));
        self.render_rate_and_cost_rows(ui);
    }

    fn render_rate_and_cost_rows(&mut self, ui: &mut egui::Ui) {
        let timer = self.session.timer();
        let Some(rate) = timer.hourly_rate() else {
            return;
        };
        ui.label(format!(
            "Hourly rate: {:.PREC$} / hour",
            rate.amount(),
            PREC = MONEY_DECIMAL_PLACES
        ));
        match counted_cost(timer, self.now) {
            Ok(Some(cost)) => ui.label(format!(
                "Cost: {:.PREC$}",
                cost,
                PREC = MONEY_DECIMAL_PLACES
            )),
            Ok(None) | Err(_) => ui.label("Cost: unavailable"),
        };
    }

    fn render_events(&mut self, ui: &mut egui::Ui) {
        ui.add_space(style::INFO_WINDOW_SECTION_SPACING);
        ui.separator();
        ui.label(egui::RichText::new("Pause/resume events").strong());
        let events: Vec<&crate::domain::TimerEvent> =
            self.session.pause_resume_events().collect();
        if events.is_empty() {
            ui.label("No pause/resume events.");
            return;
        }
        for event in events {
            let prefix = match event.kind() {
                EventKind::Paused => "Paused",
                EventKind::Resumed => "Resumed",
                EventKind::Started | EventKind::Stopped => continue,
            };
            ui.label(format!("{prefix}: {}", format_iso_utc(event.at())));
        }
    }
}

fn render_stopped_row(ui: &mut egui::Ui, timer: &Timer) {
    if let TimerState::Stopped = timer.state() {
        let stop_text = timer
            .stopped_at()
            .map(format_iso_utc)
            .unwrap_or_else(|| "-".to_string());
        ui.label(format!("Stopped: {stop_text}"));
    }
}
```

Notes:
- Every method/`fn` in the new module takes at most `&mut self` + `ui` (or
  `ui` + `&Timer` for the free `render_stopped_row`), keeping the
  max-arguments rule satisfied without a param object beyond `InfoDetails`.
- `InfoDetails`, `new`, `show`, and the private methods are `pub(super)`
  (prefer-private-members) because only sibling `info_window` needs them.

### 3.3 Edits to `src/app/info_window.rs`

1. In `render_body`, replace:
   ```rust
   render_readonly_details(ui, body);
   render_events(ui, body);
   ```
   with a single delegation (order preserved — still last):
   ```rust
   let mut details = InfoDetails::new(&*body.session, body.now);
   details.show(ui);
   ```
2. Delete `render_readonly_details`, `render_stopped_row`,
   `render_rate_and_cost_rows`, `render_events`, and the `MONEY_DECIMAL_PLACES`
   constant.
3. Trim now-unused imports: remove `counted_cost` from the
   `info_window_state` use, remove `Timer`, `TimerState`, `EventKind` from the
   `crate::domain` use (keep `UnixSeconds`), and remove `format_iso_utc`.
   Keep `style`, `InfoWindowSession`, `InfoWindows`, `TimerDetailsUpdate`,
   `TabAction`, `DebounceAction`, `DebounceClock`, `egui`.
4. Add `use super::info_window_details::InfoDetails;`.
5. No change to `InfoWindowView`, `InfoWindowBody`, `show`, `show_window`,
   `window_should_close`, `render_editors`, `render_save_row`,
   `render_save_button`, `render_close_button`, `save_changes_enabled`, or
   `render_error_row`.
   Result: ≈ 177 lines (≤200).

### 3.4 `src/app/mod.rs`

Insert private declaration between `info_window` and `info_window_state`
(alphabetical: `info_window` < `info_window_details` < `info_window_state`):

```rust
mod info_window;
mod info_window_details;
mod info_window_state;
```

No `pub use`. Update the module doc comment's list with the extracted
readonly-details renderer.

---

## 4. Verification (4.4, implementer)

- `alpine-vm_vm_status` → `running | sshReachable: true`.
- `docker compose -f /multi-time-counter/docker-compose.yml run --rm rust sh scripts/dev-checks.sh`
  → exit **0**, `ALL CHECKS PASSED`, test count unchanged (≈204) — this fix
  adds/removes no test and changes no behaviour.
- Re-measure: `src/app/info_window.rs` ≤ 200 lines and
  `src/app/info_window_details.rs` ≤ 200 lines.
- Static spot-check (no visual change): window body order remains
  editors → save/close → error → separator+details → separator+events; money
  rows only when rate is `Some`; `Cost: unavailable` on `Err`; timestamps
  still `format_iso_utc` only.

---

## 5. Documentation note for 4.4 (NOT a 4.3 code fix)

`src/app/timer_card.rs` lines 8–9 still read:
`"... no repository or connection access lives here. The info window (editable
name/comment) arrives in Wave 3."` — now stale (the window ships in this
wave). Replace during the 4.4 docs pass, which already lists a
`timer_card.rs` refresh in the plan §7. Do not change code for this now.

---

## 6. Explicitly not required

- No behavioural, persistence, layout, ordering, constant, or test change.
- No change to `debounce.rs`, `action_drain.rs`, `app_state.rs`,
  `info_window_state.rs`, `timer_card.rs` (code), `tabs.rs`,
  `tempus_deck_app.rs`, or any `persistence/*` file.
- The `#[allow(dead_code)]` on `InfoWindows::is_open` is retained (adjudicated
  acceptable in §2).
- `save_changes_enabled` (3 params) and `TempusDeckApp::show_info_windows`
  (`self` + 3) mirror the plan verbatim and the accepted pre-existing
  `window_sizing::content_size` 3-param precedent; not actionable this cycle.
- No Tasks 1/4/5 work, no docs body edits beyond the §5 note in 4.4, no push.

Suggested commit message for 4.4 (single commit, no amend, no push):
`refactor(app): split info-window renderer to meet the file-size rule`.
