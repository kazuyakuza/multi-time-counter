# Task 3 Simplification Plan (Wave 2 — 4.3 Review Output)

> Reviewed at HEAD `739d82a` on `feat/wave2-egui-app-shell-tabs` (commits 94cea35,
> 0ba7b47, 739d82a). Scope: `src/app/debounce.rs`, `src/app/timer_card.rs`,
> `src/app/tabs.rs`, `src/app/tempus_deck_app.rs`, `src/app/app_state.rs`,
> `src/app/app_state_tests.rs`, `src/app/boot_error.rs`, `src/domain/timer_state.rs`
> (Hash derive).
> Constraints honored: zero behavior change; fixed decisions D1–D12 and T3-D1…T14
> untouched (TabAction queue + debounce semantics preserved); no Task 4/5 scope;
> files stay ≤ 200 lines.
> **Verification evidence:** both changed files below were compile-verified as the
> exact content in this plan: full gate (`fmt-check`, `cargo check --locked`,
> `cargo test --locked`, `cargo clippy --locked -- -D warnings`) ran green
> (`ALL CHECKS PASSED`, exit 0, log `dev-checks-20261210T141047Z.log`) against a
> throwaway copy of the crate at `739d82a` with these two files replaced. The repo
> working tree was never modified by the review.

## 1. Findings

| # | File | Issue | Action |
|---|------|-------|--------|
| S1 | `src/app/tabs.rs` | `TimerCard` construction + show loop is triplicated verbatim (running, paused, history — 3 identical 8-line blocks) | Apply Step 1 |
| S2 | `src/app/tempus_deck_app.rs` | `create_timer` and `apply_action` are two near-identical "call → on Err reload defensively" wrappers; the T3-D5 policy is expressed twice | Apply Step 2 |
| — | `src/app/debounce.rs` | Two constructor struct-literals (`new` / `with_now_fn`) duplicate field init | REJECTED (conflicts with T3-D6 `#[cfg(test)]` wording; gain ≈ 5 lines; see §4) |
| — | `src/app/timer_card.rs` | Single state-driven component; branches are already unified per T3-D1 | No change |
| — | `src/app/app_state.rs` | Clean; ops ≤ 15 lines; no dead code | No change |
| — | `src/app/app_state_tests.rs` | 188 lines (< 200); test-fixture repetition is idiomatic and self-documenting | No change |
| — | `src/app/boot_error.rs` | Minimal error plumbing; `From` impls are used via `?` | No change |
| — | `src/domain/timer_state.rs` | `Hash` derive is required by `DebounceClock`'s HashMap key | No change |

Rule audit at HEAD: every scope file ≤ 200 lines; no method body > 50 lines; no
nesting > 2; no dead helpers; no commented-out code; boolean conditions single
section (`has_active_timers` already extracted). The only findings with genuine
simplification value are S1 and S2.

## 2. Step 1 — `src/app/tabs.rs`: one card-list render helper (S1)

Goal: replace three verbatim `TimerCard { … }` loops with one `render_cards`
method. Net: −11 lines (138 → 127). Behavior identical: same iteration order
(running cards, then paused cards; history = stopped only), same empty-state
labels, same deferred-action queueing.

> **Supersedes note (binding):** Task 3's implementation plan (step 3.2 "BORROW-CHECK
> RULE") asserted a `&mut self` helper could not compile. This was tested and is
> FALSE for the exact shape below: `TabView.app_state` is a `&'a AppState` field, so
> `self.app_state.running_timers()` yields `&'a [StoredTimer]` independent of the
> `&mut self` reborrow, and two-phase borrows allow it as a call argument. The exact
> content below passed the full gate at `739d82a`.

Apply four edits, in order, to the file as it exists at HEAD:

**1a.** After the line `use crate::domain::{TimerAction, UnixSeconds};` add:

```rust
use crate::persistence::StoredTimer;
```

**1b.** Change the impl header line `impl TabView<'_> {` to:

```rust
impl<'a> TabView<'a> {
```

**1c.** Replace the whole `render_active_cards` method (HEAD lines 86–109, the two
copy-pasted for-loops) with:

```rust
    fn render_active_cards(&mut self, scroll_ui: &mut egui::Ui) {
        if !self.has_active_timers() {
            scroll_ui.label("No active timers.");
            return;
        }
        self.render_cards(scroll_ui, self.app_state.running_timers());
        self.render_cards(scroll_ui, self.app_state.paused_timers());
    }

    fn render_cards(&mut self, scroll_ui: &mut egui::Ui, stored_timers: &'a [StoredTimer]) {
        for stored_timer in stored_timers {
            let mut card = TimerCard {
                stored_timer,
                now: self.now,
                debounce: &mut *self.debounce,
                actions: &mut *self.actions,
            };
            card.show(scroll_ui);
        }
    }
```

**1d.** In `render_history_tab`, replace the for-loop block (HEAD lines 122–130,
`for stored_timer in self.app_state.stopped_timers() { … }`) with:

