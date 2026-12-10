# Task 2 Implementation Plan — Wave 2: Three-Tab Skeleton (4.1b)

> Source TODO: `.agent/todos/20261209/20261209-todo-4-wave2-app-shell-tabs.md` (Task 2)
> Global plan (fixed decisions D1–D12): `.kilo/plans/20261209-wave2-app-shell-tabs.md`
>   — this task = **D2** (`tabs.rs` dispatch), **D8** (History read-only), **D9** (Settings placeholder)
> Front-end spec (4.1a): `.kilo/plans/20261209-wave2-app-shell-tabs-frontend-spec.md`
>   — §2 tab spec is normative; checklist items V5, V6, V7, V8, V14, V17, V18, V19 apply here.
> Implementer: junior dev (50% restriction) — follow every step exactly as written.
> Workflow: Critical Workflow step 4.2 (implementation) on branch
> `feat/wave2-egui-app-shell-tabs`.

## 0. Scope

**In scope (Task 2 only):**

1. `tabs.rs`: real tab selector row constructing all three `Tab` variants; dispatch
   to three content render fns.
2. Running tab: minimal provisional rows for running + paused timers + empty state.
3. History tab: read-only minimal rows for stopped timers (name + stop ISO) + empty state.
4. Settings tab: placeholder body only (D9).
5. `tempus_deck_app.rs`: wire the changed `TabView` signature.
6. REMOVE `#[allow(dead_code)]` from `Tab` (Task 1 review + adherence report mandate).

**Out of scope (explicit — do NOT touch):**

- Timer cards (`timer_card.rs` does not exist yet — created in Task 3) and real card
  layout (name/live HH:MM:SS/start ISO/buttons). Task 2 rows are deliberately
  provisional; Task 3 replaces them.
- "New timer" action / creation flow (Task 3; D6).
- Repaint-on-tick / any `request_repaint_after` call (Task 4; D5). No elapsed-time
  computation at all in this task.
- Settings tab content (Wave 5), info window (Wave 3), backdating (Wave 3).
- Docs updates (`project-structure.md`, `architecture.md`, `docs/`) and version
  bump — Task 5 / D10 (version stays 0.1.0; verify-only was Task 1).
- No new dependencies (`Cargo.toml` untouched); `Cargo.lock` untouched.

## 1. Pre-Checks (Step 4.2 entry)

1. Verify branch: `git branch --show-current` on host must output
   `feat/wave2-egui-app-shell-tabs`. **STOP and report to the caller if not.**
2. Verify clean tree: `git status` — expected: "nothing to commit, working tree
   clean" (Task 1 is committed at `f0e0da3`). If dirty, report to caller before
   starting (do not commit unrelated changes).
3. Re-read the two files to modify: `src/app/tabs.rs`, `src/app/tempus_deck_app.rs`.
   Their current state matches the snippets in §3/§4 below (verify before editing).

## 2. Design Decisions Already Fixed (do not re-decide)

| # | Decision | Value |
|---|---|---|
| 1 | Selector widget | **Row of `ui.selectable_label` items inside `ui.horizontal`, at the top of `TabView::show`.** NOT `TopBottomPanel` tabs (TabView renders inside the existing `CentralPanel` from Task 1; spec §2 explicitly permits either and `selectable_value`/`selectable_label` is the documented egui 0.31 idiom for an enum tab row). |
| 2 | Selection mutation | `TabView` holds `selected: &'a mut Tab`; clicking a label writes through it (standard immediate-mode pattern). Method renamed `render` → `show` and takes `&mut self`. |
| 3 | Running-tab order | `running_timers()` first, then `paused_timers()` (spec §2: running first, then paused; `list_by_state` SQL is `ORDER BY id` — `src/persistence/statements.rs` line 14 — so ascending id is already guaranteed; do NOT sort in UI). |
| 4 | Row rendering | Minimal provisional rows via two private free functions (one per tab kind) so Task 3 swaps them for `timer_card.rs`. No buttons, no elapsed values, no repaint. |
| 5 | History read-only | Name + stop ISO only (`crate::time::format_iso_utc`). No edit affordances of any kind (D8; name/comment editing is Wave 3). |
| 6 | Settings | `ui.heading("Settings")` + one placeholder label "Settings (implemented in Wave 5)." — no controls (D9). |
| 7 | Testable seam | **None — tabs.rs stays egui-dependent and untested.** Explicit rationale (D11): the only logic is iteration order (fixed by the `AppState` list order) and `format!` of two display strings (trivial, no branching beyond the defensive `None` case). A "row view-model" seam would test a `format!` call — no behavior worth a test. This is the sanctioned call per D11 "egui files kept thin and untested"; the plan states it here so no implementer judgement is needed. Gate `cargo test` still covers `app_state.rs` (3 tests). |
| 8 | Tab labels | `Tab::label(self) -> &'static str` — private assoc fn returning "Running"/"History"/"Settings". Same literal strings used for the per-tab content headings (keeps V5 label check single-sourced). |
| 9 | Max-args rule | All render fns take ≤ 2 params (`(&self, ui)` or `(ui, timer)`). No param-object needed. |
| 10 | Line budget | Estimated final `tabs.rs` ≈ 115–130 lines — well under 200. Contingency split is encoded in §7 (sanctioned, not a judgement call). |

