# Implementation Plan — Wave 3 Task 1: Initial Time (Backdating) Input (Cycle A, sub-step 4.1b)

> **Caller context:** step 4.1b of Cycle A (TODO Task 1) in
> `.kilo/plans/20261213-wave3-timer-lifecycle-ui.md`. Requirements input:
> **`.kilo/plans/20261213-wave3-task1-backdating-frontend-spec.md` (4.1a) —
> BINDING.** Its R0–R9 and acceptance checks **V36–V55** are the verification
> criteria. TODO source:
> `.agent/todos/20261209/20261209-todo-5-wave3-timer-lifecycle-ui.md`, Task 1
> only. Branch: `feat/wave3-timer-lifecycle-ui` (verified present).
> Implementer: **JUNIOR under 50% restriction** — every structural decision is
> encoded here; do not redesign, do not deviate. Any deviation needs a
> planner-approved spec amendment first.

---

## 1. High-Level Approach Summary

The domain already implements backdating (`InitialOffset::from_segments` +
`Timer::start` shifting `started_at` back and stamping the `Started` event with
the backdated instant; persistence already stores
`initial_offset_seconds = created_at - started_at`). This task is UI-only data
plumbing:

1. Add a **private transient draft** (`InitialTimeDraft`, egui-free) owned by
   `TempusDeckApp` — three `u32` segments, default all-zero, reset only after a
   successful create.
2. Add a **thin egui renderer** (`InitialTimeInput`) for the
   `Initial time: HH ⊢drag⋮ : MM : SS` row using `egui::DragValue` with a
   custom two-digit formatter and a strict `u32` parser.
3. **Extend the existing creation path** — no second production route:
   `TabAction::CreateTimer { initial_segments }` carries a copied
   `OffsetSegments`; `AppState::create_timer(now, initial_segments)` validates
   through `InitialOffset::from_segments` and builds the existing
   `TimerStartRequest`; the shell resets the draft only on `Ok`.
4. The single existing **creation debounce gate** (`allow_creation` /
   `mark_creation_used`, 300 ms) now disables the three editors AND the
   `New timer` button via the same per-frame boolean.
5. Window sizing: height formula gains exactly 40 pt (two new `style.rs`
   constants), before floor/monitor-cap order unchanged.

No domain, persistence, SQL, clock, repaint-cadence, or `timer_card.rs`
changes. Two new `app/` modules, private `mod` declarations, plus the extended
creation data path and its tests.

---

## 2. Scope Guards (implementer MUST NOT)

- Touch `src/domain/*`, `src/persistence/*`, `src/time/*`, `src/main.rs`,
  `src/app/timer_card.rs`, `src/app/clock.rs`, `src/app/data_dir.rs`,
  `src/app/boot_error.rs`, `src/lib.rs`.
- Change `src/app/debounce.rs` — existing `DebounceClock` API is reused as-is.
- Add any error dialog/toast/inline-error label, loading state, success toast,
  Set/Apply button, reset button, calendar picker, combined text field, slider,
  or spinner buttons (spec R3/R9).
- Touch Q1 (paused-only stale frame), repaint cadence, `TICK_INTERVAL_MS`,
  `dev-checks.sh`, version number, `CHANGELOG.md`.
- Add new dependencies or edit `Cargo.toml`/`Cargo.lock`.
- Write any docs (structure/architecture/conventions updates happen in 4.4 —
  see §9 notes only).
- Implement Tasks 2–5 (info window, visibility rules, wiring polish, docs).

---

## 3. Ordered Implementation Steps

### Step 0 — Git baseline (no code)

1. `git status` — expect a clean tree (only untracked gitignored artifacts
   allowed). `git branch --show-current` — must print
   `feat/wave3-timer-lifecycle-ui`. If the tree is dirty, STOP and report to
   the caller; do not commit unrelated work.
2. Read `.gitignore` (pre-commit awareness: `logs/`, `dist/`, `target/` are
   excluded; the Docker target volume keeps `target/` out of the repo anyway).

### Step 1 — `src/app/style.rs`: add the two new constants

