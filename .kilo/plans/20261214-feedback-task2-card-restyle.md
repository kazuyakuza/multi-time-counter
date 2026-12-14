# Task 2 Implementation Plan — Timer Card Restyle (20261214 Operator Feedback Batch)

- Workflow step: **4.1b** for Task 2 of `.agent/todos/20261214/20261214-todo-1.md`.
- Authority: Task 2 ONLY (`.agent/todos/20261214/20261214-todo-1.md`, lines 32–40).
- Binding UI spec: `.kilo/plans/20261214-feedback-task2-card-restyle-frontend-spec.md`
  (R1–R20 requirements, V1–V24 acceptance, OP-T2-1..8 operator checks).
- Global decisions applied: #2 (human formatter in `time/`, ISO stays storage format)
  and #3 (card restyle: new `style.rs` constants, From/To labels, glyph icon buttons
  on the counter row, right-aligned, debounce + state-validity preserved) from
  `.kilo/plans/20261214-operator-feedback-batch.md`.
- Target implementer: junior (50% restriction). Every structural decision below is
  already made — do not redesign anything.

---

## 0. Scope guards (read first)

- Production changes are limited EXACTLY to these files (spec R1):
  - `src/time/human_date_time.rs` (NEW)
  - `src/time/mod.rs`
  - `src/time/iso_date_time.rs`
  - `src/time/iso_fields.rs`
  - `src/app/style.rs`
  - `src/app/timer_card.rs`
  - `src/app/info_window_details.rs`
- **DO NOT touch**: `tempus_deck_app.rs`, `app_state.rs`, `main.rs`, `tabs.rs`,
  `window_sizing.rs`, `window_geometry.rs`, `debounce.rs`, `action_drain.rs`,
  `info_window.rs` (only its doc-claims are refreshed via docs step, not the code),
  `info_window_state*.rs`, anything in `domain/`, `persistence/`, `Cargo.toml`,
  `scripts/`. These are AT/NEAR the 200-line cap or contractually frozen (R17:
  `CARD_HEIGHT_ESTIMATE` 208 and all Task 1 sizing formulas/tests stay byte-identical).
- **Window-sizing estimate decision (explicit, per spec R2/R17):** KEEP
  `CARD_HEIGHT_ESTIMATE = 208`, `CARD_WIDTH_TARGET = 520`, and every derived alias
  (`WINDOW_VERTICAL_CHROME`, `EMPTY_LIST_WIDTH`, `VERTICAL_MIN_WINDOW_WIDTH`,
  `HORIZONTAL_MIN_WINDOW_HEIGHT`) FROZEN and UNCHANGED. Rationale: the spec pins them
  (R2: "Keep `CARD_HEIGHT_ESTIMATE` 208 and every Task 1 window-sizing alias/formula
  unchanged"; R17: escalate for a spec amendment instead of local constant tuning if
  real rendering later disproves the estimate). The new card layout keeps one
  elapsed row + one timestamp section + one Info row, so 208 remains the
  conservative estimate; no spec amendment is triggered by this task.
- Non-goals (spec §6): no local-time conversion, no seconds in the human format,
  no Start button, no inline card editing, no changes to `display_name()`
  ISO fallback, no History/ordering/creation/geometry changes.

## 1. High-level approach

Three layers, implemented bottom-up so the container gate runs green exactly once
per source batch:

1. **Time layer (pure, tested):** extract the shared Unix-seconds → UTC-fields
   decomposition from `format_iso_utc` into a `pub(super)` helper in
   `iso_fields.rs`; add a new pure display formatter `format_human_utc` in
   `src/time/human_date_time.rs` producing `YYYY-MM-DD HH:MM UTC` (seconds
   truncated, never rounded), with the R18 test matrix inline.
2. **Style layer (constants only):** add the five R2 constants to `style.rs`
   (name 20, timestamps 16, glyph 28, button 44×44, icon gap 8). No global text
   style changes; `style::apply` untouched.
