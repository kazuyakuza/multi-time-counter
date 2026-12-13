# Implementation Plan — Wave 3 Tasks 2+3: Info Window + Data Visibility (Cycle B, sub-step 4.1b)

> **Caller context:** step 4.1b of Cycle B (TODO Tasks 2+3) in
> `.kilo/plans/20261213-wave3-timer-lifecycle-ui.md`. Requirements input:
> **`.kilo/plans/20261213-wave3-tasks23-info-window-frontend-spec.md` (4.1a) —
> BINDING.** Its R10–R21 and acceptance checks **V56–V84** are the verification
> criteria; baseline conventions from
> `20261213-wave3-task1-backdating-frontend-spec.md`. TODO source:
> `.agent/todos/20261209/20261209-todo-5-wave3-timer-lifecycle-ui.md`,
> **Tasks 2 and 3 only** (Task 1 is DONE; Tasks 4 and 5 are OUT OF SCOPE).
> Branch: `feat/wave3-timer-lifecycle-ui`. Implementer: **JUNIOR under 50%
> restriction** — every structural decision is encoded here; do not redesign,
> do not deviate. Any deviation needs a planner-approved spec amendment first.

---

## 1. High-Level Approach Summary

The domain already provides everything: `Timer::rename`/`set_comment` are
editable in ANY state (proven by `timer_editability_tests.rs`), all detail
accessors exist (`name`, `display_name`, `comment`, `started_at`,
`stopped_at`, `timezone`, `hourly_rate`, `events`), and persistence already
writes name/comment columns. The frontend spec (R11–R21) made the binding
decisions; this plan encodes them:

1. **Window realization (R11):** in-app floating `egui::Window` instances
   rendered on the existing `egui::Context` — NOT a second native viewport, NOT
   a modal dialog. `show_viewport_*` and any second `ViewportBuilder` are
   prohibited.
2. **Multiplicity (R12/R13):** `InfoWindows` — a `BTreeMap<i64,
   InfoWindowSession>` owned by `TempusDeckApp` — permits several timers'
   windows open at once, structurally at most one per timer (map key).
   Opening is idempotent; closing discards drafts and the inline save error.
3. **Edit model (R15):** draft-only editing until an explicit debounced
   **`Save changes`** button commits BOTH raw drafts together through one new
   action; no save-on-keystroke, no focus-loss commit, no Enter submit.
4. **Persistence (R12/R20-V70):** one new transactional, name/comment-only
   `TimerRepository::update_details` operation; `AppState::update_details`
   delegates and reloads once on success. Everything else in the row/events
   is untouched. `TimerUpdateError` display text becomes the window's inline
   error row; no toast, no dialog, no logging dependency.
5. **Data path (R18):** all new actions flow through the existing deferred
   `TabAction` queue; the dispatcher is extracted from the shell into
   `action_drain.rs` (shell stays under the 200-line limit); debounce keys are
   generalized to an app-level `DebounceAction` (`Transition(TimerAction)` /
   `OpenInfo` / `SaveDetails`); clock reads remain one per frame + one per
   drained Create/Apply only.
6. **Task 3 visibility (R17):** the current card renderer ALREADY satisfies
   every visibility rule (name+Started always; Started+Stopped on stopped
   cards; History uses the same stopped cards). Task 3 is therefore
   **preservation + static verification**, NOT a card rebuild. The only card
   change is the new debounced `Info` button in every state (V57), and the
   frozen `CARD_HEIGHT_ESTIMATE` amendment 176→208 caused by the new
   Stopped-card button row. History name/comment editing goes ONLY through
   the Info window (no inline editors on card rows).

New/changed components per R12: `info_window_state.rs` (+2 `#[path]` test
files), `info_window.rs`, `action_drain.rs`, `debounce_tests.rs` (moved
tests), `app_state_details_tests.rs`, `persistence/timer_details_update.rs`
(+ tests), `statements.rs` SQL, repository operation, and small extensions to
`timer_card.rs`, `tabs.rs`, `app_state.rs`, `tempus_deck_app.rs`, `style.rs`,
`window_sizing_tests.rs`, both `mod.rs` files.

---

## 2. Scope Guards (implementer MUST NOT)

- Touch `src/domain/*` (spec R16/V71: **no domain accessor additions are
  needed** — `Timer::rename`, `set_comment`, and all R16 accessors already
  exist), `src/time/*`, `src/main.rs`, `src/app/clock.rs`, `src/app/data_dir.rs`,
  `src/app/boot_error.rs`, `src/lib.rs`, `src/app/window_sizing.rs` (formula
  unchanged — only its test expectations change), `src/persistence/schema.rs`
  (schema version/DDL untouched), `src/app/initial_time_draft.rs`,
  `src/app/initial_time_input.rs`, `src/app/app_state_backdating_tests.rs`.
- Add NO second native viewport / `show_viewport_immediate` /
  `show_viewport_deferred` / modal dialog / new dependency / `Cargo.toml` edit.
- Add NO inline name/comment editors on card rows, no History lifecycle
  buttons, no delete control, no date/rate/timezone/elapsed editor, no event
  editing/reordering/deletion, no existing-timer backdating (R14/R21).
- Add NO toast, success dialog, spinner, async task, event pagination,
  optimistic entity, currency symbol, logging dependency, or second error
  dialog (R15/R21).
- Add NO save-on-keystroke, focus-loss commit, Enter-to-save shortcut,
  close-confirmation for dirty drafts, window/session persistence, or
  implicit close-save (R15/R21).
- Add NO periodic repaint for paused/stopped-only sessions, no blanket
  repaint, no Q1 change, no new `request_repaint_after` call site (R18/V77).
- Convert no timestamps to local time; all info-window timestamps use
  `format_iso_utc` fixed UTC text (R14).
- Touch `dev-checks.sh`, version number, `CHANGELOG.md`, README, `.gitignore`.
- Write any docs (structure/architecture/conventions updates happen in 4.4 —
  see §7 notes only).
- Implement Tasks 4–5 behavior (lifecycle-wiring audit, Q1, wave docs
  consolidation).
- Add Info/Save variants to the domain `TimerAction`, transition table, or
  persistence transitions (R18) — they are app-level `DebounceAction`s only.

---

## 3. Ordered Implementation Steps

### Step 0 — Git baseline (no code)

1. `git status` — expect ONLY the untracked docs artifacts
   `.kilo/plans/20261213-wave3-tasks23-info-window-frontend-spec.md` and
   `.kilo/plans/20261213-wave3-tasks23-info-window.md` (committed later by the
   caller / 4.4). Any OTHER modification ⇒ STOP and report to the caller.
   `git branch --show-current` must print `feat/wave3-timer-lifecycle-ui`.
2. Read `.gitignore` (pre-commit awareness: `logs/`, `dist/`, `target/` are
   excluded; the Docker target volume keeps `target/` out of the repo).

### Step 1 — `src/app/style.rs`: new constants + frozen-size amendment

1a. Append after `MIN_WINDOW_HEIGHT` (before `apply`), exactly these four
(new info-window metrics pinned by spec R19 — nothing else):

```rust
/// Initial logical-point width of each floating info window.
pub const INFO_WINDOW_DEFAULT_WIDTH: f32 = 420.0;
/// Initial logical-point height; long content uses vertical scrolling.
pub const INFO_WINDOW_DEFAULT_HEIGHT: f32 = 300.0;
/// Vertical gap between editor, save/error, detail, and event sections.
pub const INFO_WINDOW_SECTION_SPACING: f32 = 8.0;
/// Visible rows for the multiline comment editor.
pub const INFO_COMMENT_ROWS: usize = 4;
```

Note: `INFO_COMMENT_ROWS` is `usize` (it feeds `TextEdit::desired_rows`).

1b. Change the existing frozen estimate (explicit R19 amendment; this
supersedes the numeric expectations of Wave 2 V31 and Task 1 V49):

```rust
/// Conservative per-card height estimate, including the History Stopped line
/// and the Stopped card's Info button row (amended by spec R19).
pub const CARD_HEIGHT_ESTIMATE: f32 = 208.0;
```

1c. Extend the module doc comment with one sentence noting the four
info-window constants and the amended card estimate (values pinned by spec
R19). **No other constant, color, font, icon, or editor-width constant is
allowed.**

### Step 2 — `src/app/window_sizing_tests.rs`: numeric expectations only

`window_sizing.rs` itself is NOT touched (the formula reads
`CARD_HEIGHT_ESTIMATE`). Update ONLY these expectations in the `#[path]`
test file (base height stays 144 + 32 + 8 = 184; cards now 208 + 12 gap):

| Test | Old | New |
|---|---|---|
| `empty_content_floors_at_minimum` | `(560.0, 320.0)` | unchanged (floor) |
| `single_card_exactly_meets_the_height_floor` | `(560.0, 360.0)` | `(560.0, 392.0)` |
| `two_cards_exceed_the_height_floor` | `(560.0, 548.0)` | `(560.0, 612.0)` |
| `larger_tab_drives_the_estimate` `(1,3)` | `(560.0, 736.0)` | `(560.0, 832.0)` |
| `larger_tab_drives_the_estimate` `(2,5)` | `(560.0, 1112.0)` | `(560.0, 1272.0)` |
| `long_list_is_capped_by_the_screen` | `(560.0, 900.0)` | unchanged |
| `tiny_screen_wins_over_the_floor` | `(400.0, 300.0)` | unchanged |
| `no_screen_applies_no_cap` | `18972.0` | `22172.0` |