Insert both after `pub const WINDOW_FIXED_HEIGHT` (window-sizing group):

```rust
/// Vertical gap between the initial-time input row and the `New timer` button.
pub const INITIAL_TIME_ACTION_SPACING: f32 = 8.0;
/// Conservative single-row allowance for the initial-time input row in the
/// launch window height estimate.
pub const INITIAL_TIME_INPUT_HEIGHT_ESTIMATE: f32 = 32.0;
```

Extend the module doc comment's first paragraph with one sentence noting the
two creation-input constants (keep the doc terse; values are pinned by spec
R7). **No other constant, color, icon, or editor-width constant is allowed.**

### Step 2 — `src/app/window_sizing.rs` + `src/app/window_sizing_tests.rs`

2a. In `content_size`, replace the height line:

```rust
let height = style::WINDOW_FIXED_HEIGHT
    + style::INITIAL_TIME_INPUT_HEIGHT_ESTIMATE
    + style::INITIAL_TIME_ACTION_SPACING
    + list_height(count);
```

Add one doc-comment sentence: the estimate includes the creation input row
(input row + gap) that sits above the card list. Width formula, floor, and
monitor-cap order are UNCHANGED.

2b. Update the `#[path]` test file `src/app/window_sizing_tests.rs` — change
ONLY these numeric expectations (each derived from
`144 + 32 + 8 = 184` base height; spec R7/V49 supersedes the Wave 2 V31
numbers):

| Test | Old | New |
|---|---|---|
| `empty_content_floors_at_minimum` | `(560.0, 320.0)` | unchanged (232 → floor 320) |
| `single_card_exactly_meets_the_height_floor` | `(560.0, 320.0)` | unchanged (360 → floor 320) |
| `two_cards_exceed_the_height_floor` | `(560.0, 508.0)` | `(560.0, 548.0)` |
| `larger_tab_drives_the_estimate` `(1,3)` | `(560.0, 696.0)` | `(560.0, 736.0)` |
| `larger_tab_drives_the_estimate` `(2,5)` | `(560.0, 1072.0)` | `(560.0, 1112.0)` |
| `long_list_is_capped_by_the_screen` | `(560.0, 900.0)` | unchanged |
| `tiny_screen_wins_over_the_floor` | `(400.0, 300.0)` | unchanged |
| `no_screen_applies_no_cap` | `18932.0` | `18972.0` |

Equality assertions inside `larger_tab_drives_the_estimate` and
`width_is_independent_of_counts` remain valid without edits.

### Step 3 — NEW `src/app/initial_time_draft.rs` (egui-free draft + helpers)

Create with exactly this public surface (all items `pub` inside the module; the
module itself stays private — see Step 5). No egui imports. Target ≈130 lines.

```rust
//! Transient creation draft for the Running tab's initial-time (backdating)
//! input: three u32 segments plus pure text helpers. UI-session state only —
//! never persisted, never stored in `AppState`. Egui-free by design.

use crate::domain::OffsetSegments;

pub struct InitialTimeDraft {
    segments: OffsetSegments, // private per spec R1
}

impl Default for InitialTimeDraft {
    fn default() -> Self {
        Self {
            segments: OffsetSegments { hours: 0, minutes: 0, seconds: 0 },
        }
    }
}

impl InitialTimeDraft {
    /// Copy for the queued action payload; later edits cannot alter it.
    pub fn segments(&self) -> OffsetSegments {
        self.segments
    }

    /// Mutable access for the input renderer only.
    pub fn segments_mut(&mut self) -> &mut OffsetSegments {
        &mut self.segments
    }

    /// Every subsequent new-timer draft starts at 00:00:00 (same value as `Default`).
    pub fn reset(&mut self) {
        *self = Self::default();
    }
}

/// Accepts an optionally whitespace-padded base-10 `u32`; empty, negative,
/// fractional, nonnumeric, or overflowing text yields `None`.
pub fn parse_segment(text: &str) -> Option<u32> {
    text.trim().parse::<u32>().ok()
}

/// At least two digits with leading zeroes; hours above 99 keep every digit.
pub fn format_segment(value: u32) -> String {
    format!("{value:02}")
}
```

