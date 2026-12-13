# Simplification Plan — Wave 3 Tasks 2+3: Info Window + Visibility (Cycle B, sub-step 4.3 simplify half)

> **Caller context:** step 4.3 (simplification half) of Cycle B in
> `.kilo/plans/20261213-wave3-timer-lifecycle-ui.md`. Reviewed artifact: commit
> `9448e63` (21 files). Binding inputs:
> `.kilo/plans/20261213-wave3-tasks23-info-window.md` (structure FIXED),
> `.kilo/plans/20261213-wave3-tasks23-info-window-frontend-spec.md` (R10–R21,
> V56–V84), `.kilo/rules/`.
> **Companion document:** `.kilo/plans/20261213-wave3-tasks23-review-fix.md`
> (same 4.3 step, review half). It already authorizes **F1** (the mandatory
> `info_window.rs` 236→≤200 split) and adjudicates the implementer's 5 local
> fixes. This plan does NOT duplicate F1; it audits it, corrects its sketch,
> adds the one doc-only fix the caller requested, and records the remaining
> simplification candidates as deferred items.
> Implementer: **JUNIOR under 50% restriction** — apply only §2 (S1) and the
> §3 F1 addendum notes; §4/§5 need caller/planner decisions first.
> This step does NOT implement anything.

---

## 1. Audit results (evidence)

### 1.1 File-length audit — all 21 touched files vs the 200-line cap

Raw total lines (`(Get-Content).Count`), all at commit `9448e63` = HEAD:

| File | Lines | ≤200? |
|---|---:|---|
| `src/app/info_window.rs` | **236** | **FAIL (hard cap, spec R10)** |
| `src/app/info_window_state.rs` | **200** | PASS — exactly AT the cap, zero margin |
| `src/app/info_window_state_tests.rs` | 179 | PASS |
| `src/app/app_state.rs` | 178 | PASS |
| `src/persistence/timer_repository.rs` | 188 | PASS |
| `src/persistence/tests/timer_details_update_tests.rs` | 132 | PASS |
| `src/app/action_drain.rs` | 130 | PASS |
| `src/app/tempus_deck_app.rs` | 139 | PASS |
| `src/app/tabs.rs` | 159 | PASS |
| `src/app/info_window_derived_tests.rs` | 123 | PASS |
| `src/app/timer_card.rs` | 127 | PASS |
| `src/app/debounce_tests.rs` | 99 | PASS |
| `src/app/app_state_details_tests.rs` | 93 | PASS |
| `src/app/style.rs` | 91 | PASS |
| `src/app/debounce.rs` | 86 | PASS |
| `src/app/window_sizing_tests.rs` | 45 | PASS |
| `src/app/mod.rs` | 33 | PASS |
| `src/persistence/statements.rs` | 39 | PASS |
| `src/persistence/mod.rs` | 29 | PASS |
| `src/persistence/tests/mod.rs` | 6 | PASS |
| `src/persistence/timer_details_update.rs` | 9 | PASS |

Only violation: `info_window.rs` (236 > 200; also 216 non-blank — fails even
the blank-line-excluded reading). `dev-checks.sh` enforces fmt/check/test/
clippy only — no line-count gate — so the green gate could not catch it.
This is exactly the F1 fix already authorized by the review half; do not
double-fix. Secondary risk: `info_window_state.rs` at exactly 200 leaves no
room for additions (see §4 items D1–D2, which would free lines).

### 1.2 Rule sweep on the new code (all PASS unless stated)

- Max-lines-per-method (50): longest new body ≈ 27 (`InfoWindowView::show`
  loop); every new function well under. ✓
- Max-depth (2): `drain` for→match = 2; `show` for→if/let-else = 2;
  `render_events` for→match = 2; `synchronize_info_windows` for→refresh = 2. ✓
- No-commented-code: none found in the diff. ✓
- Max-args (≤2, receiver excluded): three NEW functions at 3 args —
  `info_window.rs::save_changes_enabled(session, timer_id, debounce)`,
  `tempus_deck_app.rs::show_info_windows(ctx, now, actions)`, and
  (pre-F1 only) `render_rate_and_cost_rows(ui, timer, now)` — the third is
  eliminated by F1. All three signatures are plan-verbatim; see §4 D3.

### 1.3 Dead code found