## 3. File 1 — `src/app/tabs.rs` (rewrite)

Exact target structure (signatures are fixed; implementer writes the bodies
following the sketches — not a blind paste, fill in details yourself):

```rust
//! Tab dispatch: top-level selector row (Running | History | Settings) and the
//! three tab contents. Row rendering is provisional — Task 3 replaces it with
//! timer cards (`timer_card.rs`); layout switching reuses this content in Wave 5.

use eframe::egui;

use super::app_state::AppState;
use crate::domain::{Timer, TimerState};
use crate::time::format_iso_utc;
```

(Keep the existing `use super::app_state::AppState;` line, extend imports as shown.)

### 3.1 `Tab` enum — remove the allow attribute

Current lines 8–15 become exactly:

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tab {
    Running,
    History,
    Settings,
}
```

No `#[allow(dead_code)]`, no doc comment about "arrives in Task 2" — the selector
below now constructs every variant, so the attribute must be deleted.

Private label helper (member-private rule):

```rust
impl Tab {
    fn label(self) -> &'static str {
        match self {
            Tab::Running => "Running",
            Tab::History => "History",
            Tab::Settings => "Settings",
        }
    }
}
```

### 3.2 `TabView` — mutable selection + `show`

```rust
/// Param-object exception to the max-args rule: carries state + selection together.
pub struct TabView<'a> {
    pub app_state: &'a AppState,
    pub selected: &'a mut Tab,
}

impl TabView<'_> {
    pub fn show(&mut self, ui: &mut egui::Ui) {
        self.show_selector_row(ui);
        ui.separator();
        match *self.selected {
            Tab::Running => self.render_running_tab(ui),
            Tab::History => self.render_history_tab(ui),
            Tab::Settings => self.render_settings_tab(ui),
        }
    }
}
```

`show_selector_row` (private; nested depth = 2, inside the loop):

```rust
fn show_selector_row(&mut self, ui: &mut egui::Ui) {
    ui.horizontal(|selector| {
        for tab in [Tab::Running, Tab::History, Tab::Settings] {
            let is_selected = tab == *self.selected;
            if selector.selectable_label(is_selected, tab.label()).clicked() {
                *self.selected = tab;
            }
        }
    });
}
```

(If the mutable borrow of `self.selected` inside the closure fights the compiler,
the sanctioned fallback is the `selectable_value` form:
`ui.horizontal(|selector| { selector.selectable_value(&mut selection, Tab::Running, Tab::Running.label()); ... })`
with a local `let mut selection = *self.selected;` read before the closure and
`*self.selected = selection;` written after it. Pick the first form; only fall back
if it fails to compile.)

### 3.3 Running tab (V6; no buttons, no elapsed, no repaint)

```rust
fn render_running_tab(&self, ui: &mut egui::Ui) {
    ui.heading(Tab::Running.label());
    let has_active_timers =
        !self.app_state.running_timers().is_empty() || !self.app_state.paused_timers().is_empty();
    if has_active_timers {
        for stored_timer in self.app_state.running_timers() {
            provisional_running_row(ui, stored_timer.timer());
        }
        for stored_timer in self.app_state.paused_timers() {
            provisional_running_row(ui, stored_timer.timer());
        }
    } else {
        ui.label("No active timers.");
    }
}
```