The equality assertions inside `larger_tab_drives_the_estimate` and
`width_is_independent_of_counts` remain valid without edits. (Check: 184 +
100×208 + 99×12 = 22 172 ✓.)

### Step 3 — NEW `src/persistence/timer_details_update.rs` + `src/persistence/mod.rs`

3a. Create the DTO (R12): raw editor contents; blank/whitespace
normalization belongs to `Timer::rename`/`set_comment`, NOT the renderer.

```rust
//! Input for the transactional name/comment-only timer details update.

/// Raw editor contents; blank/whitespace normalization belongs to
/// `Timer::rename`/`set_comment`, not the renderer.
pub struct TimerDetailsUpdate {
    pub timer_id: i64,
    pub name: String,
    pub comment: String,
}
```

3b. `src/persistence/mod.rs`: add `mod timer_details_update;` (alphabetical,
after `timer_reader`/before `timer_repository`) and
`pub use timer_details_update::TimerDetailsUpdate;` in the re-export block
(consistent with `TimerTransition`/`TimerUpdateError` precedent). No other
re-exports.

### Step 4 — `src/persistence/statements.rs`: one named SQL statement

Add after `UPDATE_TIMER_STATE_SQL` (SQL lives only here; no schema/version
change — V70):

```rust
pub(super) const UPDATE_TIMER_DETAILS_SQL: &str =
    "UPDATE timers SET name = ?2, comment = ?3 WHERE id = ?1";
```

### Step 5 — `src/persistence/timer_repository.rs`: transactional `update_details`

Add the import `use super::statements::{..., UPDATE_TIMER_DETAILS_SQL,
...};` (extend the existing `use super::statements::{...}` list) and this
method inside `impl TimerRepository` (after `apply_transition`, before the
`#[cfg(test)] connection` helper):

```rust
/// Transactional name/comment-only update: loads the existing timer, calls
/// ONLY `rename`/`set_comment` (their normalization trims text and maps
/// blank/whitespace values to `None`), updates only the name/comment
/// columns, and commits. No event row is inserted and no state, rate,
/// timezone or lifecycle timestamp is read or changed (R15/V70).
pub fn update_details(&mut self, update: TimerDetailsUpdate) -> Result<(), TimerUpdateError> {
    let transaction = self
        .connection
        .transaction()
        .map_err(StorageError::from_rusqlite)?;
    let mut timer = load_timer_for_update(&transaction, update.timer_id)?;
    timer.rename(Some(update.name));
    timer.set_comment(Some(update.comment));
    transaction
        .execute(
            UPDATE_TIMER_DETAILS_SQL,
            params![update.timer_id, timer.name(), timer.comment()],
        )
        .map_err(StorageError::from_rusqlite)?;
    transaction.commit().map_err(StorageError::from_rusqlite)?;
    Ok(())
}
```

Also extend `use super::timer_details_update::TimerDetailsUpdate;` as a
module-internal import (sibling-module access). Notes:
- `load_timer_for_update` (existing private helper) maps an unknown id to
  `StorageError::MissingRow`, converted by the existing
  `From<StorageError> for TimerUpdateError` — the `TimerUpdateError`
  handling path (V65/V70) needs no new error type.
- Partial-move legality: `update.name`/`update.comment` move out of
  `update`; `update.timer_id` (a `Copy` field) stays readable in `params!`.
- File stays ≤200 lines (162 + ~22 = ~184).

### Step 6 — NEW `src/persistence/tests/timer_details_update_tests.rs` + declaration

6a. Append `mod timer_details_update_tests;` to
`src/persistence/tests/mod.rs` (alphabetical, after
`settings_repository_tests`... place after `timer_round_trip_tests` to keep
the `timer_*` group together: order `... timer_details_update_tests`,
`timer_round_trip_tests`, `timer_transition_tests` — alphabetical within the
group; exact final order: `checkpoint_repository_tests`, `fixtures`,
`settings_repository_tests`, `timer_details_update_tests`,
`timer_round_trip_tests`, `timer_transition_tests`).

6b. Create the test file (~140 lines) reusing the existing fixtures:

```rust
//! In-memory tests for the transactional name/comment-only details update
//! (V79): editing in every state, blank normalization, unknown-id failure,
//! reload persistence, and byte-for-byte/domain equality of every other
//! field and ordered event list before versus after the update.

use super::fixtures::{at, open_repository, request};
use crate::domain::{EventKind, Timer, TimerState};
use crate::persistence::{StorageError, TimerDetailsUpdate, TimerUpdateError};

fn details_update(timer_id: i64, name: &str, comment: &str) -> TimerDetailsUpdate {
    TimerDetailsUpdate {
        timer_id,
        name: name.to_string(),
        comment: comment.to_string(),
    }
}
```

Six tests, all starting from a domain-built timer saved via
`repository.save(&timer)` and verified via `repository.load_by_id(id)`:

1. `update_details_edits_name_and_comment_while_running` — fresh
   `Timer::start(request(Some("Before"), None, 0), at(1000))`; update
   `"After"`/`"note"`; reloaded: `name() == Some("After")`,
   `comment() == Some("note")`, `state() == Running`, `events().len() == 1`
   with sole kind `EventKind::Started`, `started_at() == at(1000)`,
   `created_at() == at(1000)`, `timezone() == "Europe/Lisbon"`,
   `hourly_rate().is_none()`.
2. `update_details_edits_name_and_comment_while_paused` —
   `timer.pause(at(1100)).unwrap()` BEFORE save; after update:
   `state() == Paused`, `events().len() == 2` (Started, Paused).
3. `update_details_edits_name_and_comment_while_stopped` —
   `timer.pause(at(1100)).unwrap(); timer.stop(at(1200)).unwrap();` before
   save; after update: `state() == Stopped`, `stopped_at() == Some(at(1200))`,
   `events().len() == 3`, kind sequence `[Started, Paused, Stopped]`.
4. `update_details_normalizes_blank_name_and_comment_to_none` — update
   `"   "`/`""` on a named timer; reloaded: `name().is_none()`,
   `comment().is_none()`, and `display_name()` equals the ISO fallback
   `format_iso_utc`-style string of `created_at` (build the expectation with
   `crate::time::format_iso_utc(timer.created_at())` — asserting the
   ISO-fallback restoration of V63).
5. `update_details_preserves_every_other_field_and_event` — domain
   equality proof: `let mut expected = timer.clone();`
   `expected.rename(Some("After".to_string()));`
   `expected.set_comment(Some("note".to_string()));` then
   `assert_eq!(loaded.timer(), &expected);` (`Timer` derives `PartialEq`
   over ALL fields incl. the ordered event list — the byte-for-byte proof).
6. `update_details_fails_for_an_unknown_id` —
   `assert!(matches!(result, Err(TimerUpdateError::Storage(
       StorageError::MissingRow { .. }))));`

### Step 7 — `src/app/debounce.rs` + NEW `src/app/debounce_tests.rs`

7a. In `debounce.rs` (R18/V68): introduce the app-level gate key and
re-key the existing map. Replace the `use crate::domain::TimerAction;`
consumption as follows — the domain `TimerAction` is WRAPPED, never extended:

```rust
/// App-level debounce gate keys (R18): lifecycle buttons keep their domain
/// `TimerAction` identity wrapped in `Transition`; opening an info window
/// and saving its details are app concerns and never join the domain
/// transition table or persistence transitions.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum DebounceAction {
    Transition(TimerAction),
    OpenInfo,
    SaveDetails,
}
```

- Change `last_used_by_key: HashMap<(i64, TimerAction), Instant>` →
  `HashMap<(i64, DebounceAction), Instant>`.
- Change signatures: `pub fn allow(&self, timer_id: i64, action: DebounceAction)
  -> bool` and `pub fn mark_used(&mut self, timer_id: i64, action:
  DebounceAction)`. The `allow`/`mark_used` bodies are otherwise unchanged
  (`BUTTON_DEBOUNCE_MS` stays 300; `allow_creation`/`mark_creation_used` and
  the independent creation gate are UNTOUCHED).
- `with_now_fn` keeps its `#[cfg(test)]` attribute (it is used only from the
  `#[path]` child test module).

7b. Move ALL inline tests verbatim into NEW `src/app/debounce_tests.rs`
(`use super::*;` at top — the `#[path]` child module inherits private
access), mechanically wrapping every `TimerAction` argument:
`clock.allow(1, TimerAction::Pause)` →
`clock.allow(1, DebounceAction::Transition(TimerAction::Pause))`, same for
`mark_used`. Preserve all five existing test names and intentions:
`allow_is_true_before_first_use`, `mark_used_disables_within_the_window`,
`different_keys_do_not_block_each_other`,
`creation_gate_is_independent_of_timer_keys`,
`mark_creation_used_disables_within_the_window` (keep the `fake_clock` /
`advance` helpers). Delete the inline `#[cfg(test)] mod tests` block from
`debounce.rs` and append at its bottom:

```rust
#[cfg(test)]
#[path = "debounce_tests.rs"]
mod tests;
```