| Item | Status |
|---|---|
| `InfoWindows::is_open(timer_id)` + `#[allow(dead_code)]` (`info_window_state.rs:102-105`) | **Adjudicated RETAIN** by review half §2.4 (plan Step 10 fixes the surface; 9 test call sites). Closed. |
| `InfoWindowSession.open` field (`info_window_state.rs:26,52`): only ever set `true` by `open_timer`; no setter writes `false`; `close()` removes the entry | Provably always-true → `InfoWindowSession::is_open()` always true → the `if !session.is_open() { closed_ids.push; continue; }` branch in `info_window.rs:61-64` is dead. Removal = spec R12 amendment (table lists an "open flag") + contradicts plan Step 18.5 ("do not delete it") → **deferred item D1, not an implementer edit.** |
| `render_error_row`/`window_should_close`/`save_changes_enabled` helpers | All live and required by R15 single-section-boolean rule. ✓ |

### 1.4 Duplication found

1. **Test fixtures** — `at()` + `started_timer_with()` are verbatim identical
   (19 lines) in `info_window_state_tests.rs:4-20` and
   `info_window_derived_tests.rs:4-20`. This was the plan's explicit choice
   ("Each file re-declares its tiny fixtures (per-file helper precedent)",
   Step 11), and a shared `#[path]` helpers module cannot be declared without
   exceeding the 200-line cap of `info_window_state.rs`. **Accepted as-is**;
   revisit only if D1 lands (§4).
2. **Stopped-row block** — `timer_card.rs::render_timestamp` (72-78) and
   `info_window.rs::render_stopped_row` (190-198, moving into the F1 file)
   share the same 7-line `Stopped: <iso or "-">` formatting. Extraction would
   need a NEW shared module for 4 effective lines, and V57/V58/V59 verify the
   two renderers independently. **Rejected — leave the small duplication.**
3. `active ∪ stopped` chain iterated twice inside
   `action_drain.rs::synchronize_info_windows` (112-123). A single-pass
   rewrite is possible but does not shorten or clarify the function
   meaningfully and would bypass the plan-pinned `close_absent` proof point
   (§5 V65-V67). **Rejected — leave.**

---

## 2. Required now — S1: stale doc comment in `timer_card.rs` (doc-only)

The module doc still says the info window "arrives in Wave 3" although this
commit ships it (lines 8-9 of `src/app/timer_card.rs`). Per the caller's
brief this is a doc-only fix; per review half §5 it rides the **4.4 docs
pass**, not the F1 code commit. Exact replacement for the junior implementer:

1. Open `src/app/timer_card.rs`.
2. Find this exact text (module doc, lines 7-9):

   ```rust
   //! Rendering only: actions are deferred through `TabAction` and applied by
   //! `TempusDeckApp`; no repository or connection access lives here. The info
   //! window (editable name/comment) arrives in Wave 3. Hierarchy per card:
   ```

3. Replace it with exactly:

   ```rust
   //! Rendering only: actions are deferred through `TabAction` and applied by
   //! `TempusDeckApp`; no repository or connection access lives here. Name and
   //! comment editing lives only in the per-timer info window (`info_window`),
   //! never inline on the card row; History rows stay readonly otherwise.
   //! Hierarchy per card:
   ```

4. No other change in the file (127 → 128 lines, ≤200 ✓). No code, no
   behavior, no test touches.

---

## 3. Addendum notes to F1 (review half §3) — corrections the implementer needs

F1's approach (extract the readonly details + events into
`src/app/info_window_details.rs` as the `InfoDetails` param object) is
correct, keeps both files ≤200, satisfies R10 and the max-args rule, and
preserves the R14 render order. Three defects in its §3.2/§3.3 listing must
be applied as amended, or a 50%-restriction implementer will hit them:

- **A1 — superseded call site.** §3.2 sketch line
  `self.render_rate_and_cost_rows(ui, timer);` contradicts the §3.2 note
  immediately after it. Apply the note: the method signature is
  `fn render_rate_and_cost_rows(&self, ui: &mut egui::Ui)` (reads
  `let timer = self.session.timer();` inside), and the call in
  `render_readonly_details` is `self.render_rate_and_cost_rows(ui);`.
- **A2 — `&self`, not `&mut self`.** `InfoDetails` is never mutated by
  `show`, `render_readonly_details`, `render_rate_and_cost_rows`, or
  `render_events` (all reads of `session`/`now` + `ui` mutation). Declare
  them `&self` (matches prefer-private-members/minimal-mutability; clippy
  default-clean). Consequently §3.3-1 becomes
  `let details = InfoDetails::new(&*body.session, body.now); details.show(ui);`.