Note: the two-for-loop merge **is** the spec §2 ordering (running first, then
paused, ascending id from the repo); no intermediate merged Vec, no sorting.
The `has_active_timers` boolean is extracted to a single binding per the
single-section-boolean rule — it is one `||` condition assigned to a named
variable before use, which satisfies the rule (no compound condition inside
`if`). If clippy flags this shape, restructure as:

```rust
fn render_running_tab(&self, ui: &mut egui::Ui) {
    ui.heading(Tab::Running.label());
    for stored_timer in self.app_state.running_timers() {
        provisional_running_row(ui, stored_timer.timer());
    }
    for stored_timer in self.app_state.paused_timers() {
        provisional_running_row(ui, stored_timer.timer());
    }
    if self.app_state.running_timers().is_empty() && self.app_state.paused_timers().is_empty() {
        ui.label("No active timers.");
    }
}
```

— and if THAT is rejected too, extract `fn has_active_timers(&self) -> bool` as a
private method on `TabView` and call it from the `if`. Implementer tries in the
order listed; each form is sanctioned.

### 3.4 History tab (V7 — read-only, D8)

```rust
fn render_history_tab(&self, ui: &mut egui::Ui) {
    ui.heading(Tab::History.label());
    if self.app_state.stopped_timers().is_empty() {
        ui.label("No stopped timers.");
        return;
    }
    for stored_timer in self.app_state.stopped_timers() {
        provisional_stopped_row(ui, stored_timer.timer());
    }
}
```

### 3.5 Settings tab (V8 — D9)

```rust
fn render_settings_tab(&self, ui: &mut egui::Ui) {
    ui.heading(Tab::Settings.label());
    ui.label("Settings (implemented in Wave 5).");
}
```

### 3.6 Provisional row helpers (Task 3 swaps these — keep exactly two)

```rust
fn provisional_running_row(ui: &mut egui::Ui, timer: &Timer) {
    let state_text = match timer.state() {
        TimerState::Running => "Running",
        TimerState::Paused => "Paused",
        TimerState::Stopped => "Stopped",
    };
    ui.label(format!("{} — {}", timer.display_name(), state_text));
}

fn provisional_stopped_row(ui: &mut egui::Ui, timer: &Timer) {
    let stop_text = timer
        .stopped_at()
        .map(format_iso_utc)
        .unwrap_or_else(|| "-".to_string());
    ui.label(format!("{} — {}", timer.display_name(), stop_text));
}
```

Both are file-private free functions (prefer-private rule). The `" — "` is an
em dash; egui renders it fine. The `unwrap_or_else` on `stopped_at()` is the
defensive `None` case (a stopped timer always has one per the domain, but `Option`
is the API).

Do NOT add: elapsed seconds, `format_hhmmss`, start ISO, buttons, debounce, IDs —
those arrive with the real card in Task 3.

## 4. File 2 — `src/app/tempus_deck_app.rs` (wiring change only)

`impl eframe::App for TempusDeckApp` body becomes:

```rust
impl eframe::App for TempusDeckApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ctx, |ui| {
            let mut tab_view = TabView {
                app_state: &self.app_state,
                selected: &mut self.selected_tab,
            };
            tab_view.show(ui);
        });
    }
}
```

Changes: field `selected: &mut self.selected_tab` (was `selected: self.selected_tab`)
and method call `.show(ui)` (was `.render(ui)`). Nothing else in this file changes
— boot wiring (`new`) is Task 1 output and stays as-is. The two field borrows are
disjoint, so edition-2021 closure capture permits them; no restructuring needed.

## 5. Rule-Compliance Checklist (run after edits, before gate)

1. `src/app/tabs.rs` and `src/app/tempus_deck_app.rs` ≤ 200 lines each
   (`wc -l` in the container, or read the file on host). Expected ≈ 120 and 50.
2. No `#[allow(...)]` anywhere in `src/app/` — search for `allow(` in both files;
   expect zero hits (the dead_code allow MUST be gone).
3. No commented-out code; module doc comments and the provisional-row note are
   the only comments.
4. Nesting ≤ 2 levels everywhere (for-loops inside methods are depth 1; the
   selector closure body is depth 2).
5. No public member added beyond `Tab`, `TabView`, `show` — all helpers private.
6. No new `pub use` needed in `src/app/mod.rs` — `tabs` stays a private module;
   nothing outside `app/` consumes `Tab`/`TabView` (verify: `grep "tabs::"` across
   `src/` — only `tempus_deck_app.rs` references it). Leave `mod.rs` untouched.