3. **Renderer layer (thin, untested by policy):** restyle `timer_card.rs` to the
   R10 layout (name → counter/icon row → From/To → Info row), replace ISO display
   with the human formatter and `Started:/Stopped:` with `From:/To:`, convert the
   lifecycle buttons to 44-pt glyph buttons with tooltips + accessibility labels,
   preserving the exact debounce/state-validity mechanics; apply the same
   From/To + human format to `info_window_details.rs` readonly rows and
   pause/resume events.

## 2. Git handling

- Runs on the HOST (git is host-side; only Rust/Cargo is containerized).
- Current branch: `feat/operator-feedback-batch`. **NO branch create/switch/delete,
  NO push, NO version bump, NO rebase.** Branch ops belong to global step 2; push
  to `origin` belongs to global step 5; version bump belongs to global step 3.
- Verify start state before editing (two separate single commands, PowerShell host):
  - `git status --porcelain`
  - `git branch --show-current`
  - If the working tree is not clean or the branch differs, STOP and report to the
    caller instead of proceeding.
- **No commits during 4.2/4.3/4.4.** The single Task 2 commit happens at step 4.6
  (Completion) by the implementer, only after the gate is green and review fixes
  are applied. Before that commit (per `.kilo/rules/gitignore-compliance.md`):
  read `.gitignore`, run `git status`, stage ONLY the files listed in §0 plus the
  docs files touched in the docs step, and verify nothing gitignored
  (`logs/checks/`, `dist/`, `target/`) is staged.
- Commit message (for step 4.6):
  `feat: restyle timer cards with From/To human UTC timestamps and lifecycle icon buttons`
- `.gitattributes` pins `*.sh` to LF — no script edits in this task; nothing to do.

## 3. Environment & gate procedure (applies to every gate run)

- All Rust/Cargo commands run inside the Docker container on the Alpine VM via the
  `alpine-vm` MCP tools. The Windows host has NO Rust/Cargo — never run cargo,
  rustfmt or clippy on the host.
- Procedure (exact order):
  1. Call `alpine-vm_vm_status`. If the VM is not running/SSH-unreachable, stop
     and report to the caller.
  2. Call `alpine-vm_vm_run_command` with EXACTLY:
     `docker compose -f /multi-time-counter/docker-compose.yml run --rm rust sh scripts/dev-checks.sh`
     (`timeoutMs`: 900000).
  3. The **exit code is authoritative** (MCP may swallow cargo stderr; logs land
     under `logs/checks/`, gitignored).
  4. Success = exit code 0 + `ALL CHECKS PASSED` in output. Any failure: read
     `logs/checks/` output, fix the named error, rerun. Do not weaken tests or
     reformat unrelated code to make the gate pass.
- The gate runs fmt-check, check, test, clippy (clippy WITHOUT `--all-targets` —
  known gap, recorded in conventions §9; do NOT fix it in this task).

---

## 4. Implementation steps (4.2 — do in this exact order)

### Step 1 — `src/time/iso_fields.rs`: shared UTC decomposition helper

Current state: 122 lines. Target after this step: ≈140 lines (cap 200 — fine).

1.1. Extend the `civil_date` import at lines 1–4 by adding `civil_date_from_days`
to the list (it is currently NOT imported here).

1.2. Make the `IsoFields` fields `pub(super)` (currently private). Visibility
stays no wider than `pub(super)` inside `time` — spec R6 forbids a crate-public
fields type:

```rust
pub(super) struct IsoFields {
    pub(super) year: i64,
    pub(super) month: u32,
    pub(super) day: u32,
    pub(super) hour: i64,
    pub(super) minute: i64,
    pub(super) second: i64,
}
```

1.3. Add the extracted helper below `unix_seconds_from_fields` (reuses
`div_euclid`/`rem_euclid`, the existing time-unit constants and
`civil_date_from_days` — exactly the decomposition currently inline in
`format_iso_utc`):

```rust
pub(super) fn utc_fields_from_unix_seconds(seconds_since_epoch: i64) -> IsoFields {
    let days = seconds_since_epoch.div_euclid(SECONDS_PER_DAY);
    let seconds_of_day = seconds_since_epoch.rem_euclid(SECONDS_PER_DAY);
    let hour = seconds_of_day / SECONDS_PER_HOUR;
    let minute = (seconds_of_day % SECONDS_PER_HOUR) / SECONDS_PER_MINUTE;
    let second = seconds_of_day % SECONDS_PER_MINUTE;
    let (year, month, day) = civil_date_from_days(days);
    IsoFields {
        year,
        month,
        day,
        hour,
        minute,
        second,
    }
}
```