7c. Add these four NEW tests to `debounce_tests.rs` (299/300 ms boundary
coverage + cross-key independence — V68/V80), all using the moved
`fake_clock`/`advance` helpers:

1. `open_info_gate_has_the_same_300ms_window` —
   `clock.mark_used(1, DebounceAction::OpenInfo); advance 299 ⇒
   !allow(1, OpenInfo); advance 1 ⇒ allow`.
2. `save_details_gate_has_the_same_300ms_window` — same pattern with
   `DebounceAction::SaveDetails`.
3. `transition_open_and_save_gates_are_independent_for_one_timer` —
   `clock.mark_used(1, DebounceAction::Transition(TimerAction::Pause));`
   then assert `allow(1, DebounceAction::OpenInfo)` AND
   `allow(1, DebounceAction::SaveDetails)` are both still true.
4. `open_and_save_gates_do_not_block_each_other` —
   `clock.mark_used(1, DebounceAction::SaveDetails);` then
   `assert!(clock.allow(1, DebounceAction::OpenInfo));` (R18: opening Info
   does not block an immediate Save, and vice versa).

`debounce.rs` shrinks to ~60 lines; `debounce_tests.rs` ≈ 160 lines.

### Step 8 — `src/app/tabs.rs`: two new `TabAction` variants

8a. Extend imports: `use crate::persistence::TimerDetailsUpdate;` (keep all
existing imports).

8b. Extend the enum (doc comments as shown; V69):

```rust
/// One user-initiated action queued by the tab content or an info window
/// and applied by the shell's action drain after rendering.
pub enum TabAction {
    /// New timer with the given initial HH/MM/SS offset — a copy of the draft
    /// captured at click time, so later edits cannot alter the queued creation.
    CreateTimer {
        initial_segments: OffsetSegments,
    },
    Apply {
        timer_id: i64,
        action: TimerAction,
    },
    /// Open (or keep open, idempotently) the per-timer info window.
    OpenInfo {
        timer_id: i64,
    },
    /// Commit one info window's name and comment drafts together; the
    /// payload is a copy captured at click time, so later typing cannot
    /// mutate the queued update.
    SaveTimerDetails {
        update: TimerDetailsUpdate,
    },
}
```

Nothing else in `tabs.rs` changes: no repository/renderer ownership, no
InfoWindows passed into tabs (windows are application-level, R13), `TabView`
fields unchanged.

### Step 9 — `src/app/timer_card.rs`: debounced `Info` button on every card

9a. Extend imports: `use super::debounce::{DebounceAction, DebounceClock};`
(replace the single-type import). Update the module doc comment's first
paragraph: every card state now also shows a tertiary `Info` button that
queues `TabAction::OpenInfo`; the button is a details/editing entry point,
not a lifecycle transition, and is allowed in History (V57/V62).

9b. `render_buttons` — exact per-state order (R13/V57):

```rust
fn render_buttons(&mut self, ui: &mut egui::Ui) {
    ui.horizontal(|row| match self.stored_timer.timer().state() {
        TimerState::Running => {
            self.render_action_button(row, TimerAction::Pause);
            self.render_action_button(row, TimerAction::Stop);
            self.render_info_button(row);
        }
        TimerState::Paused => {
            self.render_action_button(row, TimerAction::Resume);
            self.render_action_button(row, TimerAction::Stop);
            self.render_info_button(row);
        }
        TimerState::Stopped => self.render_info_button(row),
    });
}
```

9c. Wrap the lifecycle gates (the ONLY change inside
`render_action_button`): `self.debounce.allow(timer_id, action)` →
`self.debounce.allow(timer_id, DebounceAction::Transition(action))`, and
`self.debounce.mark_used(timer_id, action)` →
`self.debounce.mark_used(timer_id, DebounceAction::Transition(action))`.

