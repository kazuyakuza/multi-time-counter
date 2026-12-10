# Task 2 Simplification Plan — Wave 2: Three-Tab Skeleton (4.3 code-simplifier)

> **Scope reviewed:** `src/app/tabs.rs` (107 lines) and `src/app/tempus_deck_app.rs`
> (47 lines) as committed in `f52b09b` (only files touched by Task 2).
> **Authority:** global plan D1–D12 (FIXED — untouched by this plan), task plan
> `.kilo/plans/20261209-wave2-task2-three-tab-skeleton.md` (§2 decision table,
> §3.2 sanctioned selector forms, §5 rule checklist), `.kilo/rules/`
> (max-depth, single-section-boolean, prefer-private, max-lines).
> **Verdict:** implementation is close to plan-identical; ONE low-risk, single-function
> simplification is warranted (S1 below). Everything else is intentional design or
> Task-3-provisional code — see §3 "do NOT change".
> **Behavior:** zero change; no decision D1–D12 is modified; gate must stay green.

## 1. Simplification steps (implement EXACTLY as written)

### S1 — `src/app/tabs.rs`: rewrite `show_selector_row` in the `selectable_value` form

**Why:** the current body nests three block levels (horizontal closure →
`for` → `if .clicked()`), which is at the limit of the max-depth rule (≤ 2).
`selectable_value` combines "render selected-state label" + "assign on click"
into one call, so the `if` and the `is_selected` temp disappear, the loop
becomes a single statement, and `self` is no longer mutably captured inside
the closure. This is the SAME shape the task plan §3.2 already sanctions
("the sanctioned fallback is the `selectable_value` form"), so it is a
sanctioned code shape, not a new design decision. egui renders the identical
`SelectableLabel` widgets either way: visual and interaction behavior are
unchanged (semantics: on click, `selection` becomes the tab; labels compare
`selection == tab` at render time — same-frame highlight behavior identical
to the current write-through).

**Action:** replace ONLY the body of `show_selector_row` (currently lines
45–57 of `src/app/tabs.rs`) with:

```rust
    fn show_selector_row(&mut self, ui: &mut egui::Ui) {
        let mut selection = *self.selected;
        ui.horizontal(|selector| {
            for tab in [Tab::Running, Tab::History, Tab::Settings] {
                selector.selectable_value(&mut selection, tab, tab.label());
            }
        });
        *self.selected = selection;
    }
```

Notes for the implementer:
- No other line in `tabs.rs` changes. No import changes: `selectable_value`
  is a method on `&mut egui::Ui` (available in the pinned egui 0.31 from
  Task 1; it has existed for many prior versions).
- `Tab` already derives `Copy + PartialEq + Clone + Debug + Eq + 'static`,
  which is exactly what `selectable_value` requires — no derive changes.
- `tempus_deck_app.rs` is NOT touched.
- If compilation fails, STOP and report the exact error; do not invent an
  alternative widget.

## 2. Gate (mandatory after S1, before any commit)

1. `alpine-vm_vm_status` first. If the VM/SSH is unreachable, STOP and report
   "gate run requested" to the caller (no host fallback — host has no Cargo).
2. Run exactly:
   `docker compose -f /multi-time-counter/docker-compose.yml run --rm rust sh scripts/dev-checks.sh`
   (generous timeout; exit code is authoritative).
3. Expected: `ALL CHECKS PASSED`, exit 0. No new/changed tests (rendering-only
   file, untested by design per D11; test count unchanged from the Task 2 gate
   run at `f52b09b`).
4. `tabs.rs` line count after S1: expect ~104 (≤ 200 cap respected).
5. Stage exactly `src/app/tabs.rs`. Commit only if the caller's workflow step
   authorizes it (suggested message:
   `refactor(app): flatten the tab selector row via selectable_value`).
   Never stage `logs/`.

## 3. Reviewed and DELIBERATELY KEPT (do not "simplify" these — out of bounds)

| Item | Why it stays |
|---|---|
| `provisional_running_row` / `provisional_stopped_row` share the final `ui.label(format!("{} — {}", ...))` line | Intentionally provisional helpers (module doc + task plan §3.6): Task 3 deletes both and replaces them with `timer_card.rs`. A third shared helper would add indirection living for exactly one task. Dedup here is premature abstraction; explicitly out of scope per the review constraint. |
| `render_running_tab` / `render_history_tab` both open with `ui.heading(Tab::X.label())` | Two-line structural echo, not duplication worth a helper; a `fn heading_of(tab)` wrapper would only hide one call. |
| `has_active_timers` let binding with `||` | The `if` statement itself is single-section (`if has_active_timers`), satisfying the single-section-boolean rule; extracting `fn has_active_timers(&self)` is the task plan's own third-order fallback, not needed. |
| `pub` on `Tab`, `TabView`, its fields, and `show` | `mod tabs` is private to `app` (`src/app/mod.rs` line: `mod tabs;`), so external reachability is already capped at the `app` subtree; `tempus_deck_app.rs` needs the fields for struct-literal construction. Task plan §5.5 sanctions exactly this surface. Demoting to `pub(super)` is cosmetic churn with zero encapsulation gain. |
| Two sequential `for` loops in `render_running_tab` (running, then paused) | This IS spec §2 ordering (running first, then paused, ascending id from repo); merging into one Vec would add an allocation Task 3 discards. |
| `impl TabView<'_>` | elided-lifetime impl header; clippy-clean at gate `f52b09b`. |
| `tempus_deck_app.rs` `let mut tab_view = TabView { … }; tab_view.show(ui);` | Named binding kept for readability (same rationale the Task-1 simplification plan recorded for boot-wiring bindings). |
| No test seam for `tabs.rs` | D11 + task plan §2 decision 7: egui rendering files stay thin and untested. |

## 4. Completion criteria

- [ ] `show_selector_row` matches §1 S1 exactly (modulo pure `cargo fmt` drift).
- [ ] No other file or line modified; no `#[allow(...)]` introduced.
- [ ] Nesting audit: no block in `tabs.rs` exceeds 2 levels from the enclosing
      function/closure body root (`show_selector_row` is now closure → `for` only).
- [ ] Container gate `ALL CHECKS PASSED` (exit 0), test count unchanged.
- [ ] Committed on `feat/wave2-egui-app-shell-tabs` (if authorized), staging only
      `src/app/tabs.rs`.