### Step 2 — `src/time/iso_date_time.rs`: consume the shared helper

2.1. Replace the body of `format_iso_utc` (lines 8–20) with:

```rust
pub fn format_iso_utc(timestamp: UnixSeconds) -> String {
    let fields = utc_fields_from_unix_seconds(timestamp.value());
    format!(
        "{:04}-{:02}-{:02}T{:02}:{:02}:{:02}Z",
        fields.year, fields.month, fields.day, fields.hour, fields.minute, fields.second
    )
}
```

2.2. Update the `iso_fields` import (line 3) to add `utc_fields_from_unix_seconds`.

2.3. Shrink the `crate::time::{...}` import (line 4) to only what is still used
after the refactor: `use crate::time::TimeError;` (`SECONDS_PER_DAY`,
`SECONDS_PER_HOUR`, `SECONDS_PER_MINUTE` become unused here — fmt-check/clippy
would flag them).

2.4. Do NOT touch `parse_iso_utc`, `malformed_timestamp`, or ANY test in this
file. All 25 existing tests must keep passing byte-for-byte (spec R6/R18).

### Step 3 — `src/time/human_date_time.rs`: NEW pure formatter + R18 tests

Create `src/time/human_date_time.rs` with exactly this content:

```rust
//! Human-readable UTC display format for timer timestamps: `YYYY-MM-DD HH:MM UTC`.
//! Seconds are truncated, never rounded. Pure, deterministic, std-only and
//! infallible: one allocation, no clock, no timezone database and no localization.
//! UTC is rendered explicitly (literal `UTC` suffix) so the value cannot be
//! mistaken for captured-local-time output (spec R7). Reuses the shared
//! decomposition in `iso_fields`; no duplicate calendar math lives here (spec R6).

use crate::domain::UnixSeconds;
use crate::time::iso_fields::utc_fields_from_unix_seconds;

/// Formats a timestamp as `YYYY-MM-DD HH:MM UTC`, e.g. `2026-12-14 17:05 UTC`.
pub fn format_human_utc(timestamp: UnixSeconds) -> String {
    let fields = utc_fields_from_unix_seconds(timestamp.value());
    format!(
        "{:04}-{:02}-{:02} {:02}:{:02} UTC",
        fields.year, fields.month, fields.day, fields.hour, fields.minute
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::time::parse_iso_utc;

    #[test]
    fn epoch_renders_zero_padded_utc() {
        assert_eq!(
            format_human_utc(UnixSeconds::new(0)),
            "1970-01-01 00:00 UTC"
        );
    }

    #[test]
    fn last_second_of_day_truncates_to_minute() {
        assert_eq!(
            format_human_utc(UnixSeconds::new(86_399)),
            "1970-01-01 23:59 UTC"
        );
    }

    #[test]
    fn pre_epoch_uses_euclidean_decomposition() {
        assert_eq!(
            format_human_utc(UnixSeconds::new(-1)),
            "1969-12-31 23:59 UTC"
        );
    }

    #[test]
    fn leap_day_2000_renders_midnight() {
        assert_eq!(
            format_human_utc(UnixSeconds::new(951_782_400)),
            "2000-02-29 00:00 UTC"
        );
    }

    #[test]
    fn modern_date_renders_midnight() {
        assert_eq!(
            format_human_utc(UnixSeconds::new(1_767_225_600)),
            "2026-01-01 00:00 UTC"
        );
    }

    #[test]
    fn iso_input_with_single_digit_fields_truncates_seconds() {
        let timestamp = parse_iso_utc("2026-07-09T08:07:06Z").unwrap();
        assert_eq!(format_human_utc(timestamp), "2026-07-09 08:07 UTC");
    }

    #[test]
    fn operator_example_never_rounds_seconds() {
        let timestamp = parse_iso_utc("2026-12-14T17:05:59Z").unwrap();
        assert_eq!(format_human_utc(timestamp), "2026-12-14 17:05 UTC");
    }
}
```