9d. Add the Info button (mirrors the existing debounce pattern exactly:

```rust
fn render_info_button(&mut self, ui: &mut egui::Ui) {
    let timer_id = self.stored_timer.id();
    let enabled = self.debounce.allow(timer_id, DebounceAction::OpenInfo);
    let response = ui.add_enabled(enabled, egui::Button::new("Info"));
    if response.clicked() {
        self.debounce.mark_used(timer_id, DebounceAction::OpenInfo);
        self.actions.push(TabAction::OpenInfo { timer_id });
    }
}
```

- The button NEVER opens/mutates state inline and never touches persistence
  (V57); the drain finds the timer and opens the window from the next frame.
- `TimerCard` gains NO constructor arguments (R12). Task 3's visibility
  rules need NO other change here (R17: `render_name`/`render_timestamp`
  already satisfy V58) — do NOT rebuild card layout.

### Step 10 — NEW `src/app/info_window_state.rs` (egui-free session state)

All egui/clock/SQL/repository-free (R12). Target ≈ 175 lines of production
code. Public surface EXACTLY as below (fields private; module stays private
in `app/mod.rs`):

```rust
//! Egui-free session state for the per-timer info windows: which timers
//! have a window open, each window's read-only `Timer` presentation
//! snapshot, its raw name/comment drafts, and its optional save-error text.
//! Owns open/close, snapshot synchronization, dirty comparison and save
//! success/failure reconciliation, the filtered pause/resume event view and
//! the pure counted-cost derivation. No egui, clock, SQL or repository
//! access (spec R12).

use std::collections::BTreeMap;

use crate::domain::{elapsed_seconds, DomainError, EventKind, Timer, TimerEvent, UnixSeconds};
use crate::persistence::StoredTimer;
use crate::time::SECONDS_PER_HOUR;

/// Several timers may have info windows open at once, at most one window
/// per timer (R12) — the map key enforces both structurally.
#[derive(Default)]
pub struct InfoWindows {
    sessions: BTreeMap<i64, InfoWindowSession>,
}

/// One open window's session state. The snapshot is never edited locally
/// and never written directly — `AppState` stays authoritative; snapshots
/// are replaced only at open/action synchronization boundaries (R12).
pub struct InfoWindowSession {
    open: bool,
    timer: Timer,
    name_draft: String,
    comment_draft: String,
    save_error: Option<String>,
}
```

`impl InfoWindows` — methods in this order:

```rust
/// Public-to-app opening method: receives a `&StoredTimer`, extracts its
/// id, and clones its `Timer` (R12).
pub fn open(&mut self, stored_timer: &StoredTimer) {
    self.open_timer(stored_timer.id(), stored_timer.timer().clone());
}

/// Private two-argument constructor also used directly by the egui-free
/// tests, so tests need no repository or `StoredTimer` constructor (R12).
/// Idempotent (V66): an already-open id keeps its drafts, error and
/// snapshot. Drafts initialize from `name()/comment().unwrap_or("")`,
/// NOT from `display_name()` — an unnamed timer starts with a blank
/// editor while its title/card keep the ISO fallback name (R12).
fn open_timer(&mut self, timer_id: i64, timer: Timer) {
    self.sessions
        .entry(timer_id)
        .or_insert_with(|| InfoWindowSession {
            open: true,
            timer,
            name_draft: timer.name().unwrap_or("").to_string(),
            comment_draft: timer.comment().unwrap_or("").to_string(),
            save_error: None,
        });
}

/// Closing discards uncommitted drafts and the inline save error; no
/// confirmation dialog, implicit save or session restoration (R13).
pub fn close(&mut self, timer_id: i64) {
    self.sessions.remove(&timer_id);
}

/// Sync primitive: replaces one open session's presentation snapshot.
/// Dirty drafts and the save error are NEVER overwritten here (R13).
/// Unknown ids are ignored (never opens).
pub fn refresh_snapshot(&mut self, timer_id: i64, timer: Timer) {
    if let Some(session) = self.sessions.get_mut(&timer_id) {
        session.timer = timer;
    }
}

/// Sync primitive: closes and discards every session whose id is absent
/// from the reloaded lists (R13: genuine absence only — Running→History
/// movement is not absence because the stopped list is included upstream).
pub fn close_absent(&mut self, present_ids: &[i64]) {
    self.sessions
        .retain(|timer_id, _| present_ids.contains(timer_id));
}

/// Post-success reconciliation (R15/V64): the saved session adopts the
/// canonical reloaded name/comment values and clears its error. Call only
/// AFTER the snapshots were synchronized. Unknown ids are ignored.
pub fn reconcile_saved_drafts(&mut self, timer_id: i64) {
    if let Some(session) = self.sessions.get_mut(&timer_id) {
        session.name_draft = session.timer.name().unwrap_or("").to_string();
        session.comment_draft = session.timer.comment().unwrap_or("").to_string();
        session.save_error = None;
    }
}

/// Failure surface (R15/V65): stores the full `TimerUpdateError` display
/// string for an open session; unknown ids are ignored silently.
pub fn record_save_error(&mut self, timer_id: i64, error_text: String) {
    if let Some(session) = self.sessions.get_mut(&timer_id) {
        session.save_error = Some(error_text);
    }
}

pub fn is_open(&self, timer_id: i64) -> bool {
    self.sessions.contains_key(&timer_id)
}

pub fn session_mut(&mut self, timer_id: i64) -> Option<&mut InfoWindowSession> {
    self.sessions.get_mut(&timer_id)
}

/// Ids of all open sessions, ascending (BTreeMap iteration order).
pub fn open_session_ids(&self) -> Vec<i64> {
    self.sessions.keys().copied().collect()
}
```

`impl InfoWindowSession`:

```rust
pub fn is_open(&self) -> bool {
    self.open
}

/// Read-only presentation snapshot (title, readonly details, dirty base).
pub fn timer(&self) -> &Timer {
    &self.timer
}

pub fn name_draft(&self) -> &str {
    &self.name_draft
}

pub fn comment_draft(&self) -> &str {
    &self.comment_draft
}

/// Mutable access for the text editors only.
pub fn name_draft_mut(&mut self) -> &mut String {
    &mut self.name_draft
}

pub fn comment_draft_mut(&mut self) -> &mut String {
    &mut self.comment_draft
}

/// `true` when at least one raw draft differs from the snapshot's stored
/// value (empty string when unset). Compound predicate split behind named
/// helpers per the single-section boolean rule (R15).
pub fn is_dirty(&self) -> bool {
    self.name_draft_is_dirty() || self.comment_draft_is_dirty()
}

fn name_draft_is_dirty(&self) -> bool {
    self.name_draft != self.timer.name().unwrap_or("")
}

fn comment_draft_is_dirty(&self) -> bool {
    self.comment_draft != self.timer.comment().unwrap_or("")
}

pub fn save_error(&self) -> Option<&str> {
    self.save_error.as_deref()
}

/// Called only on an accepted Save click, BEFORE the update is attempted;
/// a later failure re-records the error (R15).
pub fn clear_save_error(&mut self) {
    self.save_error = None;
}

/// All and only Paused/Resumed events in original source order (R16/V60):
/// Started/Stopped are filtered out (they have dedicated rows); no
/// truncation, paging, grouping, reversal or latest-only behavior.
pub fn pause_resume_events(&self) -> impl Iterator<Item = &TimerEvent> {
    self.timer
        .events()
        .iter()
        .filter(|event| matches!(event.kind(), EventKind::Paused | EventKind::Resumed))
}
```

Free helper at the bottom (R16/V61):

```rust
/// Derived optional cost (R16): `Ok(None)` when no rate — never invent a
/// zero row; otherwise compute `elapsed_seconds(timer, now)?` and return
/// `rate × counted-seconds/3600`. No persisted rounding; the renderer maps
/// an `Err` to the `Cost: unavailable` row.
pub fn counted_cost(timer: &Timer, now: UnixSeconds) -> Result<Option<f64>, DomainError> {
    let Some(rate) = timer.hourly_rate() else {
        return Ok(None);
    };
    let counted_seconds = elapsed_seconds(timer, now)?;
    Ok(Some(rate.amount() * (counted_seconds as f64 / SECONDS_PER_HOUR as f64)))
}
```

### Step 11 — NEW egui-free test files for the state module

The required coverage (R78/V78) cannot fit one ≤200-line file, so split it
across two `#[path]` child modules (same precedent as the four
`app_state_*_tests.rs` files). Declare BOTH at the bottom of
`info_window_state.rs`:

```rust
#[cfg(test)]
#[path = "info_window_state_tests.rs"]
mod state_tests;

#[cfg(test)]
#[path = "info_window_derived_tests.rs"]
mod derived_tests;
```

Both are child modules of `info_window_state.rs`, so they reach the private
`open_timer` constructor directly (`windows.open_timer(id, timer)`) — no
repository, no `StoredTimer` construction (R12/R78). Each file re-declares
its tiny fixtures (per-file helper precedent):

```rust
fn at(seconds: i64) -> UnixSeconds {
    UnixSeconds::new(seconds)
}

fn started_timer_with(name: Option<&str>, comment: Option<&str>) -> Timer {
    Timer::start(
        TimerStartRequest {
            name: name.map(str::to_string),
            comment: comment.map(str::to_string),
            timezone: "UTC".to_string(),
            hourly_rate: None,
            initial_offset: InitialOffset::zero(),
        },
        at(1_000),
    )
    .unwrap()
}

fn started_timer_with_rate(rate: f64) -> Timer {
    // same request shape with hourly_rate: Some(rate)
}
```

Imports needed per file: `super::*` plus `crate::domain::{InitialOffset,
Timer, TimerStartRequest, TimerState, UnixSeconds, EventKind, DomainError}`
and, in the derived file, `crate::persistence` is NOT needed (Timer-only).

**`src/app/info_window_state_tests.rs`** (~170 lines) — session lifecycle,
11 tests:

1. `open_initializes_blank_drafts_for_an_unnamed_timer` — unnamed timer:
   both drafts `""` (NOT the ISO `display_name()` fallback).
2. `open_initializes_drafts_from_the_stored_name_and_comment` —
   `Some("Client A")`/`Some("draft")` → drafts equal those values.
3. `open_is_idempotent_for_an_already_open_timer` — open id 1 with timer A,
   mutate drafts + record an error, then `open_timer(1, timer_b)` with a
   DIFFERENT name → drafts, error and snapshot (`session.timer()`) all
   unchanged; exactly one session.
4. `opening_another_timer_leaves_existing_windows_open` — ids 1 and 2 both
   open with independent drafts (V66).
5. `close_discards_drafts_and_error` — dirty drafts + error, `close(1)`,
   `is_open(1) == false`; `open` again → drafts back to stored values and
   error gone (R13).
6. `refresh_snapshot_replaces_the_presentation_snapshot` — open with A,
   `refresh_snapshot(1, timer_b)` → `session.timer()` reflects B.
7. `refresh_snapshot_preserves_dirty_drafts_and_error` — dirty drafts +
   recorded error survive a `refresh_snapshot` (R13/V72; covers
   pause/resume/stop-while-open semantics).
8. `reconcile_saved_drafts_adopts_canonical_values_and_clears_error` —
   dirty drafts + error, `refresh_snapshot` with the canonical reloaded
   timer, then `reconcile_saved_drafts(1)` → drafts equal the snapshot's
   trimmed values and error is `None` (V64).
9. `close_absent_closes_only_genuinely_absent_ids` — open 1, 2, 3;
   `close_absent(&[1, 3])` → 2 closed, 1 and 3 still open (R13).
10. `record_save_error_keeps_the_window_open_and_stores_the_text` —
    `is_open` still true; `save_error() == Some(text)`.
11. `record_save_error_ignores_unknown_ids` — no panic; id stays closed.

**`src/app/info_window_derived_tests.rs`** (~150 lines) — derived data,
7 tests:

1. `pause_resume_events_lists_all_and_only_pause_resume_events_in_order` —
   timer `start(1000)`, `pause(1100)`, `resume(1200)`, `pause(1300)`,
   `resume(1400)`, `stop(1500)`; open a session; collect the iterator →
   kinds `[Paused, Resumed, Paused, Resumed]` with ats
   `[1100, 1200, 1300, 1400]` (Started 1000 / Stopped 1500 excluded — V60).
2. `pause_resume_events_is_empty_without_pause_resume_cycles` — fresh
   running timer → empty iterator (drives the exact `No pause/resume
   events.` row).
3. `counted_cost_without_rate_is_none` — `counted_cost(&timer, at(2_000))
   == Ok(None)`.
4. `counted_cost_zero_rate_is_zero` — rate 0.0 → `Ok(Some(0.0))` (zero
   rows still display — V61).
5. `counted_cost_running_follows_frame_now` — rate 25.5, start at 1000,
   now 4600 → elapsed 3600 → `Ok(Some(25.5))` (exact f64 arithmetic).
6. `counted_cost_is_frozen_when_paused_and_when_stopped` — pause at 2800
   (elapsed 1800 → 12.75) and assert the cost at now 9 999 is unchanged;
   separately stop at 4600 and assert the cost at any later `now` equals
   the stopped value (frozen semantics — V61).
7. `counted_cost_propagates_elapsed_errors` — `counted_cost(&timer,
   at(999))` with `started_at == at(1000)` →
   `Err(DomainError::EndBeforeStart { .. })` (the renderer's
   `Cost: unavailable` trigger; no fabricated number — R16).

### Step 12 — `src/app/app_state.rs`: lookup + update_details + test declaration

12a. Extend the persistence import:
`use crate::persistence::{..., StorageError, StoredTimer, TimerRepository,
TimerTransition, TimerDetailsUpdate, TimerUpdateError};` (merge into the
existing `use crate::persistence::{...}` line alphabetically).

12b. Add both methods after `apply` (before the `#[cfg(test)]` block):

```rust
/// In-memory lookup across the active and stopped lists; `None` when the
/// id is absent. Opening an unknown id stays a silent no-op — this lookup
/// never reads the database (R13/V66).
pub fn stored_timer_by_id(&self, timer_id: i64) -> Option<&StoredTimer> {
    self.active_timers_newest_first()
        .iter()
        .find(|stored_timer| stored_timer.id() == timer_id)
        .or_else(|| {
            self.stopped_timers()
                .iter()
                .find(|stored_timer| stored_timer.id() == timer_id)
        })
}

/// Applies a name/comment-only details update through the repository and
/// reloads the lists once on success. On error it returns early WITHOUT
/// reloading — the drain records the inline error and reloads defensively
/// (R15/V64/V65).
pub fn update_details(&mut self, update: TimerDetailsUpdate) -> Result<(), TimerUpdateError> {
    self.repository.update_details(update)?;
    self.reload_from_db()?;
    Ok(())
}
```

12c. Update the module doc comment: mention the details update operation
and the in-memory by-id lookup (immediate persistence through
`TimerRepository`; the UI layer never writes SQLite directly).

12d. Append at the bottom:

```rust
#[cfg(test)]
#[path = "app_state_details_tests.rs"]
mod details_tests;
```

File grows 147 → ~175 lines (≤200 ✓).

### Step 13 — NEW `src/app/app_state_details_tests.rs` (V80)

`#[path]` child module reusing the SHARED fixtures declared from
`app_state.rs` (`use super::test_helpers::{in_memory_repository, sources,
zero_segments};` — no re-declaration needed) plus
`use super::*;`, `rusqlite::Connection` NOT needed (helpers provide it),
`crate::domain::{TimerAction, TimerState, UnixSeconds}` and
`crate::persistence::{TimerDetailsUpdate, TimerUpdateError}`. Four tests:

1. `stored_timer_by_id_finds_active_and_stopped_timers` — create two timers
   (`create_timer(UnixSeconds::new(1_700_000_000), zero_segments())` twice;
   note each `create_timer` reloads, so capture ids via
   `state.active_timers_newest_first()` before/after), stop the FIRST via
   `state.apply(TimerTransition { timer_id, action: TimerAction::Stop, at:
   UnixSeconds::new(1_700_000_100) })`, then assert both ids are found —
   one in the stopped list — and that the FIRST timer's snapshot now comes
   from the stopped list (`state().st == TimerState::Stopped`).
2. `stored_timer_by_id_returns_none_for_unknown_id` — `999` → `None`.
3. `update_details_persists_and_reloads_saved_values` — create a timer,
   `state.update_details(TimerDetailsUpdate { timer_id, name:
   "Client A".into(), comment: "note".into() }).unwrap()`; assert
   `state.active_timers_newest_first()[0].timer().name() == Some("Client A")`
   and `comment() == Some("note")` — the in-memory lists were reloaded by
   the operation itself (V64).
4. `update_details_unknown_id_fails_without_reload` — update id `999` →
   `Err(TimerUpdateError::Storage(_))` (matches!) and lists unchanged
   (same lengths before/after).

Keep ≈ 120 lines (≤200 ✓).

### Step 14 — NEW `src/app/info_window.rs` (thin egui renderer)

Rendering only: it NEVER calls `AppState`, a repository, `now_unix`, or any
domain mutation method (`Timer::rename`/`set_comment` included) — it reads
session state and queues actions (R12/V69). Target ≈ 190 lines.

14a. Imports and constants:

```rust
//! Thin egui renderer for every currently open timer info window (R14):
//! editable Name/Comment editors, Save changes/Close controls, the inline
//! save-error row, readonly details (Started/Stopped/Timezone/Rate/Cost)
//! and the complete pause/resume event list. Rendering only — it queues
//! `TabAction`s and holds no AppState, repository, clock or domain mutation
//! access. Window identity is stable per timer id; all metrics come from
//! `style`, money precision from the local formatting constant.

use eframe::egui;

use super::debounce::{DebounceAction, DebounceClock};
use super::info_window_state::{counted_cost, InfoWindows, InfoWindowSession};
use super::style;
use super::tabs::TabAction;
use crate::domain::{EventKind, Timer, TimerState, UnixSeconds};
use crate::persistence::TimerDetailsUpdate;
use crate::time::format_iso_utc;

/// Stable window-id prefix: two equal display names or a renamed window
/// must never merge egui window memory (R14).
const INFO_WINDOW_ID_PREFIX: &str = "timer_info";

/// Money formatting precision for rate and cost (R16 formatting constant,
/// not a `style.rs` visual metric).
const MONEY_DECIMAL_PLACES: usize = 2;
```

14b. Param objects (both — max-args rule):

```rust
/// Param-object exception to the max-args rule: everything one frame of
/// info-window rendering needs (R12).
pub struct InfoWindowView<'a> {
    pub windows: &'a mut InfoWindows,
    pub now: UnixSeconds,
    pub debounce: &'a mut DebounceClock,
    pub actions: &'a mut Vec<TabAction>,
}

/// Everything one open window's body needs for the current frame.
struct InfoWindowBody<'a> {
    session: &'a mut InfoWindowSession,
    timer_id: i64,
    now: UnixSeconds,
    debounce: &'a mut DebounceClock,
    actions: &'a mut Vec<TabAction>,
    close_requested: bool,
}
```

14c. `InfoWindowView::show` — top-level loop with titlebar/Close close
detection:

```rust
impl InfoWindowView<'_> {
    /// Renders every open session on the shared context and removes
    /// sessions closed via the titlebar control or the Close button (R13).
    pub fn show(&mut self, ctx: &egui::Context) {
        let InfoWindowView {
            windows,
            now,
            debounce,
            actions,
        } = self;
        let mut closed_ids: Vec<i64> = Vec::new();
        for timer_id in windows.open_session_ids() {
            let Some(session) = windows.session_mut(timer_id) else {
                continue;
            };
            if !session.is_open() {
                closed_ids.push(timer_id);
                continue;
            }
            let mut body = InfoWindowBody {
                session,
                timer_id,
                now: *now,
                debounce: &mut *debounce,
                actions: &mut *actions,
                close_requested: false,
            };
            let titlebar_closed = show_window(ctx, &mut body);
            if window_should_close(titlebar_closed, body.close_requested) {
                closed_ids.push(timer_id);
            }
        }
        for timer_id in closed_ids {
            windows.close(timer_id);
        }
    }
}
```

14d. Window construction (R14/R19 — exact builder chain):

```rust
/// Builds and shows one floating window; returns whether the titlebar
/// close control fired (egui flips the `open` flag it is given).
fn show_window(ctx: &egui::Context, body: &mut InfoWindowBody<'_>) -> bool {
    let mut open = true;
    let title = format!("Timer info — {}", body.session.timer().display_name());
    let window = egui::Window::new(title)
        .open(&mut open)
        .id(egui::Id::new((INFO_WINDOW_ID_PREFIX, body.timer_id)))
        .collapsible(false)
        .resizable(true)
        .vscroll(true)
        .default_size(egui::Vec2::new(
            style::INFO_WINDOW_DEFAULT_WIDTH,
            style::INFO_WINDOW_DEFAULT_HEIGHT,
        ));
    let _ = window.show(ctx, |ui| render_body(ui, body));
    open
}

fn window_should_close(titlebar_closed: bool, close_requested: bool) -> bool {
    titlebar_closed || close_requested
}
```

(This named helper is the sanctioned extraction of the compound close
predicate — spec R15's pattern for the single-section boolean rule; the
`if` at the call site keeps one section.)

14e. Body and sections (R14 order, top to bottom):

```rust
/// The exact R14 top-to-bottom order: editors, save/close row, error row,
/// separator + readonly details, separator + event list. `close_requested`
/// lives on the body — the Close button flips it, the show loop reads it.
fn render_body(ui: &mut egui::Ui, body: &mut InfoWindowBody<'_>) {
    render_editors(ui, body);
    render_save_row(ui, body);
    render_error_row(ui, body);
    render_readonly_details(ui, body);
    render_events(ui, body);
}

fn render_editors(ui: &mut egui::Ui, body: &mut InfoWindowBody<'_>) {
    let name_label = ui.label("Name");
    let name_edit =
        egui::TextEdit::singleline(body.session.name_draft_mut())
            .desired_width(ui.available_width());
    ui.add(name_edit).labelled_by(name_label.id);
    ui.add_space(style::INFO_WINDOW_SECTION_SPACING);
    let comment_label = ui.label("Comment");
    let comment_edit =
        egui::TextEdit::multiline(body.session.comment_draft_mut())
            .desired_width(ui.available_width())
            .desired_rows(style::INFO_COMMENT_ROWS);
    ui.add(comment_edit).labelled_by(comment_label.id);
}

fn render_save_row(ui: &mut egui::Ui, body: &mut InfoWindowBody<'_>) {
    ui.add_space(style::INFO_WINDOW_SECTION_SPACING);
    ui.horizontal_wrapped(|row| {
        render_save_button(row, body);
        render_close_button(row, body);
    });
}

fn render_save_button(ui: &mut egui::Ui, body: &mut InfoWindowBody<'_>) {
    let save_enabled =
        save_changes_enabled(body.session, body.timer_id, body.debounce);
    let response = ui.add_enabled(save_enabled, egui::Button::new("Save changes"));
    if response.clicked() {
        body.debounce.mark_used(body.timer_id, DebounceAction::SaveDetails);
        body.session.clear_save_error();
        body.actions.push(TabAction::SaveTimerDetails {
            update: TimerDetailsUpdate {
                timer_id: body.timer_id,
                name: body.session.name_draft().to_string(),
                comment: body.session.comment_draft().to_string(),
            },
        });
    }
}

fn render_close_button(ui: &mut egui::Ui, body: &mut InfoWindowBody<'_>) {
    if ui.button("Close").clicked() {
        body.close_requested = true;
    }
}

/// Compound Save predicate behind a named helper (R15): dirty AND gated.
fn save_changes_enabled(
    session: &InfoWindowSession,
    timer_id: i64,
    debounce: &DebounceClock,
) -> bool {
    session.is_dirty() && debounce.allow(timer_id, DebounceAction::SaveDetails)
}

fn render_error_row(ui: &mut egui::Ui, body: &InfoWindowBody<'_>) {
    if let Some(error) = body.session.save_error() {
        ui.label(
            egui::RichText::new(format!("Timer details update error: {error}"))
                .color(ui.visuals().error_fg_color),
        );
    }
}

fn render_readonly_details(ui: &mut egui::Ui, body: &InfoWindowBody<'_>) {
    let timer = body.session.timer();
    ui.add_space(style::INFO_WINDOW_SECTION_SPACING);
    ui.separator();
    ui.label(format!("Started: {}", format_iso_utc(timer.started_at())));
    render_stopped_row(ui, timer);
    ui.label(format!("Timezone: {}", timer.timezone()));
    render_rate_and_cost_rows(ui, timer, body.now);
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

fn render_rate_and_cost_rows(ui: &mut egui::Ui, timer: &Timer, now: UnixSeconds) {
    let Some(rate) = timer.hourly_rate() else {
        return;
    };
    ui.label(format!(
        "Hourly rate: {:.PREC$} / hour",
        rate.amount(),
        PREC = MONEY_DECIMAL_PLACES
    ));
    match counted_cost(timer, now) {
        Ok(Some(cost)) => ui.label(format!(
            "Cost: {:.PREC$}",
            cost,
            PREC = MONEY_DECIMAL_PLACES
        )),
        Ok(None) | Err(_) => ui.label("Cost: unavailable"),
    };
}

fn render_events(ui: &mut egui::Ui, body: &InfoWindowBody<'_>) {
    ui.add_space(style::INFO_WINDOW_SECTION_SPACING);
    ui.separator();
    ui.label(egui::RichText::new("Pause/resume events").strong());
    let events: Vec<&crate::domain::TimerEvent> =
        body.session.pause_resume_events().collect();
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
```

14f. Pinned egui **0.31.1** API facts (verified; do not restyle):
- `egui::Window::new(impl Into<WidgetText>)` accepts a `String` title;
  `.open(&mut bool)` flips the flag when the titlebar close control fires;
  `.id(impl Into<Id>)` overrides the title-derived id (mandatory here since
  the title is dynamic); `.collapsible(false)`, `.resizable(true)`,
  `.vscroll(true)`, `.default_size(impl Into<Vec2>)` all exist;
  `Window::show(&ctx, closure)` runs the closure and returns
  `Option<InnerResponse<_>>` — ignore it via `let _ =` (the closure still
  runs; that frame still draws once when the close click fires, and the
  session is removed at the end of this frame).
- `egui::Id::new(impl Hash)` accepts the `(&'static str, i64)` tuple.
- `TextEdit::singleline(&mut String)` / `multiline(&mut String)`,
  `.desired_width(f32)` (NOT `f32::INFINITY` — that disables automatic
  wrapping), `.desired_rows(usize)`, `Response::labelled_by(Id)`,
  `ui.visuals().error_fg_color` all exist.
- Enter in the singleline Name editor only ends that editor's focus — it
  can never submit the Save action; Enter in the multiline Comment editor
  inserts a newline. No custom key handlers are added (R15/V63).

14g. Implementation note on the `Close` button: `close_requested` lives ONLY
on the `InfoWindowBody` field (initialized `false` per frame in Step 14c);
`render_close_button` flips it and the show loop reads it after
`show_window` returns — no separate local, no borrow conflict with the
`&mut open` the `Window` holds. Close is NOT debounced and queues NO
`TabAction` (R13).

### Step 15 — NEW `src/app/action_drain.rs` (extracted dispatcher)

Egui-free (R12). Target ≈ 130 lines. Handles Create/Apply EXACTLY as
before plus OpenInfo/SaveTimerDetails, using the param object for
`AppState`, `InitialTimeDraft`, and `InfoWindows`; reads `now_unix()` only
for Create/Apply (R18/V77):

```rust
//! Egui-free post-render dispatcher: drains queued `TabAction`s against the
//! app state, the info-window sessions and the creation draft. Extracted
//! from the shell (`tempus_deck_app`) so the shell stays below the file
//! limit. Clock reads: exactly one `now_unix()` per drained CreateTimer or
//! Apply; OpenInfo and SaveTimerDetails read no clock (R18/V77).

use super::app_state::AppState;
use super::clock::now_unix;
use super::info_window_state::InfoWindows;
use super::initial_time_draft::InitialTimeDraft;
use super::tabs::TabAction;
use crate::domain::{OffsetSegments, TimerAction};
use crate::persistence::{TimerDetailsUpdate, TimerTransition, TimerUpdateError};

/// Param-object exception to the max-args rule: everything one drain owns.
pub struct ActionDrain<'a> {
    pub app_state: &'a mut AppState,
    pub initial_time_draft: &'a mut InitialTimeDraft,
    pub info_windows: &'a mut InfoWindows,
}

impl ActionDrain<'_> {
    /// Processes actions in queue order. After EVERY Create/Apply/Save
    /// outcome — success or defensive error recovery — open snapshots are
    /// synchronized (R18).
    pub fn drain(&mut self, actions: Vec<TabAction>) {
        for tab_action in actions {
            match tab_action {
                TabAction::CreateTimer { initial_segments } => {
                    self.drain_create(initial_segments);
                }
                TabAction::Apply { timer_id, action } => {
                    self.drain_apply(timer_id, action);
                }
                TabAction::OpenInfo { timer_id } => {
                    self.drain_open_info(timer_id);
                }
                TabAction::SaveTimerDetails { update } => {
                    self.drain_save_details(update);
                }
            }
        }
    }

    /// Existing create path: one drain-time `now` read; the draft resets to
    /// 00:00:00 ONLY after the full create/save/reload success (V44/V45);
    /// errors keep the draft and reload defensively.
    fn drain_create(&mut self, initial_segments: OffsetSegments) {
        let outcome = self.app_state.create_timer(now_unix(), initial_segments);
        if outcome.is_ok() {
            self.initial_time_draft.reset();
        }
        self.reload_on_error(&outcome);
        self.synchronize_info_windows();
    }

    /// Existing apply path: one drain-time `now` read; pause/resume/stop
    /// refresh open snapshots without closing or moving windows (R13/V67).
    fn drain_apply(&mut self, timer_id: i64, action: TimerAction) {
        let outcome = self
            .app_state
            .apply(TimerTransition { timer_id, action, at: now_unix() });
        self.reload_on_error(&outcome);
        self.synchronize_info_windows();
    }

    /// Opens the session from in-memory state only; an unknown id is a
    /// silent no-op with NO DB read or error surface (R13/V66). Repeated
    /// opens are idempotent and never reset drafts/error/snapshot.
    fn drain_open_info(&mut self, timer_id: i64) {
        if let Some(stored_timer) = self.app_state.stored_timer_by_id(timer_id) {
            self.info_windows.open(stored_timer);
        }
    }

    /// Name/comment-only update with NO clock read (R18/V77). Success:
    /// `update_details` already reloaded once — snapshots sync, then the
    /// saved session adopts canonical trimmed drafts and clears its error
    /// (V64). Failure: the full error display string goes to that window's
    /// inline error row, both raw drafts are preserved, the window stays
    /// open, and ONE defensive reload runs (R15/V65).
    fn drain_save_details(&mut self, update: TimerDetailsUpdate) {
        let timer_id = update.timer_id;
        let outcome = self.app_state.update_details(update);
        if let Err(error) = &outcome {
            self.info_windows
                .record_save_error(timer_id, error.to_string());
        }
        self.reload_on_error(&outcome);
        self.synchronize_info_windows();
        if outcome.is_ok() {
            self.info_windows.reconcile_saved_drafts(timer_id);
        }
    }

    /// Common error path: one defensive reload attempt, outcome ignored
    /// (no logging dependency — established Wave 2 policy, R15).
    fn reload_on_error(&mut self, outcome: &Result<(), TimerUpdateError>) {
        if outcome.is_err() {
            let _ = self.app_state.reload_from_db();
        }
    }

    /// Snapshot synchronization (R13/R18): replaces every open session's
    /// presentation snapshot from the reloaded in-memory lists (active ∪
    /// stopped) and closes sessions whose id is genuinely absent. Dirty
    /// drafts and save errors survive; only a successful save reconciles
    /// drafts (R15).
    fn synchronize_info_windows(&mut self) {
        let present_ids: Vec<i64> = self
            .app_state
            .active_timers_newest_first()
            .iter()
            .chain(self.app_state.stopped_timers().iter())
            .map(|stored_timer| stored_timer.id())
            .collect();
        for stored_timer in self
            .app_state
            .active_timers_newest_first()
            .iter()
            .chain(self.app_state.stopped_timers().iter())
        {
            self.info_windows
                .refresh_snapshot(stored_timer.id(), stored_timer.timer().clone());
        }
        self.info_windows.close_absent(&present_ids);
    }
}
```

No tests here (pure composition over tested primitives; the shell and
drain are untested per conventions §8).

### Step 16 — `src/app/tempus_deck_app.rs`: own `InfoWindows`, render windows, delegate the drain

16a. Imports — remove `use crate::domain::OffsetSegments;` and
`use crate::persistence::{TimerTransition, TimerUpdateError};`; add:

```rust
use super::action_drain::ActionDrain;
use super::info_window::InfoWindowView;
use super::info_window_state::InfoWindows;
use crate::domain::UnixSeconds;
```

(`use super::clock::now_unix;` STAYS — the one display read per frame.)

16b. Struct + constructor: add field `info_windows: InfoWindows` (after
`initial_time_draft`); initialize in `with_state` with
`info_windows: InfoWindows::default()`. Update the module doc comment:
the shell also renders all currently open info windows with the frame's
`now` and delegates the action drain to `action_drain`.

16c. Delete the private `drain_actions` match body AND the
`create_timer_with` helper (both moved to `action_drain.rs`); replace with:

```rust
/// Drains deferred actions through the extracted egui-free dispatcher
/// (create/apply semantics unchanged; OpenInfo/SaveTimerDetails added).
fn drain_actions(&mut self, actions: Vec<TabAction>) {
    let mut drain = ActionDrain {
        app_state: &mut self.app_state,
        initial_time_draft: &mut self.initial_time_draft,
        info_windows: &mut self.info_windows,
    };
    drain.drain(actions);
}

/// Renders all currently open info windows with the same frame `now`
/// (R18 order: cards → windows → drain → repaint) and removes sessions
/// closed via the titlebar control or the Close button.
fn show_info_windows(
    &mut self,
    ctx: &egui::Context,
    now: UnixSeconds,
    actions: &mut Vec<TabAction>,
) {
    let view = InfoWindowView {
        windows: &mut self.info_windows,
        now,
        debounce: &mut self.debounce,
        actions,
    };
    view.show(ctx);
}
```

16d. `update` — the frame order is FIXED (R18/V77):

```rust
fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
    self.apply_initial_window_size_once(ctx);
    let mut actions = Vec::new();
    let now = now_unix();
    egui::CentralPanel::default().show(ctx, |ui| {
        let Self {
            app_state,
            debounce,
            selected_tab,
            initial_time_draft,
            ..
        } = self;
        let mut tab_view = TabView {
            app_state: &*app_state,
            selected: selected_tab,
            now,
            debounce,
            initial_time_draft,
            actions: &mut actions,
        };
        tab_view.show(ui);
    });
    self.show_info_windows(ctx, now, &mut actions);
    self.drain_actions(actions);
    // Repaint-on-tick (D5) — UNCHANGED single post-drain call site.
    if self.app_state.has_running_timers() {
        ctx.request_repaint_after(Duration::from_millis(TICK_INTERVAL_MS));
    }
}
```

The shell shrinks 141 → ~125 lines (≤200 ✓).

### Step 17 — `src/app/mod.rs`: private declarations

Add in alphabetical position (NO `pub use` — no crate-level re-export,
R12/V84; siblings reach them via `super::`):

```rust
mod action_drain;
mod info_window;
mod info_window_state;
```

(final declaration order: `action_drain`, `app_state`, `boot_error`,
`clock`, `data_dir`, `debounce`, `info_window`, `info_window_state`,
`initial_time_draft`, `initial_time_input`, `style`, `tabs`,
`tempus_deck_app`, `timer_card`, `window_sizing`.) Extend the module doc
comment's list with the info-window session state, the info-window
renderer, and the extracted action dispatcher.

### Step 18 — Container gate (implementer-run, required before commit)

1. Call the `alpine-vm` MCP `vm_status` first (expect
   `running | sshReachable: true`).
2. Run via `alpine-vm_vm_run_command` (timeout ≥ 600000 ms — full rebuild):
   `docker compose -f /multi-time-counter/docker-compose.yml run --rm rust sh scripts/dev-checks.sh`
3. Expected: exit code **0**, four `PASS` lines (`fmt-check`, `check`,
   `test`, `clippy`) and a final `ALL CHECKS PASSED`. Test count = existing
   172 + 32 new (11 session + 7 derived + 4 AppState-details + 4 new
   debounce + 6 persistence) = **≈ 204, all green** (moving the 5 debounce
   tests changes no count).
4. If `fmt-check` fails: rerun with
   `docker compose -f /multi-time-counter/docker-compose.yml run --rm rust cargo fmt`
   then rerun the gate.
5. If `clippy` flags a dead field/method or a lint in the new code: fix
   ONLY per this plan's specifications (e.g. the session `open` flag is
   read by `is_open()` and by the Step 14 loop precondition — do not delete
   it); anything requiring a DESIGN change ⇒ STOP and report to the caller.