Inline tests at the bottom (`#[cfg(test)] mod tests`), covering exactly:

1. `default_draft_is_all_zero`
2. `segments_returns_a_copy` — mutate the returned copy, assert draft unchanged
3. `reset_clears_nonzero_segments` — set `1/2/3` via `segments_mut`, `reset`,
   assert all zero
4. `parse_segment_accepts_plain_and_whitespace_padded_digits` — `"0"`, `" 7 "`,
   `"0009"`
5. `parse_segment_rejects_empty_text` — `""`, `"   "`
6. `parse_segment_rejects_negative_text` — `"-1"`
7. `parse_segment_rejects_fractional_text` — `"1.5"`
8. `parse_segment_rejects_nonnumeric_text` — `"abc"`
9. `parse_segment_rejects_overflowing_text` — `"4294967296"`
10. `parse_segment_accepts_the_u32_maximum` — `"4294967295"` → `Some(4_294_967_295)`
11. `format_segment_pads_to_two_digits` — `0`→`"00"`, `7`→`"07"`, `59`→`"59"`
12. `format_segment_keeps_digits_above_99` — `100`→`"100"`, `12_345`→`"12345"`

**Line-budget fallback (deterministic):** if the file exceeds 200 lines, move
the test module verbatim into `src/app/initial_time_draft_tests.rs` and declare
it with `#[cfg(test)] #[path = "initial_time_draft_tests.rs"] mod tests;`
(mirrors `window_sizing.rs`). Inline is the primary choice.

### Step 4 — NEW `src/app/initial_time_input.rs` (thin egui renderer)

Rendering only: no action draining, no `AppState`/domain construction, no
repository access, no buttons. Target ≈100 lines.

```rust
//! Thin renderer for the Running tab's initial-time input row:
//! `Initial time:` label, monospace HH/MM/SS labels and colon separators, and
//! one DragValue editor per segment. Rendering only — no action draining, no
//! domain construction, no repository access, no button creation.

use std::ops::RangeInclusive;

use eframe::egui;

use super::initial_time_draft::{format_segment, parse_segment, InitialTimeDraft};
use crate::domain::OffsetSegments;

/// MM/SS clamp: committed values above 59 become 59; no rollover to the next segment.
const MAX_MINUTE_OR_SECOND: u32 = 59;
/// One unit per dragged logical pixel (spec R3).
const SEGMENT_DRAG_SPEED: f64 = 1.0;
/// Integer-only display: exactly zero decimals (spec R3).
const SEGMENT_DECIMAL_COUNT: usize = 0;

/// Param-object exception to the max-args rule: the mutable draft plus the
/// creation-enabled boolean shared with the `New timer` button.
pub struct InitialTimeInput<'a> {
    pub draft: &'a mut InitialTimeDraft,
    pub creation_enabled: bool,
}

/// One labelled segment editor: everything `render_segment` needs.
struct SegmentEdit<'a> {
    label: &'static str,
    value: &'a mut u32,
    range: RangeInclusive<u32>,
    creation_enabled: bool,
}

impl InitialTimeInput<'_> {
    pub fn show(&mut self, ui: &mut egui::Ui) {
        let OffsetSegments { hours, minutes, seconds } = self.draft.segments_mut();
        let creation_enabled = self.creation_enabled;
        ui.horizontal_wrapped(|row| {
            row.label("Initial time:");
            render_segment(
                row,
                SegmentEdit { label: "HH", value: hours, range: 0..=u32::MAX, creation_enabled },
            );
            row.label(egui::RichText::new(":").monospace());
            render_segment(
                row,
                SegmentEdit {
                    label: "MM",
                    value: minutes,
                    range: 0..=MAX_MINUTE_OR_SECOND,
                    creation_enabled,
                },
            );
            row.label(egui::RichText::new(":").monospace());
            render_segment(
                row,
                SegmentEdit {
                    label: "SS",
                    value: seconds,
                    range: 0..=MAX_MINUTE_OR_SECOND,
                    creation_enabled,
                },
            );
        });
    }
}

fn render_segment(ui: &mut egui::Ui, edit: SegmentEdit<'_>) {
    let label = ui.label(egui::RichText::new(edit.label).monospace());
    let drag_value = egui::DragValue::new(edit.value)
        .speed(SEGMENT_DRAG_SPEED)
        .fixed_decimals(SEGMENT_DECIMAL_COUNT)
        .update_while_editing(false)
        .range(edit.range.clone())
        .custom_formatter(|value, _| format_segment(value as u32))
        .custom_parser(|text| parse_segment(text).map(f64::from));
    ui.add_enabled(edit.creation_enabled, drag_value).labelled_by(label.id);
}
```