Decisions encoded (do not deviate):
- Exact format string `"{:04}-{:02}-{:02} {:02}:{:02} UTC"` — spec R5. No
  seconds field at all (truncation by omission, which also guarantees
  never-rounded). No space between date and time other than the single one shown.
- Signature is exactly `pub fn format_human_utc(timestamp: UnixSeconds) -> String`
  (production takes UnixSeconds; `parse_iso_utc` is used ONLY as a test input
  constructor for the last two cases — spec R18).
- The seven tests above are the complete R18 matrix; add none, remove none.

### Step 4 — `src/time/mod.rs`: declare + re-export

4.1. In the module list (alphabetical position after `hhmmss`, i.e. keep the
existing alphabetical ordering — insert after `mod hhmmss;` and before
`mod iso_date_time;`): `mod human_date_time;`

4.2. In the re-export list (same alphabetical style, after the hhmmss line):
`pub use human_date_time::format_human_utc;`

4.3. Update the file-level doc comment (line 1) to include human-readable UTC
timestamps, e.g.: `//! Pure time helpers: HH:MM:SS rendering with configurable
segments, ISO-8601 UTC timestamps and human-readable UTC display text.`

File stays ≈17 lines.

### Step 5 — `src/app/style.rs`: the five R2 constants

5.1. Insert the five constants (after `MONOSPACE_TEXT_SIZE`, before
`ELAPSED_TEXT_SIZE`, so text sizes stay grouped; doc comments reference the
pinned spec):

```rust
/// Card timer name: proportional bold text, smaller than Heading (24) — pinned
/// by R2 of `.kilo/plans/20261214-feedback-task2-card-restyle-frontend-spec.md`.
pub const TIMER_NAME_TEXT_SIZE: f32 = 20.0;
/// Card From/To timestamps: smaller than the 20-point card name.
pub const TIMER_TIMESTAMP_TEXT_SIZE: f32 = 16.0;
/// Lifecycle glyph RichText size inside the icon buttons.
pub const ACTION_ICON_TEXT_SIZE: f32 = 28.0;
/// Square logical-point minimum width and height of each lifecycle icon button.
pub const ACTION_ICON_BUTTON_SIZE: f32 = 44.0;
/// Horizontal gap between lifecycle icon buttons.
pub const ACTION_ICON_SPACING: f32 = 8.0;
```

5.2. Do NOT change: `BODY_TEXT_SIZE` 18, `HEADING_TEXT_SIZE` 24,
`BUTTON_TEXT_SIZE` 16, `SMALL_TEXT_SIZE` 14, `MONOSPACE_TEXT_SIZE` 18,
`ELAPSED_TEXT_SIZE` 32, `CARD_SECTION_SPACING` 8, `CARD_SPACING` 12,
`CARD_WIDTH_TARGET` 520, `CARD_HEIGHT_ESTIMATE` 208, any other constant, or the
`apply` function (spec R2). `TIMER_TIMESTAMP_TEXT_SIZE` intentionally equals
`BUTTON_TEXT_SIZE` (16) but stays a separate constant — consumers never share.

5.3. **Decision — no style-constant tests:** `style.rs` carries NO tests (existing
project convention: `style.rs`/renderers are untested thin files, conventions §8;
frozen values are verified by review item 2 + the conventions-doc record). New
tests are confined to the pure formatter (`human_date_time.rs`), matching spec R18.

5.4. Extend the file-level doc comment with one sentence: the five Task 2
card-local RichText/button metrics are pinned by R2 of
`.kilo/plans/20261214-feedback-task2-card-restyle-frontend-spec.md`, they are not
new global text styles, and `CARD_HEIGHT_ESTIMATE` stays 208.

File goes 100 → ≈120 lines.

### Step 6 — `src/app/timer_card.rs`: the restyled card

Full structural rewrite of the renderer (129 → target ≤ 200 lines; budget ≈150).
Decisions encoded up front:
- Imports: replace `format_iso_utc` with `format_human_utc` in the
  `crate::time::{...}` import (line 23); everything else stays.
