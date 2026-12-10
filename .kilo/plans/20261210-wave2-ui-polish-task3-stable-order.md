# Implementation Plan — Wave 2 Follow-up Task 3: Stable running-list order (D-D)

> Source TODO: `.agent/todos/20261210/20261210-todo-1-wave2-ui-polish.md` → section
> `### Task 3: Stable running-list order (newest first, no reordering on state change)`.
> Global plan: `.kilo/plans/20261210-wave2-ui-polish.md` (decision D-D).
> Binding front-end spec: `.kilo/plans/20261209-wave2-app-shell-tabs-frontend-spec.md`
> → revision section `## R3. Task 3 — single stable Running list, newest first (D-D)`.
> Target implementer: JUNIOR developer under 50% restriction. Follow steps in
> order. Change ONLY the files listed in §4. If anything is ambiguous or outside
> this plan, STOP and return the question to the caller. Never guess.

## 1. Task 3 requirement (verbatim scope)

- The Running tab shows ONE list containing running AND paused timers, ordered
  newest first (last created at top, creation id descending).
- Pausing/resuming a timer must NOT move its card: the card stays in position;
  only its state (readout frozen/active, buttons) changes. Stopping removes it
  from the list (to History) as today.
- Replace the current two-group (running group then paused group) rendering with
  this single stable list.

## 2. Fixed decisions and carry-forward constraints (binding; never re-decide)

1. **Style access**: any `style` reference stays `super::style` (tabs.rs already
   does not need it — do NOT add a `use super::style;` either). Never add a
   same-name re-export (`pub use style;` is prohibited).
2. **`render_cards` helper stays compatible**: keep the param-struct
   `TimerCard { stored_timer, now, debounce, actions }` construction and the
   trailing `ui.add_space(style::CARD_SPACING)` inside `TimerCard::show`
   (timer_card.rs is NOT modified by Task 3). The empty-state early-return stays
   OUTSIDE the card list (inside `render_active_cards`, before `render_cards`).
   The merged single slice removes the old between-groups trailing-space
   boundary once — sanctioned by this plan and spec R3.2 only.
3. **Card visual metrics FROZEN**: heading name + separator, 32 px elapsed,
   8 px section gaps, 12 px card gap. Task 3 must NOT touch `timer_card.rs` or
   `style.rs` (Task 5 derives window sizing from these metrics).
4. **Q1 stays OPEN**: do NOT change repaint semantics, `TICK_INTERVAL_MS`,
   `has_running_timers` gating, or the `TabAction` drain order. If any change
   would touch them, STOP and escalate to the caller instead.
5. **Persistence untouched**: `src/persistence/**` is out of scope. SQL keeps
   `ORDER BY id` ascending; the id-descending order is built in the app layer
   (`app_state.rs`) only.
6. **`tempus_deck_app.rs` untouched**: drain order, defensive reload, repaint
   gating all stay exactly as at HEAD `524d007`.

## 3. Current-state facts (verified at HEAD `524d007`, branch `feat/wave2-ui-polish`)

- `src/app/app_state.rs` (110 lines): fields `running_timers`, `paused_timers`,
  `stopped_timers` (`Vec<StoredTimer>`); `reload_from_db()` (lines 43–48) fills
  them from `repository.list_by_state(...)` (SQL `ORDER BY id` ascending);
  accessors `running_timers()/paused_timers()/stopped_timers()`; `has_running_timers()`
  (line 72) reads ONLY `running_timers`; `create_timer` and `apply` both end
  with `self.reload_from_db()?`; two `#[cfg(test)] #[path = ...]` test mods at
  the bottom.
- `src/app/app_state_tests.rs` (188 lines): near the 200-line cap; has its own
  helpers `start_request()`, `in_memory_repository()`, `sources(repository)`.
- `src/app/app_state_ticking_tests.rs` (74 lines): separate `#[path]` test file,
  duplicates the two repo/source helpers (established precedent).