7. Self-documenting names as given; no magic numbers introduced (this task has
   none).

## 6. Container Gate (mandatory before commit)

1. Call `alpine-vm_vm_status` FIRST. If the VM is down, STOP and report
   "gate run requested" to the caller (no host fallback — host has no Cargo).
2. Run exactly:
   `docker compose -f /multi-time-counter/docker-compose.yml run --rm rust sh scripts/dev-checks.sh`
3. Exit code is authoritative (stderr may be missing from MCP capture). Logs land
   in `logs/checks/` (gitignored). Required result: `ALL CHECKS PASSED` / exit 0.
4. If a check fails: fix, re-run the gate. `cargo fmt --check` failures mean
   formatting drift — run `cargo fmt` in the same container invocation style
   (`docker compose -f /multi-time-counter/docker-compose.yml run --rm rust cargo fmt`),
   re-run the gate. Clippy `-D warnings` failures: fix the code (no allow attributes).
5. Expected: all 4 checks PASS; `cargo test --locked` still green (124 tests =
   120 Wave 1 + 3 app_state + 1 boot-wiring test from Task 1 — exact count may
   differ by ±1; the requirement is simply zero failures).

## 7. Contingency — Sanctioned File Split (only if a file would exceed 200 lines)

Not expected (est. ≈ 120 lines). If after writing, `tabs.rs` exceeds 200 lines,
the split is FIXED as follows — do not invent an alternative:

- New files `src/app/running_tab.rs`, `src/app/history_tab.rs`, `src/app/settings_tab.rs`.
  Each holds its `render_*_tab` fn (renamed `pub(crate) fn show(ui: &mut egui::Ui, app_state: &AppState)`)
  plus its provisional row helper.
- `tabs.rs` keeps `Tab`, `Tab::label`, `TabView`, `show_selector_row`, and the
  match dispatch, calling `running_tab::show(ui, self.app_state)` etc.
- `src/app/mod.rs` gains `mod running_tab; mod history_tab; mod settings_tab;`
  (private, after the existing `mod` lines).
- Split BEFORE the gate run, then run the gate once.

## 8. Git Steps

1. Branch was verified in §1. No branch creation here (already on the feature branch).
2. After the gate passes: `git status` — confirm only intended files changed
   (`src/app/tabs.rs`, `src/app/tempus_deck_app.rs`; expected also: nothing under
   `logs/` — it is gitignored, never stage it).
3. `.gitignore` compliance: read `.gitignore` (already known: `logs/`, `target/`,
   `*.log` ignored). Run `git status`; if any gitignored file appears staged,
   unstage it before committing.
4. Stage exactly: `git add src/app/tabs.rs src/app/tempus_deck_app.rs`
5. Commit message (single commit, matches repo style):
   `feat(app): render the three-tab skeleton with running, history and settings lists`
6. Do NOT push (push happens at workflow close, Step 5 of the global plan).

## 9. Post-Implementation Review Inputs (for 4.3)

Reviewer should verify against frontend-spec checklist:
- **V5** three tabs labeled Running/History/Settings, Running default
  (`selected_tab: Tab::Running` from Task 1 `new` — unchanged).
- **V6** running + paused merged, running first, ascending id (repo ORDER BY id).
- **V7** history rows read-only: zero buttons, zero edit affordances.
- **V8** settings placeholder label only.
- **V14** no `Connection`/SQL references in rendering paths.
- **V17** `tabs.rs` contains no domain/persistence logic beyond display strings.
- **V18** gate exit 0.
- Prohibition check: no `request_repaint_after`, no `format_hhmmss`, no
  `elapsed_seconds`, no "New timer" — those are Tasks 3/4.
- Carry-forward check: `#[allow(dead_code)]` removed.

## 10. Deliverables Summary

- Modified: `src/app/tabs.rs` (selector row + three tab contents + 2 provisional
  row helpers + allow-attribute removal), `src/app/tempus_deck_app.rs` (3-line
  wiring change).
- Gate: `ALL CHECKS PASSED` (exit 0).
- Commit: one `feat(app)` commit on `feat/wave2-egui-app-shell-tabs`.
- Explicitly not done here: timer cards, creation action, repaint, settings
  content, info window, docs, version bump (all later tasks/waves).