- `TimerCard<'a>` param object, `show` contract, elapsed formatting
  (`format_hhmmss` + `SegmentVisibility::all_visible()` + `--:--:--` error
  fallback), debounce mechanics, and `TabAction` queueing are UNCHANGED (R1/R8/R13).
- Rewrite the file-level doc comment to describe the new hierarchy: name
  (20-pt bold) → counter row (32-pt monospace elapsed left, state-valid glyph
  buttons right, vertically centered) → From/To human UTC timestamps → Info row.
  Mention that glyph buttons carry tooltips and accessibility labels.

6.1. `show` (replace lines 36–46):

```rust
pub fn show(&mut self, ui: &mut egui::Ui) {
    egui::Frame::group(ui.style()).show(ui, |card_ui| {
        self.render_name(card_ui);
        self.render_counter_row(card_ui);
        card_ui.add_space(style::CARD_SECTION_SPACING);
        self.render_timestamps(card_ui);
        card_ui.add_space(style::CARD_SECTION_SPACING);
        self.render_info_button(card_ui);
    });
    ui.add_space(style::CARD_SPACING);
}
```

6.2. `render_name` (replace lines 48–54) — 20-pt proportional bold, NOT
`.heading()`; name position + trailing separator preserved (R3):

```rust
fn render_name(&self, ui: &mut egui::Ui) {
    let name = self.stored_timer.timer().display_name();
    ui.add(egui::Label::new(
        egui::RichText::new(name)
            .strong()
            .size(style::TIMER_NAME_TEXT_SIZE),
    ));
    ui.separator();
}
```

6.3. `render_counter_row` + `render_lifecycle_buttons` — the R10 non-wrapping
row. Left: existing elapsed readout. Right: nested right-to-left region,
vertically centered, with `ACTION_ICON_SPACING` item spacing (no hard-coded
spacer). In the right-to-left region add **Stop first, then Pause/Resume**, so
the visual left-to-right order is Pause+Stop (Running) / Resume+Stop (Paused)
with Stop rightmost (R12). Stopped cards render the same row with no icons:

```rust
fn render_counter_row(&mut self, ui: &mut egui::Ui) {
    ui.horizontal(|row| {
        self.render_elapsed(row);
        row.with_layout(
            egui::Layout::right_to_left(egui::Align::Center),
            |action_row| {
                action_row.spacing_mut().item_spacing.x = style::ACTION_ICON_SPACING;
                self.render_lifecycle_buttons(action_row);
            },
        );
    });
}

fn render_lifecycle_buttons(&mut self, ui: &mut egui::Ui) {
    match self.stored_timer.timer().state() {
        TimerState::Running => {
            self.render_action_button(ui, TimerAction::Stop);
            self.render_action_button(ui, TimerAction::Pause);
        }
        TimerState::Paused => {
            self.render_action_button(ui, TimerAction::Stop);
            self.render_action_button(ui, TimerAction::Resume);
        }
        TimerState::Stopped => {}
    }
}
```

6.4. `render_elapsed` and `elapsed_text` (lines 56–69): keep EXACTLY as-is
(32-pt monospace, `--:--:--` on elapsed error, R8).

6.5. Replace `render_timestamp` (lines 71–81) with the From/To version — `From:`
always, `To:` only for `TimerState::Stopped`, exact `To: -` fallback, 16-pt
proportional text (no Body override, R4):

```rust
fn render_timestamps(&self, ui: &mut egui::Ui) {
    let timer = self.stored_timer.timer();
    ui.label(timestamp_label(format!(
        "From: {}",
        format_human_utc(timer.started_at())
    )));
    if let TimerState::Stopped = timer.state() {
        ui.label(timestamp_label(self.stopped_row_text(timer)));
    }
}

fn stopped_row_text(&self, timer: &Timer) -> String {
    let stop_text = timer
        .stopped_at()
        .map(format_human_utc)
        .unwrap_or_else(|| "-".to_string());
    format!("To: {stop_text}")
}

fn timestamp_label(text: String) -> egui::RichText {
    egui::RichText::new(text).size(style::TIMER_TIMESTAMP_TEXT_SIZE)
}
```