- **A3 — no inline path.** §3.2 sketch
  `let events: Vec<&crate::domain::TimerEvent> = ...` should use the module
  import: extend the domain use to
  `use crate::domain::{EventKind, Timer, TimerEvent, TimerState, UnixSeconds};`
  and write `let events: Vec<&TimerEvent> = self.session.pause_resume_events().collect();`
  (also drops the last fully-qualified path from the split).
- **A4 — mod.rs doc.** §3.4 updates the `mod` list; also extend the module
  doc list in `src/app/mod.rs` (lines 5-7) by naming
  `info_window_details` as the readonly-details renderer, same style as the
  existing `info_window` mention.
- **A5 — line budget.** After F1 expect `info_window.rs` ≈ 175 and
  `info_window_details.rs` ≈ 80. Re-measure both (review half §4 already
  requires this).

No behavior/layout/order/text/constant changes anywhere in F1 — the R14 body
order must remain editors → save/close → error → separator+details →
separator+events, and `render_error_row` stays in `info_window.rs` next to
the save flow (as F1 §3.3-5 pins).

---

## 4. Deferred items for the caller/planner (NOT for this cycle's implementer)

These are real simplifications but each contradicts a FIXED structural
decision or the review half's adjudications. Each needs a planner-approved
spec/plan amendment first (per the 4.1b plan header rule). Suggested as
future TODO candidates — caller decides inclusion, scope and numbering; this
step deliberately creates no TODO file:

- **D1 — drop the always-true `open` flag** of `InfoWindowSession`:
  remove the field, `InfoWindowSession::is_open()`, and the dead
  `if !session.is_open()` branch in `info_window.rs::show` (they can never
  fire: the only constructor sets `true`, nothing sets `false`, `close()`
  removes the entry). Frees ~12 lines in `info_window_state.rs` (restores
  headroom under the 200 cap). Contradicts spec R12 table ("open flag") and
  plan Step 18.5 → amendment required. V72/V78 wording unaffected.
- **D2 — dedupe the two info_window test fixture blocks** (§1.4-1) via one
  `#[cfg(test)] #[path = "info_window_test_helpers.rs"] mod test_helpers;`
  declared from `info_window_state.rs`, mirroring the
  `app_state_test_helpers.rs` precedent. Blocked until D1 frees the lines;
  do not do the reverse order.
- **D3 — max-args alignment on two 3-arg new functions**:
  `save_changes_enabled(session, timer_id, debounce)` → 1 arg
  `save_changes_enabled(body: &InfoWindowBody)`; and
  `show_info_windows(ctx, now, actions)` → a per-frame param struct or keep
  (egui frame trio). Both signatures are plan-verbatim (Steps 14e/16c) →
  planner call; low risk, purely mechanical.
- **D4 (recorded, recommended against)** — shared `Stopped:` row formatting
  helper across card and info window (§1.4-2), single-pass
  `synchronize_info_windows` (§1.4-3), and removing
  `window_should_close`/inline the `||` (violates the single-section-boolean
  rule). All rejected; listed so the record shows they were considered.

---

## 5. Explicitly NOT required

- No behavioral, persistence, layout, ordering, debounce, sizing-constant,
  or test-logic change anywhere in this plan. §2 is doc-only; §3 amends an
  already-authorized pure move.
- No edits to `action_drain.rs`, `app_state.rs`, `debounce*.rs`,
  `tabs.rs`, `tempus_deck_app.rs`, `style.rs`, `window_sizing_tests.rs`, or
  any `src/persistence/*` file: all clean under this audit (small bodies,
  plan-verbatim, all ≤200).
- No re-litigation of review half §2 (the five adjudicated local fixes stand,
  including `#[allow(dead_code)]` retention).
- No `info_window_state.rs` code edit this cycle (its only findings are the
  deferred D1/D2 and the zero-margin note).
- No new TODO file, no docs body edits beyond §2/A4 (4.4 owns docs), no
  push, no Tasks 4-5 scope.

## 6. Execution mapping (for the caller)

| Item | Where executed | Commit |
|---|---|---|
| F1 split + notes A1-A5 | 4.4 code fix step | `refactor(app): split info-window renderer to meet the file-size rule` (review half §6) |
| S1 doc fix (§2) | 4.4 docs pass | with the §7 docs commit or a `docs(app):` follow-up — caller picks |
| D1-D3 | future cycle after planner amendment | not in this cycle |

Verification for S1: text-only; `cargo fmt --check` unaffected; no gate run
required for the doc line itself, but the 4.4 container gate run (review
half §4) covers the tree.