Pinned API facts (verified against egui **0.31.1** sources — `drag_value.rs`,
`response.rs`; do not restyle):

- `DragValue::speed` / `.fixed_decimals` / `.update_while_editing` /
  `.range` / `.custom_formatter(Fn(f64, RangeInclusive<usize>) -> String)` /
  `.custom_parser(Fn(&str) -> Option<f64>)` all exist directly on `DragValue`.
- With `update_while_editing(false)`: typed text commits ONLY on
  Enter/deselection (not Escape); an unparseable commit leaves the draft at the
  last valid value; user commits are clamped to `range`. **No extra focus
  handling code is allowed** — clicking `New timer` while an editor is in text
  mode queues the draft's last committed value, exactly per spec R3.
- `Response::labelled_by(Id)` exists (accessibility). Capture each label's
  response and chain it on the editor's response as shown.
- The `value as u32` cast in the formatter is safe: the `DragValue` range keeps
  the `f64` within the segment's `u32` range.

No tests in this file (rendering files stay untested — conventions §8).

### Step 5 — `src/app/mod.rs`: declare the two modules (PRIVATE)

Add in alphabetical position:

```rust
mod initial_time_draft;
mod initial_time_input;
```

**Do NOT** add them to the `pub use` block (no crate-level re-export — spec R1,
V55). Sibling modules reach them via `super::initial_time_draft::…` /
`super::initial_time_input::…`. Also extend the module doc comment's list with
`the initial-time draft (`initial_time_draft`)` and
`the initial-time input renderer (`initial_time_input`)`.

### Step 6 — `src/app/tabs.rs`: action payload, `TabView` field, creation controls

6a. Imports — extend to:

```rust
use super::app_state::AppState;
use super::debounce::DebounceClock;
use super::initial_time_draft::InitialTimeDraft;
use super::initial_time_input::InitialTimeInput;
use super::style;
use super::timer_card::TimerCard;
use crate::domain::{OffsetSegments, TimerAction, UnixSeconds};
use crate::persistence::StoredTimer;
```

6b. Change the variant (payload is a copy taken at click time):

```rust
pub enum TabAction {
    CreateTimer { initial_segments: OffsetSegments },
    Apply { timer_id: i64, action: TimerAction },
}
```

6c. Add to `TabView` (documented as draft across frames, owned by the shell):

```rust
pub initial_time_draft: &'a mut InitialTimeDraft,
```

6d. Replace `render_running_tab`'s body and `show_new_timer_button`:

```rust
fn render_running_tab(&mut self, ui: &mut egui::Ui) {
    ui.heading(Tab::Running.label());
    self.show_creation_controls(ui);
    egui::ScrollArea::vertical().show(ui, |scroll_ui| {
        self.render_active_cards(scroll_ui);
    });
}

/// Creation gate is checked once per frame and drives the three segment
/// editors AND the `New timer` button (V46). Input row and spacing stay
/// outside the card `ScrollArea` (V36).
fn show_creation_controls(&mut self, ui: &mut egui::Ui) {
    let creation_enabled = self.debounce.allow_creation();
    let mut input = InitialTimeInput {
        draft: self.initial_time_draft,
        creation_enabled,
    };
    input.show(ui);
    ui.add_space(style::INITIAL_TIME_ACTION_SPACING);
    self.show_new_timer_button(ui, creation_enabled);
}

fn show_new_timer_button(&mut self, ui: &mut egui::Ui, enabled: bool) {
    let response = ui.add_enabled(enabled, egui::Button::new("New timer"));
    if response.clicked() {
        self.debounce.mark_creation_used();
        self.actions.push(TabAction::CreateTimer {
            initial_segments: self.initial_time_draft.segments(),
        });
    }
}
```