6.6. `render_info_button` (lines 112–120): keep the body EXACTLY as-is
(`Info` text, `OpenInfo` gate, `add_enabled`, mark-then-queue) — it simply moves
to its own tertiary row inside `show` (R14). Full-word `Info` needs no new
accessibility metadata (R15).

6.7. `render_action_button` (replace lines 99–110) — debounce order preserved
(gate → add_enabled → on click mark_used → queue; R13) plus the R11/R15 glyph,
tooltip and accessibility decoration:

```rust
fn render_action_button(&mut self, ui: &mut egui::Ui, action: TimerAction) {
    let timer_id = self.stored_timer.id();
    let enabled = self
        .debounce
        .allow(timer_id, DebounceAction::Transition(action));
    let response = ui
        .add_enabled(enabled, lifecycle_button(action))
        .on_hover_text(action_label(action));
    response.widget_info(|| {
        WidgetInfo::labeled(WidgetType::Button, enabled, action_label(action))
    });
    if response.clicked() {
        self.debounce
            .mark_used(timer_id, DebounceAction::Transition(action));
        self.actions.push(TabAction::Apply { timer_id, action });
    }
}
```

API facts (verified against egui 0.31.1 source): `Response::widget_info(make_info:
impl Fn() -> WidgetInfo)` is a method; `WidgetInfo::labeled(typ: WidgetType,
enabled: bool, label: impl ToString)`; `Response::on_hover_text(self, text) ->
Self`; `egui::Button::min_size(Vec2)`. Decorations do not touch the click gate —
`response.clicked()` stays the sole activation source.

6.8. Replace `button_label` (lines 123–129) with the two single mappings (R11:
one action→glyph mapping, one action→label mapping kept for tooltip +
accessibility so semantics cannot drift) and the button builder:

```rust
fn lifecycle_button(action: TimerAction) -> egui::Button {
    egui::Button::new(
        egui::RichText::new(action_glyph(action)).size(style::ACTION_ICON_TEXT_SIZE),
    )
    .min_size(egui::Vec2::splat(style::ACTION_ICON_BUTTON_SIZE))
}

fn action_glyph(action: TimerAction) -> &'static str {
    match action {
        TimerAction::Pause => "⏸",
        TimerAction::Resume => "▶",
        TimerAction::Stop => "⏹",
    }
}

fn action_label(action: TimerAction) -> &'static str {
    match action {
        TimerAction::Pause => "Pause",
        TimerAction::Resume => "Resume",
        TimerAction::Stop => "Stop",
    }
}
```

Glyphs are EXACTLY U+23F8 (⏸ Pause), U+25B6 (▶ Resume), U+23F9 (⏹ Stop) — no
variation selectors, no image assets, no color overrides (R11).

6.9. Imports to add at the top: the existing
`use eframe::egui;` already re-exports `WidgetInfo`/`WidgetType` — verify with
`egui::{WidgetInfo, WidgetType}` availability through the `eframe::egui` glob; if
the glob does not expose them, add `use eframe::egui::{WidgetInfo, WidgetType};`.
No other import changes.

6.10. Rules checklist for this file: ≤2 params per method (except the
param-object pattern already in place), nesting depth ≤2 (hence the extracted
`render_lifecycle_buttons`), single-section booleans, no commented-out old code
(delete, don't comment), no numeric size/spacing literal anywhere (all via
`style::`), ≤50 lines per method, file ≤200 lines. If the file exceeds 200
lines: shorten the doc comment first; do NOT split unless still over.

### Step 7 — `src/app/info_window_details.rs`: From/To + human events

7.1. Import: line 12 becomes `use crate::time::format_human_utc;`.

7.2. Line 40 (readonly Started row):
`ui.label(format!("From: {}", format_human_utc(timer.started_at())));`

7.3. `render_stopped_row` (lines 86–93): `.map(format_human_utc)` and
`ui.label(format!("To: {stop_text}"));` — the `-` fallback is preserved so a
missing stop value renders exactly `To: -`.