6. MCP caveat: cargo stderr may be missing from captured output — the
   **exit code is authoritative**; logs land under `logs/checks/`
   (gitignored).

### Step 19 — Commit (implementer)

1. `git status` + read `.gitignore`; ensure no `logs/`, `dist/`, or other
   ignored artifacts are staged, and NO `.md` plan/spec file is staged.
2. Stage exactly the touched files:
   `src/app/mod.rs`, `src/app/style.rs`, `src/app/window_sizing_tests.rs`,
   `src/app/debounce.rs`, `src/app/debounce_tests.rs`,
   `src/app/tabs.rs`, `src/app/timer_card.rs`,
   `src/app/info_window.rs`, `src/app/info_window_state.rs`,
   `src/app/info_window_state_tests.rs`,
   `src/app/info_window_derived_tests.rs`,
   `src/app/action_drain.rs`, `src/app/tempus_deck_app.rs`,
   `src/app/app_state.rs`, `src/app/app_state_details_tests.rs`,
   `src/persistence/mod.rs`, `src/persistence/statements.rs`,
   `src/persistence/timer_details_update.rs`,
   `src/persistence/timer_repository.rs`,
   `src/persistence/tests/mod.rs`,
   `src/persistence/tests/timer_details_update_tests.rs`.
3. Single commit (repo convention):
   ```
   feat(app): add per-timer info window with name/comment editing
   ```
   Body (2–4 bullets): floating egui::Window per timer (idempotent open,
   snapshot sync on lifecycle/save, close discards drafts); explicit
   debounced Save commits name+comment through a transactional
   name/comment-only repository update with inline `TimerUpdateError`
   display; Info button on every card (Stopped cards too) and
   `CARD_HEIGHT_ESTIMATE` 176→208; app-level `DebounceAction` gate keys and
   extracted `action_drain`.