Notes for the implementer:
- The order in `show_creation_controls` is exact: input row → `add_space` →
  button (spec R2). All three sit between the heading and the `ScrollArea`.
- `mark_creation_used()` is called BEFORE queueing, and editing a segment never
  touches the gate.
- Do NOT call `AppState` inline anywhere in this file.
- Update the module doc comment (first paragraph) to mention the initial-time
  input row above `New timer`.
- History/Settings renderers stay untouched (no initial-time controls there).

### Step 7 — `src/app/tempus_deck_app.rs`: own the draft, drain the payload, reset on success

7a. Imports — add:

```rust
use super::initial_time_draft::InitialTimeDraft;
use crate::domain::OffsetSegments;
use crate::persistence::TimerUpdateError;
```

7b. Struct + constructor:

```rust
pub struct TempusDeckApp {
    app_state: AppState,
    debounce: DebounceClock,
    selected_tab: Tab,
    initial_time_draft: InitialTimeDraft,
    size_applied: bool,
}
```

In `with_state` add field `initial_time_draft: InitialTimeDraft::default()`
(initialized to all-zero; app restart naturally starts fresh — V36/V53).

7c. In `update`, extend the destructuring (keep `..` for `size_applied`):

```rust
let Self {
    app_state,
    debounce,
    selected_tab,
    initial_time_draft,
    ..
} = self;
```

and pass `initial_time_draft` into the `TabView { … }` construction.

7d. Replace the `CreateTimer` arm of `drain_actions` and add one helper
(single-section boolean per the code rule; reset only on the full
create/save/reload success):

```rust
fn drain_actions(&mut self, actions: Vec<TabAction>) {
    for tab_action in actions {
        let outcome = match tab_action {
            TabAction::CreateTimer { initial_segments } => {
                self.create_timer_with(initial_segments)
            }
            TabAction::Apply { timer_id, action } => self.app_state.apply(TimerTransition {
                timer_id,
                action,
                at: now_unix(),
            }),
        };
        if outcome.is_err() {
            let _ = self.app_state.reload_from_db();
        }
    }
}

/// Drains one creation action: reads `now` once at drain time, runs the
/// existing create/save/reload path, and resets the draft to 00:00:00 ONLY
/// after success. On error the draft is preserved and `drain_actions` performs
/// the defensive reload.
fn create_timer_with(&mut self, initial_segments: OffsetSegments) -> Result<(), TimerUpdateError> {
    let outcome = self.app_state.create_timer(now_unix(), initial_segments);
    if outcome.is_ok() {
        self.initial_time_draft.reset();
    }
    outcome
}
```

Update the `drain_actions` doc comment to state: creation errors leave the
draft untouched; successful creation resets it (V44/V45). The per-action
`now_unix()` read stays (one per drained action — V47).

### Step 8 — `src/app/app_state.rs`: extended `create_timer` + test module declaration

8a. Imports — extend the domain line:

```rust
use crate::domain::{
    InitialOffset, OffsetSegments, Timer, TimerStartRequest, TimerState, UnixSeconds,
};
```

8b. Replace `create_timer` (exactly two explicit args — spec R4 pins this
signature as a sanctioned max-args exception; do NOT invent a request-DTO
here):

```rust
/// Creation IS start (Wave 1 lifecycle): the timer is persisted directly in
/// `Running`. The segments are validated by the domain (`InitialOffset::from_segments`),
/// which backdates `started_at` and the `Started` event; the timezone is the
/// machine timezone captured at boot; name/comment/rate stay unset.
pub fn create_timer(
    &mut self,
    now: UnixSeconds,
    initial_segments: OffsetSegments,
) -> Result<(), TimerUpdateError> {
    let initial_offset = InitialOffset::from_segments(initial_segments)?;
    let request = TimerStartRequest {
        name: None,
        comment: None,
        timezone: self.machine_timezone.clone(),
        hourly_rate: None,
        initial_offset,
    };
    let timer = Timer::start(request, now)?;
    self.repository.save(&timer)?;
    self.reload_from_db()?;
    Ok(())
}
```