- `src/app/tabs.rs` (127 lines): `render_running_tab` (lines 70–76) →
  `render_active_cards` (lines 87–94) renders TWO groups:
  `render_cards(scroll_ui, self.app_state.running_timers())` then
  `render_cards(scroll_ui, self.app_state.paused_timers())`; empty-state
  predicate `has_active_timers()` (lines 108–110). `render_history_tab` uses
  `stopped_timers()`. `render_cards` (lines 96–106) takes `&mut self, scroll_ui,
  stored_timers: &'a [StoredTimer]` and constructs `TimerCard` param-structs.
- `src/persistence/stored_timer.rs`: `StoredTimer` is `#[derive(Debug, Clone,
  PartialEq)]` with `pub fn id(&self) -> i64` and `pub fn timer(&self) -> &Timer`.
  Row ids are SQLite `INTEGER PRIMARY KEY` rowids → unique and monotonically
  increasing per creation.
- `src/app/style.rs`: `CARD_SPACING = 12.0`, `CARD_SECTION_SPACING = 8.0` (frozen).
- `src/app/tempus_deck_app.rs` (95 lines): drains `TabAction`s after render;
  repaint gated by `self.app_state.has_running_timers()` (line 91).
- Git: on branch `feat/wave2-ui-polish`; working tree has an UNSTAGED
  modification of `.kilo/plans/20261209-wave2-app-shell-tabs-frontend-spec.md`
  (spec revision — belongs to Task 6's cycle; do NOT stage) and UNTRACKED
  `.playwright-mcp/` (never stage; it is not gitignored — flag this in the step
  report, do not edit `.gitignore`).
- Host has NO Rust/Cargo: all cargo runs in the Alpine VM Docker container via
  the `alpine-vm` MCP (`vm_status` first; one command per call; exit code is
  authoritative; cargo stderr may be missing from captured output).

## 4. Design decisions pinned for Task 3 (D3-1 … D3-6)

- **D3-1 (merged list field)**: add ONE new owned field to `AppState`:
  `active_timers_newest_first: Vec<StoredTimer>` (exact name per spec R3.1).
  Keep the three existing Vecs and all existing accessors unchanged —
  `has_running_timers` still reads `running_timers`, History still reads
  `stopped_timers`, and all existing tests stay valid.
- **D3-2 (single merge/sort site)**: `reload_from_db()` keeps its three
  repository reads, then builds the merged vector by extending from
  `running_timers` + `paused_timers` clones and sorting by `StoredTimer::id()`
  DESCENDING: `active.sort_by(|a, b| b.id().cmp(&a.id()));`. Ids are unique
  (SQLite rowid), so the comparison is total; `sort_by` (stable) is pinned
  deliberately over `sort_unstable_by_key` for determinism-by-convention. The
  merge/sort runs ONLY inside `reload_from_db` (boot, create/apply reloads,
  defensive error reloads) — never per frame, never in `tabs.rs`.
- **D3-3 (new accessor)**: `pub fn active_timers_newest_first(&self) ->
  &[StoredTimer]` placed directly below the `paused_timers` accessor. Ordering
  derives solely from persisted creation id, never from state or timestamps.
  **Stability reasoning (encode in the module doc comment)**: a pause/resume
  does not change a timer's id, so the id-descending rebuild after the reload
  reproduces the exact previous sequence (no card moves); a newly created timer
  gets the highest rowid and therefore appears first; a stopped timer leaves
  both source Vecs, so it disappears from the merge and lands in History.
- **D3-4 (renderer)**: `render_active_cards` renders ONE list via one
  `render_cards` call over `self.app_state.active_timers_newest_first()`; the
  `has_active_timers` helper is DELETED (its only caller was the two-group
  path); the empty-state check becomes a direct `is_empty()` on the merged
  accessor, single-section boolean (rule compliant), text stays exactly
  `"No active timers."`.
- **D3-5 (tests split)**: `app_state_tests.rs` is at 188 lines; adding ~5 tests
  (~90 lines) would break the 200-line rule. Sanctioned `#[path]` split
  (precedent: `app_state_ticking_tests.rs`): create NEW file
  `src/app/app_state_ordering_tests.rs` and wire it from `app_state.rs` as
  `#[cfg(test)] #[path = "app_state_ordering_tests.rs"] mod ordering_tests;`.
  The new file duplicates the two small helpers (`in_memory_repository`,
  `sources`) exactly as `app_state_ticking_tests.rs` does. `app_state_tests.rs`
  is NOT modified.
- **D3-6 (borrow discipline in tabs.rs)**: pass the accessor call directly as
  the `render_cards` argument (`self.render_cards(scroll_ui,
  self.app_state.active_timers_newest_first());`) — the same two-phase-borrow
  shape the current line 92 already uses. Do NOT bind the slice to a local
  `let` first (that would hold the shared borrow across the `&mut self` call
  and fail with E0502).

## 5. Steps (execute in order)

### Step 1 — Git pre-check (host, read-only)

1. Run `git branch --show-current`. Expected: `feat/wave2-ui-polish`. If NOT on
   this branch: STOP and return the actual branch name to the caller. Do NOT
   create or switch branches (branch setup was Step 2 of the global plan).
2. Run `git status`. Expected unstaged entries at most:
   `.kilo/plans/20261209-wave2-app-shell-tabs-frontend-spec.md` (modified) and
   untracked `.playwright-mcp/`. Both stay untouched and unstaged throughout
   Task 3 (gitignore compliance: never stage them; also note in the final
   report that `.playwright-mcp/` is untracked and not gitignored).

### Step 2 — Edit `src/app/app_state.rs`

Change ONLY what is listed. Exact edits:

1. **Module doc comment** (lines 1–4): extend the existing doc block with one
   sentence (self-documenting, no comment bloat): the state additionally keeps
   `active_timers_newest_first`, a merged running ∪ paused view ordered by
   creation id descending, rebuilt only inside `reload_from_db` so a
   pause/resume reload can never reorder an active card.
2. **Struct fields**: after `stopped_timers: Vec<StoredTimer>,` add
   `active_timers_newest_first: Vec<StoredTimer>,`.
3. **Constructor `new`**: after `stopped_timers: Vec::new(),` add
   `active_timers_newest_first: Vec::new(),`.
4. **`reload_from_db`** — final body exactly:

   ```rust
   pub(crate) fn reload_from_db(&mut self) -> Result<(), StorageError> {
       self.running_timers = self.repository.list_by_state(TimerState::Running)?;
       self.paused_timers = self.repository.list_by_state(TimerState::Paused)?;
       self.stopped_timers = self.repository.list_by_state(TimerState::Stopped)?;
       self.active_timers_newest_first = self.running_timers.clone();
       self.active_timers_newest_first.extend(self.paused_timers.iter().cloned());
       self.active_timers_newest_first.sort_by(|a, b| b.id().cmp(&a.id()));
       Ok(())
   }
   ```

5. **Accessor**: directly below the `paused_timers` accessor add:

   ```rust
   /// Merged running ∪ paused view, creation id descending (newest first).
   /// Rebuilt only in `reload_from_db`; order depends solely on the persisted
   /// creation id, so pause/resume keeps every card in place, a new timer
   /// appears first and a stopped timer disappears.
   pub fn active_timers_newest_first(&self) -> &[StoredTimer] {
       &self.active_timers_newest_first
   }
   ```

6. **Test module wiring**: after the `ticking_tests` block add:

   ```rust
   #[cfg(test)]
   #[path = "app_state_ordering_tests.rs"]
   mod ordering_tests;
   ```

7. Do NOT touch: `create_timer`, `apply`, `has_running_timers`, the three
   existing accessors, `AppStateSources`, imports.

### Step 3 — Edit `src/app/tabs.rs`

1. **`render_active_cards`** — replace the body exactly:

   ```rust
   fn render_active_cards(&mut self, scroll_ui: &mut egui::Ui) {
       if self.app_state.active_timers_newest_first().is_empty() {
           scroll_ui.label("No active timers.");
           return;
       }
       self.render_cards(scroll_ui, self.app_state.active_timers_newest_first());
   }
   ```

   (Single-section boolean condition; empty-state early-return before the card
   list; one list, no groups.)

2. **Delete the `has_active_timers` helper** (lines 108–110) entirely — it has
   no remaining caller. Do not leave it commented out (no-commented-code rule).
3. Do NOT touch: `Tab`, `TabAction`, `TabView`, `show`, `show_selector_row`,
   `render_running_tab`, `show_new_timer_button`, `render_cards`,
   `render_history_tab`, `render_settings_tab`, imports, ScrollArea boundaries
   (selector row → separator → heading → New timer button → ScrollArea wrap of
   the card list only).

### Step 4 — Create `src/app/app_state_ordering_tests.rs`

Egui-free, in-memory SQLite, same patterns as the existing `#[path]` test
files. File skeleton (helpers duplicated verbatim from
`app_state_ticking_tests.rs`; module doc line: "`AppState` merged-list ordering
tests (separate file: `app_state_tests.rs` is at its 200-line limit; compiled
via `#[path]`);"):

```rust
use rusqlite::Connection;

use super::*;
use crate::domain::TimerAction;
use crate::persistence::TimerTransition;

fn in_memory_repository() -> TimerRepository { /* same body as ticking tests */ }
fn sources(repository: TimerRepository) -> AppStateSources { /* same body */ }

fn active_ids(state: &AppState) -> Vec<i64> {
    state
        .active_timers_newest_first()
        .iter()
        .map(|stored_timer| stored_timer.id())
        .collect()
}

fn pause(state: &mut AppState, timer_id: i64, at: UnixSeconds::new(...)) { ... }
```

Note: implement `pause`/`resume`/`stop` as tiny local wrappers around
`state.apply(TimerTransition { timer_id, action, at })` to keep each test short
(they take `&mut AppState`, the id, and a `UnixSeconds`); or inline the `apply`
calls if the wrappers would add boilerplate — either is acceptable, keep every
method under 50 lines and depth ≤ 2. Timestamps use the existing style,
e.g. `UnixSeconds::new(1_700_000_000)` and forward steps of 10–100 s.

Required tests (exact names; ids are creation rowids, monotonically increasing):

1. `active_list_is_newest_first_with_paused_timer_in_place` — create three
   timers A, B, C (three `create_timer` calls at t, t+10, t+20); capture ids as
   `a_id, b_id, c_id` (c_id is the highest). Pause B. Assert
   `active_ids == vec![c_id, b_id, a_id]` (B present, between C and A —
   position unchanged by its paused state).
2. `active_list_order_is_unchanged_after_resume` — continue: resume B. Assert
   `active_ids` is still `vec![c_id, b_id, a_id]`.
3. `active_list_drops_a_stopped_timer` — continue: stop B. Assert
   `active_ids == vec![c_id, a_id]` and `state.paused_timers().is_empty()` and
   `state.stopped_timers().len() == 1`.
4. `newly_created_timer_appears_first` — fresh state; create A, B; then create
   C. Assert `active_ids == vec![c_id, b_id, a_id]` (newest at top).
5. `active_list_is_empty_without_active_timers` — fresh state; assert
   `state.active_timers_newest_first().is_empty()`. Then stop the single
   created timer and assert the merged list is empty again while
   `state.stopped_timers().len() == 1`.

Keep the whole file ≤ 200 lines (target ~110). rustfmt-clean.

### Step 5 — Host line-count watch (before the gate)

Run `Get-Content` line counts (or equivalent read tool) on the three files:

- `src/app/app_state.rs` — expected ~125 lines (was 110). Cap 200.
- `src/app/tabs.rs` — expected ~122 lines (was 127). Cap 200.
- `src/app/app_state_ordering_tests.rs` — expected ~110 lines. Cap 200.

If ANY file exceeds 200 lines: STOP, report the counts to the caller, and wait
for a sanctioned split decision. Do NOT split on your own initiative.

### Step 6 — Container gate (alpine-vm MCP, ONE command per call)

1. Call `alpine-vm_vm_status`. If the VM is not running/SSH-reachable: report
   and stop (caller decides).
2. Run the gate exactly:

   ```
   docker compose -f /multi-time-counter/docker-compose.yml run --rm rust sh scripts/dev-checks.sh
   ```

   Fixed order inside the script: `cargo fmt --check`, `cargo check --locked`,
   `cargo test --locked`, `cargo clippy --locked -- -D warnings`.
3. Success criterion: exitCode 0 AND `ALL CHECKS PASSED` in the combined output
   (144 tests baseline + 5 new = expect 149 passing; any red test → fix per §6
   or return to caller). cargo stderr may be missing from captured output —
   the exit code is authoritative; logs land under `logs/checks/` (gitignored,
   never staged).
4. On failure: read the failing check from the output, fix ONLY the listed
   files, re-run the gate. Max 2 fix cycles, then escalate to the caller.

### Step 7 — Commit (host; gitignore compliance)

1. Run `git status`. Stage ONLY the three Task 3 files, by name:

   ```
   git add src/app/app_state.rs
   git add src/app/tabs.rs
   git add src/app/app_state_ordering_tests.rs
   ```

2. Verify staged/unstaged: the spec-revision modification and `.playwright-mcp/`
   must remain unstaged; `logs/`, `target/` must not appear (gitignored).
   Run `git status` again to confirm nothing `.gitignore`-matching is staged.
3. Commit exactly once:

   ```
   git commit -m "feat(app): single stable running list, newest first"
   ```

4. Do NOT push (push is restricted to global Step 5). Do NOT mark the TODO
   Task 3 `[DONE]` (that is step 4.6, a later caller step).

### Step 8 — Report back to caller

Summarize: files changed (3), test count delta (+5), gate result
(exitCode 0, `ALL CHECKS PASSED`), commit hash, and explicitly what was NOT
done (no persistence change, no timer_card/style change, no repaint/drain
change, no History change, TODO not marked done, no push).

## 6. Failure / escalation rules

- Wrong branch → STOP (§5 Step 1).
- Any file > 200 lines after edits → STOP (§5 Step 5).
- Gate red after 2 fix cycles → escalate.
- Anything touching repaint semantics, drain order, `timer_card.rs`, `style.rs`,
  `src/persistence/**`, or the History tab is OUT OF SCOPE — if the fix seems to
  require it, STOP and ask the caller (Q1 stays open by design).

## 7. Acceptance criteria → plan coverage map

| TODO/spec R3 requirement | Covered by |
|---|---|
| ONE list, running + paused, newest first (id desc) | §4 D3-1/D3-2, Step 2.4–2.5, Step 3.1, test 1 & 4 |
| Pause/resume never moves a card | §4 D3-3 reasoning, tests 1 & 2 |
| Stop removes to History as today | test 3; untouched drain/repaint (§2.4, §2.6) |
| Two-group rendering replaced | Step 3.1–3.2 (helper deleted) |
| Empty state `"No active timers."` preserved | Step 3.1, test 5 |
| `has_running_timers` semantics unchanged | Step 2.7 (field untouched; still reads `running_timers`) |
| History order and rendering untouched | §2.5/§2.6, Step 3.3 |
| Persistence SQL untouched (ORDER BY id stays) | §2.5 |
| Card metrics frozen / style access rule | §2.1–§2.3 |
| 200-line rule respected | §4 D3-5, §5 Step 5 |
| Gate before commit | §5 Steps 6–7 |

## 8. Out of scope (explicit — do NOT touch)

- Task 4 history dates (`timer_card.rs` timestamp rendering).
- Task 5 window sizing (`main.rs`, `tempus_deck_app.rs`, `window_sizing.rs`).
- Task 6 docs/spec-report artifacts.
- Q1 stale-frame semantics (open; escalate instead of fixing).
- Any card metric or `style.rs` constant.
- `src/persistence/**` (statements.rs `ORDER BY id`, repository, schema).
- `docs/**`, `.agent/**` content files, `.gitignore`.
- TODO file edits and git push.