4. **DO NOT push.** Push is restricted to Step 5 of the wave plan and only
   to `origin`.

---

## 4. Testing Plan Summary

| Where | What | Checks served |
|---|---|---|
| `src/app/info_window_state_tests.rs` (11 tests, `#[path]`) | blank/raw draft init; idempotent open; multiple ids; close discard + reopen freshness; snapshot replace; dirty+error preservation across sync; success reconciliation; absent-id close; save-error record/ignore | V63, V64, V66, V67, V72, V78 |
| `src/app/info_window_derived_tests.rs` (7 tests, `#[path]`) | complete ordered pause/resume-only filter; empty filter; cost None/zero/running-follows-now/paused+stopped frozen/elapsed-error propagation | V60, V61, V78 |
| `src/app/app_state_details_tests.rs` (4 tests, `#[path]`, shared `test_helpers`) | by-id lookup across active+stopped, unknown id; `update_details` reload-on-success; unknown-id failure without reload | V64, V66, V80 |
| `src/app/debounce_tests.rs` (5 moved + 4 new) | 299/300 ms boundaries for OpenInfo/SaveDetails; Transition/Open/Save cross-key independence; Save does not block Open; creation gate independence preserved | V68, V80 |
| `src/persistence/tests/timer_details_update_tests.rs` (6 tests) | name/comment-only update in running/paused/stopped; blank→`None` normalization + ISO fallback; domain-equality of every other field/event; unknown-id failure | V70, V79 |
| `src/app/window_sizing_tests.rs` (numbers only) | `CARD_HEIGHT_ESTIMATE` 208 expectations incl. unchanged floor/cap precedence | V74 |