The `?` on `from_segments` maps `DomainError::InvalidOffsetSegment { .. }` and
`DomainError::OffsetOverflow` into the existing
`TimerUpdateError::Domain(…)` via the existing `From` impl (V41) — no new
error type, no new UI surface. Keep `reload_from_db` as the single list
rebuild. Update the module doc comment to mention backdating input instead of
the removed "Wave 3 item" sentence.

8c. Append at the bottom of the file (after the existing three `#[path]`
declarations):

```rust
#[cfg(test)]
#[path = "app_state_backdating_tests.rs"]
mod backdating_tests;
```

### Step 9 — NEW `src/app/app_state_backdating_tests.rs` (V42/V52)

Follows the established `#[path]` precedent: the file re-declares the same two
tiny helpers used by the sibling test files (`in_memory_repository`,
`sources` — see `app_state_ticking_tests.rs` lines 10–20 for the exact bodies).
Header doc: `` //! `AppState` backdating tests for `create_timer` (compiled via
`#[path]` from app_state.rs). ``

Imports: `rusqlite::Connection`, `super::*`, plus from
`crate::domain`: `DomainError, EventKind, OffsetSegment, OffsetSegments,
TimerState, UnixSeconds, elapsed_seconds`, and from `crate::persistence`:
`TimerUpdateError`. Add a local helper:

```rust
fn zero_segments() -> OffsetSegments {
    OffsetSegments { hours: 0, minutes: 0, seconds: 0 }
}
```

Three tests (all values chosen so the arithmetic is trivial to verify):