```rust
            self.render_cards(scroll_ui, self.app_state.stopped_timers());
```

`render_cards` is the only new name; keep every other method byte-identical.
`render_cards(&mut self, ui, timers)` = 2 params + receiver (same shape as the
existing `render_action_button`), nesting ≤ 2, body 11 lines.

## 3. Step 2 — `src/app/tempus_deck_app.rs`: one drain site (S2)

Goal: fold `create_timer` / `apply_action` into `drain_actions` so the T3-D5
"ignore + defensive reload" policy exists once. Net: −11 lines (93 → 82).
Behavior identical: per-action `now_unix()` read at drain time (T3-D12),
`Err → let _ = reload_from_db()`, no logging, queue drained after the
`CentralPanel` closes (T3-D3 unchanged).

Apply the gate-verified final content for the `impl TempusDeckApp` block:

**2a.** DELETE the import line:

```rust
use crate::domain::TimerAction;
```

**2b.** Replace the three methods `create_timer`, `apply_action`, `drain_actions`
(HEAD lines 42–69) in one piece with:

```rust
    /// Errors are ignored at the UI layer and the lists are reloaded
    /// defensively (T3-D5: no-op + reload; no logging dependency in Wave 2).
    /// `now` is read per action at drain time (T3-D12).
    fn drain_actions(&mut self, actions: Vec<TabAction>) {
        for tab_action in actions {
            let outcome = match tab_action {
                TabAction::CreateTimer => self.app_state.create_timer(now_unix()),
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
```

Everything else in the file (module doc, remaining imports, struct, `new`,
`eframe::App::update`) stays byte-identical.

## 4. Rejected candidates (do NOT implement)

- **debounce.rs constructor dedup** (single `with_now_fn` called by `new`):
  T3-D6 fixes `with_now_fn` as `#[cfg(test)]`, which forces the duplicate struct
  literal in `new()`; changing the gate touches a fixed decision for ~5 lines.
- **`AppState::machine_timezone()` / `database_path()` visibility**: no production
  caller outside the crate today, but the type is deliberately re-exported
  (`app::AppState`) and narrowing two accessors while sibling methods stay `pub`
  would make the surface inconsistent — an API-shape decision for a later wave,
  not a zero-risk simplification.
- **Per-frame `String` allocations** (`format_hhmmss`/`format_iso_utc` results,
  per-frame `Vec<TabAction>`): required by egui immediate-mode label APIs and by
  T3-D3; allocations are frame-scoped and freed; caching them would be a Task 4
  concern (out of scope).
- **`timer_card.rs` render-path unification**: already one component per T3-D1;
  the Running/Paused/Stopped difference is exactly one `match` on state.

## 5. Execution procedure (implementer — no judgment calls)

0. Preconditions (STOP on mismatch): branch
   `feat/wave2-egui-app-shell-tabs`; `git status --porcelain` empty except the
   untracked Task 3 implementation plan md; `alpine-vm_vm_status` reachable.
1. Apply Step 1 exactly (`src/app/tabs.rs`).
2. Gate per Task 3 plan step 7:
   `docker compose -f /multi-time-counter/docker-compose.yml run --rm rust sh scripts/dev-checks.sh`
   Acceptance: exit code 0 AND `ALL CHECKS PASSED`. If red: STOP and return the
   failing check output to the caller (do not improvise fixes).
3. Commit (only `src/app/tabs.rs`): `refactor(app): unify timer card list rendering`
4. Apply Step 2 exactly (`src/app/tempus_deck_app.rs`).
5. Gate again (same command, same acceptance rule).
6. Commit (only `src/app/tempus_deck_app.rs`): `refactor(app): single deferred-action drain site`
7. Final checks: `wc -l src/app/tabs.rs` ≤ 130; `wc -l src/app/tempus_deck_app.rs`
   ≤ 85; `git status` clean (never stage `logs/`); no pushes, no TODO edits.

## 6. Behavior-preservation checklist (reviewer acceptance)

- [ ] Gate green after each step (fmt / check / test / clippy -D warnings).
- [ ] All pre-existing tests still pass unchanged (no test edits in this plan).
- [ ] Running tab order: running cards first, then paused (T3-D11 text/loop order
      preserved in `render_active_cards`).
- [ ] History shows stopped only; empty texts verbatim `"No active timers."` /
      `"No stopped timers."`; selector row + heading + New-timer button stay
      outside the ScrollArea (all untouched by these steps).
- [ ] `TabAction` queue created per frame in `update`, drained after render;
      `mark_used` before push (T3-D3/D7) — untouched code.
- [ ] On `Err`: no UI display, `reload_from_db()` called; on `Ok` inside
      `AppState::apply/create_timer`: reload (T3-D5 — single site now).
- [ ] `now_unix()` still once-per-frame for readouts and per-action at drain
      (T3-D12).
- [ ] No `request_repaint*` added (T3-D13).