7.4. Line 81 (event rows):
`ui.label(format!("{prefix}: {}", format_human_utc(event.at())));`
`Paused:`/`Resumed:` labels, original event order, the Started/Stopped
`continue` filter and the `No pause/resume events.` empty message stay unchanged.

7.5. Do NOT touch: `InfoDetails::new`/`show` signatures, the R14 body order, the
Timezone row, `render_rate_and_cost_rows`, `MONEY_DECIMAL_PLACES`, or the Body
sizing of info rows (the 16-point constant is card-only, R9).

7.6. Update the file-level doc comment: readonly rows now show From/To human
UTC and event values via the same formatter; Body sizing retained.

### Step 8 — Container gate

Run the §3 procedure. Exit 0 + `ALL CHECKS PASSED` required. Expect: all
pre-existing tests (incl. the 25 `iso_date_time` tests and all debounce/domain/
persistence/info-window/window-sizing suites) plus the 7 new `human_date_time`
tests to pass.

If fmt-check reorders anything, accept the fmt result; do not hand-reformat.

---

## 5. Review step (4.3 — code-reviewer ∥ code-simplifier)

Review checklist (each item maps to a V criterion; report FAIL with file+line):

1. V1: Only the seven §0 files changed; `git status --porcelain` confirms.
2. V2: All five R2 constants exist with exact values and are consumed;
   `grep -n "size(\|splat\|item_spacing.x" src/app/timer_card.rs` shows only
   `style::` references; no new numeric metric literal in `timer_card.rs`;
   prior constants unchanged (`git diff src/app/style.rs` shows additions only).
3. V3: Name is `RichText::new(name).strong().size(style::TIMER_NAME_TEXT_SIZE)`,
   followed by `ui.separator()`, no `.heading()`, name still from
   `display_name()` and read-only.
4. V4: `From:` always; `To:` only under `TimerState::Stopped`; missing stop =
   exactly `To: -`; no `Started:`/`Stopped:` string remains in either renderer
   (`grep -rn "Started:\|Stopped:" src/app/` returns nothing).
5. V5: `pub use human_date_time::format_human_utc;` in `src/time/mod.rs`;
   exact format `"{:04}-{:02}-{:02} {:02}:{:02} UTC"`.
6. V6: All seven R18 matrix tests present and passing (gate output).
7. V7: `git diff src/time/iso_date_time.rs` shows only the refactor + import
   shrink; all `iso_date_time.rs` tests unchanged; `persistence/` untouched.
8. V8: No `machine_timezone`, no `iana-time-zone`, no captured-timezone usage in
   the formatter or renderers; Timezone row untouched.
9. V9: Info readonly/events use human values; labels/order/filtering/empty
   message/rate/cost rows unchanged; info rows keep Body sizing.
10. V10/V16: Counter row = elapsed left + right_to_left(Center) icon region;
    then dates; then Info alone. No orientation forks, no truncation/ellipsis
    added for names.
11. V11: Exact glyphs U+23F8/U+25B6/U+23F9, 28-pt text, `Vec2::splat(44.0)`,
    8-pt icon gap, default fonts/colors.
12. V12: Running = Pause+Stop, Paused = Resume+Stop, Stopped = none; Stop added
    first (rightmost); validity only from the exact `TimerState` match.
13. V13: `allow` → `add_enabled` → `on click mark_used` → queue order intact;
    no inline apply, no repaint/clock call added.
14. V14: `Info` text/gate/queue unchanged; alone in the bottom row in every state.
15. V15: `on_hover_text` with Pause/Resume/Stop;
    `WidgetInfo::labeled(WidgetType::Button, enabled, label)` with `enabled` =
    debounce result.
16. V17: No change to repaint cadence, clock reads, ordering, info lifecycle, or
    any `window_sizing`/`CARD_HEIGHT_ESTIMATE` value (`git diff src/app/window_sizing.rs`
    and `src/app/tempus_deck_app.rs` must be empty).
17. V18: No new dependency/asset/DB/repaint/cache (Cargo.toml diff empty).
18. V19: New tests confined to `human_date_time.rs`; no new renderer tests.
19. V20: Lines/depth/args/boolean/privacy/no-commented-code/no-hard-coded-metrics
    rules hold; no unrelated cleanup.
