# Task 2 Implementation Plan — Readability & Visual Hierarchy (Wave 2 Follow-up)

> 4.1b plan for **Task 2** of `.agent/todos/20261210/20261210-todo-1-wave2-ui-polish.md`
> ("Readability & visual hierarchy overhaul — larger readable app-wide font; timer
> name bold and visually separated; bigger/more prominent elapsed readout;
> spacing/hierarchy pass with primary=elapsed, secondary=name+dates, tertiary=buttons").
> Front-end related. Implemented against the updated 4.1a spec
> `.kilo/plans/20261209-wave2-app-shell-tabs-frontend-spec.md` → revision sections
> **R2.1** (`style.rs` contract) + **R2.2** (card composition) and checklist items
> **V21–V24** (§R7). Global plan: `.kilo/plans/20261210-wave2-ui-polish.md` —
> decisions **D-B** and **D-C** are FIXED inputs, encoded below.
> Written for a JUNIOR implementer under 50% restriction: do not re-decide anything.
> If a step is ambiguous or blocked, STOP and return a question to the caller.

## 0. Scope & Out-of-Scope

**In scope (this task only):** one new file `src/app/style.rs`; `src/app/mod.rs`
declaration + re-export; one `style::apply(...)` call in `TempusDeckApp::new`;
hierarchy restructure of `src/app/timer_card.rs`; container gate; Windows release
cross-build check; ONE commit on `feat/wave2-ui-polish`.

**Explicitly OUT of scope — do NOT touch:**
- Task 3 list reordering: `tabs.rs` grouping (`render_active_cards` /
  `has_active_timers` / `render_cards`) must remain EXACTLY as-is (two-group
  rendering stays until Task 3 replaces it).
- Task 4 history dates: `render_timestamp` keeps its current state-exclusive
  logic (Stopped → `Stopped:` line only; else `Started:` line only). Do NOT add
  the second `Started:` line on stopped cards — R2.2 step 3's "line(s) from R4"
  wording describes the END state after Task 4, not Task 2's.
- Task 5 window sizing: no `ViewportBuilder` change, no `window_sizing.rs`, no
  `with_state` constructor. Task 2 keeps `TempusDeckApp::new` as the sole
  constructor; R2.1 says Task 5 later MOVES the `apply` call.
- Task 6 docs/spec/report: do not edit `docs/`, `.agent/`, or the spec file.
- `src/lib.rs`, `src/domain/**`, `src/time/**`, `src/persistence/**`,
  `src/app/app_state.rs`, `src/app/debounce.rs`, `src/app/clock.rs`,
  `src/app/data_dir.rs`, `src/app/boot_error.rs`, `src/main.rs`, `Cargo.toml`,
  `Cargo.lock`, `Dockerfile`, `docker-compose.yml`, `scripts/`, `.gitignore`.
- `dist/` copy (planner step 6). TODO-file `[DONE]` marks (4.6). Git push (step 5).
- Q1 and all Wave 2 open items — no repaint or `update()` arrangement change.
- No custom font files, no new dependency, no theme/color/visuals change
  (R2.1: default Proportional/Monospace families only; R6 forbids theme systems).

## 1. Pre-Verified Technical Facts (do not re-research)

1. **egui 0.31.1 API (verified on docs.rs/egui/0.31.1):**
   - `Context::style_mut(&self, mutate_style: impl FnOnce(&mut Style))` EXISTS —
     "Mutate the currently active Style used by all subsequent windows, panels etc."
   - `Style.text_styles` is `BTreeMap<TextStyle, FontId>`; mutate with `.insert`
     (do NOT replace the map, do NOT call `set_fonts`/`FontDefinitions`).
   - `egui::FontId::proportional(f32)` and `egui::FontId::monospace(f32)` exist.
   - `egui::RichText` builder methods used below (`heading()`, `strong()`,
     `monospace()`, `size(f32)`) are stable 0.31 API; `egui::Label::new(...)` and
     `ui.add(...)`/`ui.label(...)` are stable. `egui::Ui::separator()` exists.
   - `eframe::CreationContext` exposes the public field `egui_ctx: egui::Context` —
     the constructor call site uses `creation_context.egui_ctx`.
2. **Spec R2.1 pinned values (BINDING — copy exactly, never re-derive):**

   | Constant | Value | Use |
   |---|---:|---|
   | `BODY_TEXT_SIZE` | `18.0` | ISO timestamps, empty states, ordinary labels |
   | `HEADING_TEXT_SIZE` | `24.0` | tab headings and strong timer names |
   | `BUTTON_TEXT_SIZE` | `16.0` | tertiary action and tab buttons |
   | `SMALL_TEXT_SIZE` | `14.0` | egui small-text consumers |
   | `MONOSPACE_TEXT_SIZE` | `18.0` | app-wide built-in monospace text style |
   | `ELAPSED_TEXT_SIZE` | `32.0` | per-card dominant elapsed override only |
   | `CARD_SECTION_SPACING` | `8.0` | gap inside card between sections |
   | `CARD_SPACING` | `12.0` | gap between cards (replaces old private 8.0) |

3. **Current `src/app/timer_card.rs` (99 lines):** `show` renders
   name → elapsed → timestamp → buttons inside `egui::Frame::group(ui.style())`,
   then `ui.add_space(CARD_SPACING)` (private const 8.0). `render_name` is a plain
   `ui.label`; `render_elapsed` is a plain `ui.label`; `render_timestamp` keeps the
   state-exclusive ISO line; `render_buttons`/`render_action_button`/`button_label`
   implement the debounce flow. **Debounce code must remain byte-identical.**
4. **Current `src/app/tempus_deck_app.rs` (93 lines):** `TempusDeckApp::new`
   (boot chain) + `update` (render → `drain_actions` → running-only repaint).
   The `apply` call goes ONLY at the top of `new`; `update` stays untouched.
5. **Current `src/app/mod.rs` (20 lines):** `mod` decl list + 4 `pub use` re-exports.
6. **Current `src/main.rs`:** already has the `windows_subsystem` attribute (Task 1
   DONE) — irrelevant here, listed only so the implementer knows not to touch it.

**Placement decision (D-B, pinned with justification):** `style::apply` is called
ONCE at the top of `TempusDeckApp::new` (NOT in `update`, NOT with a frame guard).
Justification: `new` runs exactly once per app lifetime from the `run_native`
creator closure, so the call is idempotent and cannot re-run per frame — R2.1
explicitly pins "the existing app constructor" and R5 moves it into `with_state`
in Task 5.

## 2. Environment & Execution Constraints (fixed)

- Host has NO Rust/Cargo. All cargo runs inside the Docker container on the Alpine
  VM via the `alpine-vm` MCP:
  1. ALWAYS call `alpine-vm_vm_status` FIRST; if not running/SSH-reachable, STOP
     and report to the caller.
  2. The `alpine-vm_vm_run_command` argument must start with an allowed prefix
     (`docker`, `sh`, `cat`, `ls`…). To run more than one shell step, wrap in a
     single `sh -c "<command string>"` (no `&&` chains at the outer level).
  3. The exit code is authoritative; captured cargo stderr may be missing — that
     is NOT a failure signal. Check logs under gitignored `logs/checks/` with
     `cat /multi-time-counter/logs/checks/<file>`.
- On the Windows host shell, run only single git commands (no `&&` chains).
- File edits use the `edit`/`write` tools with real newlines (no literal `\n`).

## 3. Step 1 — Create `src/app/style.rs` (D-B)

Create the new file with EXACTLY this content (fits all rules: ≤200 lines,
named constants, self-documenting, no tests by conventions §8):

```rust
//! App-wide visual policy (D-B): all text-size and card-spacing constants plus
//! the one-time egui text-style application. Rendering files import these
//! constants instead of hard-coding sizes. Default egui font families and
//! theme/colors are kept; no custom font files.

use eframe::egui;

/// ISO timestamps, empty states and ordinary labels.
pub const BODY_TEXT_SIZE: f32 = 18.0;
/// Tab headings and strong timer names.
pub const HEADING_TEXT_SIZE: f32 = 24.0;
/// Tertiary action and tab buttons.
pub const BUTTON_TEXT_SIZE: f32 = 16.0;
/// egui small-text consumers.
pub const SMALL_TEXT_SIZE: f32 = 14.0;
/// App-wide built-in monospace text style.
pub const MONOSPACE_TEXT_SIZE: f32 = 18.0;
/// Per-card dominant elapsed readout override (32 px, monospaced).
pub const ELAPSED_TEXT_SIZE: f32 = 32.0;
/// Gap inside a card between its sections.
pub const CARD_SECTION_SPACING: f32 = 8.0;
/// Gap between consecutive cards.
pub const CARD_SPACING: f32 = 12.0;

/// Applies the app-wide text sizes once per app lifetime (called from the
/// `TempusDeckApp` constructor; never per frame). Mutates only `text_styles`
/// through the existing style — default families, colors and theme are kept.
pub fn apply(ctx: &egui::Context) {
    ctx.style_mut(|style| {
        style.text_styles.insert(
            egui::TextStyle::Body,
            egui::FontId::proportional(BODY_TEXT_SIZE),
        );
        style.text_styles.insert(
            egui::TextStyle::Heading,
            egui::FontId::proportional(HEADING_TEXT_SIZE),
        );
        style.text_styles.insert(
            egui::TextStyle::Button,
            egui::FontId::proportional(BUTTON_TEXT_SIZE),
        );
        style.text_styles.insert(
            egui::TextStyle::Small,
            egui::FontId::proportional(SMALL_TEXT_SIZE),
        );
        style.text_styles.insert(
            egui::TextStyle::Monospace,
            egui::FontId::monospace(MONOSPACE_TEXT_SIZE),
        );
    });
}
```

Notes:
- Do NOT add `TextStyle::Monospace` family changes beyond the size insert; do NOT
  touch `visuals`, `spacing.item_spacing`, or any color.
- Do NOT add window-sizing constants here yet — those arrive with Task 5 (R5.2).

## 4. Step 2 — Declare & re-export in `src/app/mod.rs` (D-B)

1. In the `mod` declaration list, insert one line in alphabetical position:

   ```rust
   mod style;
   ```

   (between `mod debounce;` and `mod tabs;`).
2. In the `pub use` re-export list, add (after `pub use clock::now_unix;`):

   ```rust
   pub use style;
   ```

   This re-exports the module itself so `crate::app::style` resolves for future
   tasks; internal renderers use `super::style`.
3. Update the module doc comment's file inventory line minimally: add
   "`style`" into the existing backtick list (e.g. `…(`timer_card`), the action
   debounce (`debounce`), the visual policy (`style`)…`). Keep it one sentence.

## 5. Step 3 — Call `apply` once in `src/app/tempus_deck_app.rs`

Three tiny edits:

1. Add to the `use` block: `use super::style;` (alphabetical: after `mod tabs`-line
   imports, before `crate::…` imports).
2. Rename the constructor parameter `_creation_context` → `creation_context`
   (it is now used).
3. Add the call as the FIRST statement of `TempusDeckApp::new`, before the boot
   chain:

   ```rust
   pub fn new(creation_context: &eframe::CreationContext<'_>) -> Result<Self, BootError> {
       style::apply(&creation_context.egui_ctx);
       let data_directory = data_dir::boot_data_dir()?;
       // …rest of the existing body unchanged…
   ```

Do NOT touch `drain_actions`, `update`, the repaint gate, or `TICK_INTERVAL_MS`.

## 6. Step 4 — Restructure `src/app/timer_card.rs` (D-C)

### 6.1 Imports and constants

1. Add: `use super::style;` (after the existing `use super::tabs::TabAction;`).
2. DELETE the line `const CARD_SPACING: f32 = 8.0;` (moved to `style.rs` as 12.0 —
   spec R2.2: "The old private 8 px CARD_SPACING in timer_card.rs is removed").
3. KEEP `const ELAPSED_ERROR_TEXT: &str = "--:--:--";` unchanged.

### 6.2 `show` — exact new body

```rust
pub fn show(&mut self, ui: &mut egui::Ui) {
    egui::Frame::group(ui.style()).show(ui, |card_ui| {
        self.render_name(card_ui);
        self.render_elapsed(card_ui);
        card_ui.add_space(style::CARD_SECTION_SPACING);
        self.render_timestamp(card_ui);
        card_ui.add_space(style::CARD_SECTION_SPACING);
        self.render_buttons(card_ui);
    });
    ui.add_space(style::CARD_SPACING);
}
```

(The two `add_space` calls are unconditional — this is the literal R2.2 order;
a stopped card keeps the trailing space before its empty button row.)

### 6.3 `render_name` — emphatic + separator (secondary level)

```rust
fn render_name(&self, ui: &mut egui::Ui) {
    let name = self.stored_timer.timer().display_name();
    ui.add(egui::Label::new(egui::RichText::new(name).heading().strong()));
    ui.separator();
}
```

Pinned form per R2.2: `ui.add(egui::Label::new(...heading().strong()))` — do NOT
switch to `ui.heading(...)`; do NOT use Monospace for the name.

### 6.4 `render_elapsed` — dominant primary level

```rust
fn render_elapsed(&self, ui: &mut egui::Ui) {
    ui.label(
        egui::RichText::new(self.elapsed_text())
            .monospace()
            .size(style::ELAPSED_TEXT_SIZE),
    );
}
```

`elapsed_text()` (live/frozen computation + `"--:--:--"` fallback) is UNCHANGED.

### 6.5 Everything else — UNCHANGED

- `render_timestamp`: keep method name and body byte-identical (state-exclusive
  ISO line; Body style is `ui.label`'s default — no size call goes here).
- `render_buttons`, `render_action_button`, `button_label`, the `TabAction`
  queueing, `DebounceClock` usage: byte-identical (buttons get 16 px from the
  app-wide `TextStyle::Button` automatically — no per-button size code).
- Module doc comment (lines 1–5): update minimally to describe the new hierarchy,
  e.g. one added sentence: "Hierarchy per card: strong heading name + separator
  (secondary), dominant monospaced elapsed readout (primary), Body-size ISO
  timestamps, tertiary debounced buttons."

## 7. Constraint Invariants (verify before gate; checklist)

- [ ] Debounce logic untouched: `BUTTON_DEBOUNCE_MS`, `allow`/`mark_used`,
      `render_action_button` flow, creation gate — zero diff.
- [ ] ISO fallback rules untouched: `"-"` for missing `stopped_at()`,
      `"--:--:--"` for `elapsed_seconds` errors — zero diff.
- [ ] `SegmentVisibility::all_visible()` usage untouched — zero diff.
- [ ] `CARD_SPACING` re-valued ONLY via `style::CARD_SPACING = 12.0`; no other
      spacing constant introduced in card code (all from `style`).
- [ ] No changes to `app_state.rs`, `domain/`, `persistence/`, `time/`, `main.rs`.
- [ ] Repaint gating untouched: single post-drain
      `request_repaint_after(TICK_INTERVAL_MS)` gated by `has_running_timers()`.
- [ ] `style::apply` called exactly ONCE, from `TempusDeckApp::new` only.
- [ ] No custom font files, no `FontDefinitions`/`set_fonts`, no color/visuals/theme code.
- [ ] `tabs.rs` untouched (Task 3 owns it).

## 8. 200-Line Watch Rule (pinned)

`timer_card.rs` grows from 99 to roughly 110–120 lines. **Split ONLY if the file
exceeds 190 lines after the edits** (expected: it will not). If it does, split
exactly this way: create `src/app/card_layout.rs` and move `render_name`,
`render_elapsed` and `render_timestamp` into a free function set taking
`(&StoredTimer, &mut egui::Ui)`, leaving `TimerCard` (params, `show`, buttons,
debounce) in `timer_card.rs`; add `mod card_layout;` + `pub use card_layout;`
to `mod.rs`. Do NOT split `style.rs` or anything else.

## 9. Tests Statement (explicit)

- **No new tests are required for this task.** `style.rs` holds plain `f32`
  constants and one egui-mutating function — egui render code is untested per
  `docs/egui-ui-conventions.md` §8 (rendering files stay thin and untested).
- No state logic, domain, persistence or debounce code changes, so existing
  test suites must pass unchanged. Any test failure at the gate indicates an
  accidental out-of-scope edit — STOP and report.

## 10. Step 5 — Container Gate (via `alpine-vm` MCP)

1. `alpine-vm_vm_status` → must be running + SSH reachable, else STOP.
2. Run the gate (exact command, single invocation):
   ```
   docker compose -f /multi-time-counter/docker-compose.yml run --rm rust sh scripts/dev-checks.sh
   ```
3. Record: exit code, printed log file path (`logs/checks/dev-checks-<UTC>.log`),
   and the `PASS|FAIL` line for fmt-check / check / test / clippy.
4. Acceptance: exit 0 **and** last line `ALL CHECKS PASSED`. On any FAIL: STOP,
   report the log filename + failing check; do NOT fix unrelated failures, do NOT
   drop `--locked`, do NOT apply `cargo fmt` fixes silently beyond re-running.

## 11. Step 6 — Windows Release Cross-Build Check (via `alpine-vm` MCP)

Visual verification later needs a fresh operator exe; prove the release target
still links after this change (same pattern as the Task 1 plan §6.2):

```
docker compose -f /multi-time-counter/docker-compose.yml run --rm -e CARGO_TARGET_X86_64_PC_WINDOWS_GNU_LINKER=x86_64-w64-mingw32-gcc rust cargo build --locked --release --target x86_64-pc-windows-gnu
```

- Exit 0 required; on failure STOP and report (never remove `--locked`).
- Do NOT run objdump subsystem proofs again (Task 1 proved them; nothing in this
  task touches `main.rs`), and do NOT copy anything to `dist/`.

## 12. Step 7 — Commit (git actions for this task only)

1. Branch check FIRST (single command): `git branch --show-current` → must print
   `feat/wave2-ui-polish`. Anything else: STOP and report to the caller.
2. Re-run `git status` and re-read `.gitignore` (gitignore-compliance rule).
   Known working-tree items that must remain UNSTAGED:
   - `.kilo/plans/20261209-wave2-app-shell-tabs-frontend-spec.md` (modified) —
     the spec file belongs to Task 6's completion step; leave as-is.
   - `.playwright-mcp/` (untracked, not gitignored) — NEVER stage.
   - `logs/` (gitignored) — never staged.
3. Stage exactly the four files (single command):
   ```
   git add src/app/style.rs src/app/mod.rs src/app/tempus_deck_app.rs src/app/timer_card.rs
   ```
4. Verify the staged set (single command): `git diff --cached --stat` — must show
   ONLY those four paths. If anything else is staged: `git reset HEAD <path>` and
   re-verify; never force-add gitignored files.
5. Commit (single command):
   ```
   git commit -m "feat(app): larger readable fonts and card visual hierarchy"
   ```
6. Do NOT push (workflow step 5 is the caller's), do NOT mark the TODO task
   `[DONE]` (workflow step 4.6).

## 13. Workflow Continuation (after commit, per Critical Workflow)

- 4.3: code review + simplifier run in parallel on the single commit's diff
  (`git show HEAD`); fix findings only within this task's file set.
- 4.4: minimal docs note is DEFERRED to Task 6 (conventions/architecture updates
  are Task 6 deliverables) — no docs edits in this task.
- 4.5a: static evidence for V21–V24 below (operator visual checks happen later).
- 4.5b: adherence check against `.agent/WORKFLOWS.md` and rules.
- 4.6: caller marks the TODO; this plan does not edit the TODO file.

## 14. Static Evidence Map for Verification (4.5a inputs)

- **V21 (app-wide style):** `style.rs` exists with the exact R2.1 constants;
  `apply` mutates Body=18/Heading=24/Button=16/Small=14/Monospace=18 via
  `ctx.style_mut`/`text_styles.insert`; call site is exactly once in
  `TempusDeckApp::new`; no `FontDefinitions`/theme/color code anywhere.
- **V22 (name separation):** `render_name` uses
  `ui.add(egui::Label::new(RichText::new(name).heading().strong()))` followed
  immediately by `ui.separator()` (applies to Running, Paused and History cards
  since one card component serves all states).
- **V23 (dominant elapsed):** `render_elapsed` uses
  `RichText::new(...).monospace().size(style::ELAPSED_TEXT_SIZE)` (32 px) with the
  unchanged live/frozen calculation and `"--:--:--"` fallback.
- **V24 (hierarchy/spacing):** ISO lines stay default-Body `ui.label` with
  `ui.add_space(style::CARD_SECTION_SPACING)` (8 px) before them and before the
  button row; inter-card `ui.add_space(style::CARD_SPACING)` (12 px) after the
  frame; buttons unchanged with labels "Pause"/"Resume"/"Stop" and 300 ms debounce.
- Operator-run visual checks (V21–V24 GUI side) are captured later by the planner
  with the rebuilt release exe — out of this task's scope.