Testing conventions honored: egui-free logic carries its own tests (inline
or `#[path]` split files; `info_window_state.rs` uses two `#[path]` files to
respect the 200-line rule); in-memory SQLite via the existing
`persistence/tests/fixtures.rs`; rendering files (`info_window.rs`,
`action_drain.rs`, `timer_card.rs`, `tabs.rs`, `tempus_deck_app.rs`) stay
thin and UNTESTED — egui rendering itself is untested by convention
(docs/egui-ui-conventions.md §8). No egui imports in
`info_window_state.rs`, `app_state.rs`, or `action_drain.rs`.

---

## 5. Verification (expected state)

- `alpine-vm_vm_status` → `running | sshReachable: true`.
- `docker compose -f /multi-time-counter/docker-compose.yml run --rm rust sh scripts/dev-checks.sh`
  → exit **0**, `ALL CHECKS PASSED`, ≈ 204 tests green (Step 18).
- Static spot-checks the implementer (or reviewer) performs by reading source:
  - V56: `info_window.rs` uses `egui::Window` with stable
    `("timer_info", id)` identity, dynamic title, `.collapsible(false)`,
    `.resizable(true)`, `.vscroll(true)`, R19 default size; NO
    `show_viewport` / second viewport / modal anywhere (`git grep
    show_viewport src/` → empty).
  - V57: exact per-state button order in `timer_card.rs::render_buttons`;
    `render_info_button` marks `OpenInfo` then queues `TabAction::OpenInfo`;
    no inline persistence/AppState call.
  - V58 (Task 3 preservation): `render_name` still renders
    `display_name()` unconditionally; `render_timestamp` still renders
    Started for every state and Stopped for stopped cards; History uses the
    same stopped cards; `--:--:--` and `-` fallbacks untouched.
  - V59–V61: R14 body order in `render_body` (Name, Comment, Save/Close,
    error, Started, Stopped-if-stopped, Timezone, rate/cost-if-rate,
    events); timestamps via `format_iso_utc` only; `Timezone:` row reads
    `timer.timezone()`, never `machine_timezone()`; money rows only when
    rate is `Some`; `Cost: unavailable` on `Err`.
  - V62: both editors + Save usable in all states (no state check anywhere
    in the editors); stopped cards have no lifecycle buttons and NO inline
    editors — History's only edit route is Info.
  - V63: Save enabled only via `save_changes_enabled` (dirty AND gate);
    click marks gate → clears error → clones raw drafts into one
    `TimerDetailsUpdate` → queues; Close discards (no implicit save).
  - V65/V66/V67: error row text/format in `render_error_row`; idempotent
    open via `entry().or_insert_with`; stop-while-open keeps the window via
    `synchronize_info_windows` (snapshot from the stopped list); genuine
    absence closes via `close_absent`.
  - V68: `DebounceAction` enum with exactly three variants;
    `DebounceClock` map keyed `(i64, DebounceAction)`; domain `TimerAction`
    unchanged (`src/domain/timer_state.rs` untouched).
  - V69: `TabAction` variants carry `timer_id` / cloned `TimerDetailsUpdate`;
    `action_drain.rs` match is exhaustive; renderers contain no
    `AppState`/repository/domain-mutation/SQL calls.
  - V70: `update_details` loads, calls only `rename`/`set_comment`, writes
    only name/comment in one transaction; `UPDATE_TIMER_DETAILS_SQL` in
    `statements.rs`; `SCHEMA_VERSION`/DDL untouched.
  - V71: no new `Timer` accessor/field (`src/domain/timer.rs` untouched);
    R16 accessors used directly.
  - V72: sessions cloned only in `open`/`refresh_snapshot`; rendering loop
    calls no `AppState` lookup, no bulk clone, no sort, no SQLite read.
  - V73: exactly the four new `style.rs` constants + the amended
    `CARD_HEIGHT_ESTIMATE`; `MONEY_DECIMAL_PLACES` is the sole additional
    (non-style) formatting constant.
  - V74: Step 2's numbers; `fit_window_to_content` still first-frame only;
    no info open/close/edit path calls it.
  - V76: both editors `.labelled_by(...)` their visible labels; full-word
    Info/Save changes/Close labels.
  - V77: one display `now_unix()` per frame shared by cards and windows;
    one now per drained Create/Apply ONLY (`drain_open_info` /
    `drain_save_details` contain no `now_unix`); exactly one post-drain
    `request_repaint_after` call site, still running-only.
  - V81: O(open windows + displayed events) frame work; repository I/O only
    at boot/Create/Apply/Save/defensive reload.
  - V84: `git diff --stat` shows ONLY the files listed in Step 19.