20. V24: `Timer::display_name()` untouched (`git diff src/domain/` empty).

Fix step (4.3-fix): implementer applies accepted review fixes ONLY (same file
scope), then reruns the §3 gate until exit 0.

## 6. Documentation step (4.4 — docs-specialist)

1. `docs/egui-ui-conventions.md` — update sections 4, 11 and 12 (R20; sections
   9/10 keep their content — the sizing rule is unchanged):
   - §4 TimerCard composition: name = strong proportional 20-pt text
     (`style::TIMER_NAME_TEXT_SIZE`, no Heading); SECONDARY timestamps =
     16-pt proportional `From:` (always) / `To:` (stopped only, `-` fallback),
     human UTC format `YYYY-MM-DD HH:MM UTC` (seconds truncated, UTC-rendered);
     TERTIARY = state-valid glyph buttons: counter row carries the 32-pt elapsed
     readout left and the right-aligned, vertically centered lifecycle glyph
     group (⏸/▶/⏹ at 28 pt inside 44-pt min-size buttons, 8-pt gap,
     `style::ACTION_ICON_*`), tooltips + accessibility labels = the words
     Pause/Resume/Stop; the full-word `Info` button sits ALONE in a bottom row
     below the dates in every state. Update the "Real examples" references:
     `button_label` → `action_glyph` / `action_label` / `lifecycle_button`.
   - §11 Style policy: add the five new constants with values and pinning
     reference (R2 of the Task 2 spec); note `TIMER_TIMESTAMP_TEXT_SIZE` is
     card-only (info-window rows keep Body); note the five are card-local
     RichText/button metrics, not global text styles.
   - §12 Info window: "Readonly data rules" — display timestamps render via
     `format_human_utc` (`From:`/`To:` rows and Paused/Resumed event values);
     storage stays ISO (`format_iso_utc`/`parse_iso_utc` untouched); Timezone
     row rule unchanged.
2. `.agent/project-structure.md`:
   - time/: add `human_date_time.rs` entry (pure human UTC display formatter +
     inline R18 tests) and update `iso_fields.rs` (now also hosts the shared
     `pub(super)` Unix-seconds → `IsoFields` decomposition
     `utc_fields_from_unix_seconds`, fields `pub(super)`); update `mod.rs`
     (re-exports `format_human_utc`).
   - app/: update `timer_card.rs` (restyled card: counter row with right-aligned
     debounced glyph lifecycle buttons, From/To human UTC, Info bottom row) and
     `style.rs` (five new Task 2 constants).
   - `info_window_details.rs` entry: From/To human UTC readonly rows.
3. Do NOT rewrite: the brief's ISO default-name requirement, storage ISO
   contract, §10 window-sizing numbers, or any other task's documentation.
4. Record in `.agent/project-info/context.md` Recent Changes: one short entry —
   "Task 2 4.2–4.4 (2026-12-14): card restyle implemented per
   20261214-feedback-task2-card-restyle; gate green; OP-T2-1..8 pending operator".
5. OP-T2-1 through OP-T2-8 are NOT created in this step: they are recorded as
   PENDING by the 4.5a frontend-specialist verification report (the Task 1
   pattern — consolidated report + pending-operator checklist). Note this
   hand-off in the context.md entry.

## 7. Self-verification against the original task

- Name smaller + bold: R2/R3 (20-pt strong) → steps 5, 6.2.
- Started/Stopped font smaller than name: R2/R4 (16-pt) → steps 5, 6.5.
- Labels From/To: steps 6.5, 7.2, 7.3.
- Human-readable (not raw ISO) display incl. info window: R5–R9 → steps 1–4, 6.5, 7.
- Big icon buttons right of the counter, state-valid, debounce kept: R10–R13 →
  steps 6.3, 6.7, 6.8.
- Console cmds via container gate: §3, step 8. Unit tests: R18 matrix (step 3).
- Code review: §5. Docs updates: §6. Project rules: encoded in steps 1–7 and
  review item 19. Git handling: §2. Estimate constants: §0 decision (keep).
- TODO Task 1 / Tasks 3–6 content: explicitly out of scope; no expansion.