1. `backdated_creation_shifts_start_and_persists_the_offset` —
   `let now = UnixSeconds::new(1_700_000_000);` and segments
   `{ hours: 1, minutes: 2, seconds: 3 }` (= 3_723 s).
   `state.create_timer(now, segments).unwrap();` then assert on
   `state.running_timers()[0]`:
   - `len() == 1` and `state.paused_timers()/stopped_timers()` empty;
   - `timer.state() == TimerState::Running`;
   - `timer.created_at() == now`;
   - `timer.started_at() == UnixSeconds::new(1_700_000_000 - 3_723)`
     (`= UnixSeconds::new(1_699_996_277)`);
   - `elapsed_seconds(timer, now) == Ok(3_723)`;
   - `timer.events().len() == 1`, first event
     `kind() == EventKind::Started` and `at() == timer.started_at()`;
   - persisted encoding check (V42's `initial_offset_seconds = 3_723`):
     `timer.created_at().value() - timer.started_at().value() == 3_723`
     (this is exactly the value the existing repository column stores and the
     rehydrated timer preserves);
   - `timer.timezone() == "Europe/Lisbon"`, `timer.name().is_none()`,
     `timer.hourly_rate().is_none()` (V41 unit side).
2. `invalid_minutes_input_is_rejected_without_creating_a_timer` — segments
   `{ hours: 0, minutes: 60, seconds: 0 }`:
   `assert!(matches!(result, Err(TimerUpdateError::Domain(DomainError::InvalidOffsetSegment { segment: OffsetSegment::Minutes }))))`
   and `state.running_timers().len() == 0`.
3. `invalid_seconds_input_is_rejected_without_creating_a_timer` — segments
   `{ hours: 0, minutes: 0, seconds: 60 }`, same pattern with
   `OffsetSegment::Seconds`.

Keep the file ≈100 lines (well under 200).

### Step 10 — Mechanically update the 15 existing `create_timer` call sites

Per spec R4: "Existing production/test callers not exercising an offset pass an
all-zero `OffsetSegments`; preserve their existing behavior and assertions."

- Add the same `zero_segments()` helper (plus the `OffsetSegments` import) to:
  - `src/app/app_state_tests.rs` (6 call sites)
  - `src/app/app_state_ticking_tests.rs` (4 call sites)
  - `src/app/app_state_ordering_tests.rs` (5 call sites)
- Rewrite every call mechanically:
  `state.create_timer(UnixSeconds::new(1_700_000_XXX))` →
  `state.create_timer(UnixSeconds::new(1_700_000_XXX), zero_segments())`.
- Change NOTHING else in those tests (names, timestamps, assertions, intents).

### Step 11 — Container gate (implementer-run, required before commit)

1. Call the `alpine-vm` MCP `vm_status` first (expect `running | sshReachable: true`).
2. Run via `alpine-vm_vm_run_command`:
   `docker compose -f /multi-time-counter/docker-compose.yml run --rm rust sh scripts/dev-checks.sh`
   (timeout ≥ 600000 ms — full rebuild of the crate).
3. Expected: exit code **0**, four `PASS` lines (`fmt-check`, `check`, `test`,
   `clippy`) and a final `ALL CHECKS PASSED`. Test count = existing 157 + 12
   draft tests + 3 backdating tests ≈ 172, all green.
4. If `fmt-check` fails: rerun with
   `docker compose -f /multi-time-counter/docker-compose.yml run --rm rust cargo fmt`
   then rerun the gate.
5. MCP caveat: cargo stderr may be missing from captured output — the **exit
   code is authoritative**; logs land under `logs/checks/` (gitignored).

### Step 12 — Commit (implementer)

1. `git status` + read `.gitignore`; ensure no `logs/`, `dist/`, or other
   ignored artifacts are staged.
2. Stage exactly the touched files:
   `src/app/mod.rs`, `src/app/style.rs`, `src/app/window_sizing.rs`,
   `src/app/window_sizing_tests.rs`, `src/app/tabs.rs`,
   `src/app/tempus_deck_app.rs`, `src/app/app_state.rs`,
   `src/app/initial_time_draft.rs`, `src/app/initial_time_input.rs`,
   `src/app/app_state_backdating_tests.rs`, `src/app/app_state_tests.rs`,
   `src/app/app_state_ticking_tests.rs`, `src/app/app_state_ordering_tests.rs`.
3. Single commit (repo convention, see `git log`):
   ```
   feat(app): add initial-time (backdating) input for new timers
   ```
   Body (optional 2–3 bullets): draft + DragValue input on Running; creation
   action carries `OffsetSegments`; draft resets only after successful
   create; window height estimate +40 pt.
4. **DO NOT push.** Push is restricted to Step 5 of the wave plan and only to
   `origin`.

---

## 4. Testing Plan Summary

| Where | What | Checks served |
|---|---|---|
| `src/app/initial_time_draft.rs` (inline `#[cfg(test)]`, 12 tests) | default/reset/copy semantics; `parse_segment` accept/reject matrix; `format_segment` two-digit + >99 digits | V38, V39, V51 |
| `src/app/app_state_backdating_tests.rs` (3 tests) | backdated persisted timestamps/event/elapsed/offset; domain rejection of MM=60 / SS=60 without a timer; request fields still None + boot timezone | V41, V42, V52 |
| `src/app/window_sizing_tests.rs` (updated numbers) | +40 pt height before floor/cap; width unchanged; cap precedence unchanged | V49 |
| Existing 3 `#[path]` app-state test files | mechanically supplied `zero_segments()`; intent/assertions untouched | V54 regression |

Testing conventions honored: `#[path]` splits with per-file helper
re-declaration (existing precedent), rendering files (`tabs.rs`,
`tempus_deck_app.rs`, `initial_time_input.rs`) stay untested, no egui imports
in `initial_time_draft.rs` or `app_state.rs` (V51/V52).

---

## 5. Verification Commands (expected state)

- `alpine-vm_vm_status` → `running | sshReachable: true`.
- `docker compose -f /multi-time-counter/docker-compose.yml run --rm rust sh scripts/dev-checks.sh`
  → exit **0**, `ALL CHECKS PASSED`, fmt-check/check/test/clippy all `PASS`,
  ≈172 tests green (157 previous + 15 new).
- Static spot-checks the implementer (or reviewer) performs by reading source:
  - V36: sequence in `render_running_tab` is heading → input row → `add_space`
    → button → ScrollArea; History/Settings untouched.
  - V40: `TabAction::CreateTimer` struct-variant carries `initial_segments`;
    click handler calls `mark_creation_used` then queues the copy; renderer
    files contain no `AppState`/repository/`Timer::start` calls.
  - V46: one `allow_creation()` check per frame feeding four `add_enabled`
    sites (3 editors + button).
  - V47: still exactly one `request_repaint_after` site, one `now_unix()` per
    frame + one per drained action, no DB access in renderers.
  - V48: only the two new constants appear in `style.rs`; no inline font sizes
    in `initial_time_input.rs`.
  - V55: `git diff --stat` shows ONLY the files listed in Step 12.
- Operator (Windows GUI) checks V37/V43/V44/V53 and the interactive halves of
  V38/V39/V46/V49/V50 are recorded later in 4.5a — NOT in this step.

---

## 6. Git Steps

- Baseline: clean tree on `feat/wave3-timer-lifecycle-ui` (Step 0).
- One commit after the green gate (Step 12):
  `feat(app): add initial-time (backdating) input for new timers`.
- No push, no merge, no branch ops, no version bump (0.1.0 stays — Wave 2
  precedent), no changelog entries (Wave 6).

---

## 7. Docs Touchpoints to Record for 4.4 (docs-specialist; NOT written now)

- `.agent/project-structure.md`: add to `app/` —
  `initial_time_draft.rs` (transient creation draft + pure segment
  parse/format helpers, inline tests), `initial_time_input.rs` (thin
  DragValue renderer for the HH/MM/SS row), `app_state_backdating_tests.rs`
  (backdated-create tests via `#[path]`); refresh the one-liners for
  `app_state.rs`, `tabs.rs`, `tempus_deck_app.rs`, `style.rs`,
  `window_sizing.rs`.
- `.agent/project-info/architecture.md`: Module Map `app/` bullets for the
  draft + input renderer; Data Flow mention that `CreateTimer` carries the
  copied `OffsetSegments` and that the draft resets only after successful
  create/save/reload; note the creation gate now covers the three editors and
  the button.
- `docs/egui-ui-conventions.md`: §3 (creation controls order above
  `New timer`, outside the ScrollArea), §5 (creation gate drives all four
  controls), §11 (add the two new constants to the constants list).
- Explicitly NOT: `CHANGELOG.md`, README, version files.

---

## 8. Cross-Check vs 4.1a Spec and TODO Task 1

| Spec item | Covered by |
|---|---|
| R1 component table, draft contract | Steps 3–8 (exact files, exact methods, private mods) |
| R2 placement/flow/order, wrapping | Steps 1, 6d (`horizontal_wrapped`, exact order, outside ScrollArea) |
| R3 segment interaction/validation, no error UI | Step 4 (DragValue chain, ranges, parser/formatter, named constants, no extra code) |
| R4 action/signature changes, success path, error semantics | Steps 6b, 6d, 7c/7d, 8b (copy-at-click, mark-then-queue, reset-on-Ok-only, defensive reload unchanged) |
| R5 visible backdated result | No `timer_card.rs` change (existing card already shows both) + Step 9 test 1 asserts elapsed/started |
| R6 debounce/repaint/perf/clock | Step 6d (one gate, four controls), Step 7d (per-action now), no repaint changes |
| R7 style constants, height formula, `labelled_by`, wrapping | Steps 1, 2, 4 (two constants, +40 pt, `labelled_by`, `horizontal_wrapped`) |
| R8 V36–V55 | §4/§5 mapping; operator-only items flagged for 4.5a |
| R9 non-goals | §2 scope guards |
| TODO Task 1 wording (edit HH/MM/SS before starting a NEW timer; backdated start; input resets to 00:00:00 per new timer) | Steps 3 (reset), 4 (editable segments), 8 (backdated start through existing domain rule) |

Plan verified against both sources — no uncovered requirement, no invented
scope. Ready for implementation (4.2).