- Operator (Windows GUI) checks — V56/V57/V59/V62/V63/V66/V67 halves,
  V75/V76/V82 — are recorded later in 4.5a (wave-end verification), NOT in
  this step.

---

## 6. Git Steps

- Baseline: tree with only the two untracked plan/spec `.md` files, on
  `feat/wave3-timer-lifecycle-ui` (Step 0).
- One commit after the green gate (Step 19):
  `feat(app): add per-timer info window with name/comment editing`.
- No push, no merge, no branch ops, no version bump (0.1.0 stays — Wave 2
  precedent), no changelog entries (Wave 6).

---

## 7. Docs Touchpoints to Record for 4.4 (docs-specialist; NOT written now)

- `.agent/project-structure.md`: add to `app/` — `info_window.rs` (thin
  renderer for all open info windows; no tests), `info_window_state.rs`
  (egui-free `InfoWindows`/`InfoWindowSession` + `counted_cost`; two
  `#[path]` test files), `action_drain.rs` (extracted post-render
  dispatcher), `debounce_tests.rs`, `app_state_details_tests.rs`; add to
  `persistence/` — `timer_details_update.rs` (DTO) and
  `tests/timer_details_update_tests.rs`; refresh one-liners for
  `timer_card.rs` (Info button in every state), `tabs.rs` (OpenInfo /
  SaveTimerDetails variants), `tempus_deck_app.rs` (owns `InfoWindows`,
  renders open windows, delegates the drain), `app_state.rs`
  (`stored_timer_by_id`, `update_details`), `debounce.rs`
  (`DebounceAction` keys), `style.rs` (new constants, amended estimate),
  `window_sizing.rs`, `timer_repository.rs` (`update_details`),
  `statements.rs`; REMOVE "info window (Wave 3)" from the planned list.
- `.agent/project-info/architecture.md`: Module Map `app/` bullets for the
  three new modules + persistence DTO; Data Flow: name/comment Save path
  (queue → drain → `AppState::update_details` → transactional repository
  update → one reload → snapshot sync + draft reconciliation); note the
  History edit route (info window only) and that lifecycle actions refresh
  open snapshots; Working Notes: app-level `DebounceAction` gate keys.
- `docs/egui-ui-conventions.md`: §4 (Info button in the tertiary row of
  every card state; History cards keep no inline editors — edit via Info);
  §5 (`DebounceAction` { Transition, OpenInfo, SaveDetails } keyed per
  timer id; Save gate applies to accepted commits, typing stays enabled);
  §7 (new TabAction variants; drain in `action_drain.rs`; snapshot sync
  after every Create/Apply/Save); §8 (new test file placement); §11 (the
  four new constants + `CARD_HEIGHT_ESTIMATE` 208); new short section for
  the info-window pattern (floating egui::Window, stable
  `("timer_info", id)` identity, idempotent open, close discards drafts).
- Explicitly NOT: `CHANGELOG.md`, README, version files.

---

## 8. Cross-Check vs 4.1a Spec (V56–V84) and TODO Tasks 2+3

| Spec item | Covered by |
|---|---|
| R11 in-app floating `egui::Window` decision | §1.1, Step 14d, V56 static check |
| R12 component table (exact files/responsibilities) | Steps 3–17 (one-to-one; `InfoWindowView` param object in `info_window.rs`; `TimerCard` gains no args; DTO private mod + single re-export) |
| R12 session contract (BTreeMap, one per timer, snapshot rules, `open_timer` private 2-arg ctor, drafts from `unwrap_or("")`) | Step 10 (exact methods), Step 11 tests 1–4 |
| R13 opening order/idempotence/multiplicity/silent miss | Steps 9d, 15 (`drain_open_info`), 11 tests 3–4, 9 |
| R13 close semantics (titlebar + Close button, discard, no restore, tab-switch keeps windows, shutdown discards) | Step 14c/14e (`close_requested`), Step 10 `close`, Step 11 test 5; no persistence of sessions anywhere |
| R13 stop/pause/resume while open; genuine absence closes | Steps 15 (`synchronize_info_windows`), 11 tests 6–7, 9 |
| R14 layout + readonly contract (exact order, stable id, title, `.open/.id/.collapsible(false)/.resizable(true)/.vscroll(true)`, default size, labelled_by, wrapping, error color, `-` fallback, captured timezone, rate/cost rows, `No pause/resume events.`) | Steps 14d–14e, Step 1 constants |
| R15 explicit commit model, compound dirty+gate helper, accepted-click order, success/failure paths | Steps 14e (`save_changes_enabled`, `render_save_button`), 15 (`drain_save_details`), 10 (`reconcile_saved_drafts`, `record_save_error`) |
| R16 existing accessors only + cost helper + `pause_resume_events` + `Cost: unavailable` + money precision | Steps 10 (`counted_cost`, `pause_resume_events`), 14e; no domain change (V71) |
| R17 Task 3 visibility rules + History edit decision | §1.6, Step 9 (Info button only), V58/V62 static checks; NO card rebuild |
| R18 `DebounceAction` keys, independence, drain ordering, clock discipline, test relocation | Steps 7, 8, 14, 15, 16 |
| R19 four style constants, `CARD_HEIGHT_ESTIMATE` 208 + amended size expectations, labelled_by, non-modal, no auto-fit | Steps 1, 2, 14 |
| R20 V56–V84 | §4/§5 mapping; operator-only halves flagged for 4.5a |
| R21 non-goals | §2 scope guards |
| TODO Task 2 (info button opens second window with name, comment, start/stop ISO, ALL pause/resume events, timezone, rate/cost when set; name+comment editable in ANY state, rest readonly esp. stopped) | Steps 10, 14, 15 (all data present + editable drafts in all states; stop freezes only non-name/comment data) |
| TODO Task 3 (running: name+start ISO always visible; stopped: end ISO always visible; History rows readonly except name+comment) | Step 9 (preservation + Info as the only edit route), V58/V62 checks |

Plan verified against both sources — no uncovered requirement, no invented
scope. Ready for implementation (4.2).
