# Adherence Report — Wave 3 Tasks 2+3: Info Window + Data Visibility (Cycle B, sub-step 4.5b)

> **Caller context:** step 4.5b of Cycle B in
> `.kilo/plans/20261213-wave3-timer-lifecycle-ui.md`. Binding inputs:
> implementation plan `.kilo/plans/20261213-wave3-tasks23-info-window.md`
> (19 steps, spec R10–R21 / V56–V84), 4.5a verification report
> `.kilo/plans/20261213-wave3-tasks23-frontend-verification.md` (FAIL verdict,
> FE-01..FE-04), review-fix plan `20261213-wave3-tasks23-review-fix.md`
> (F1 + 5 adjudicated local fixes), simplify plan
> `20261213-wave3-tasks23-simplify.md` (F1 addendum A1–A5, S1, D1–D3).
> TODO source: `.agent/todos/20261209/20261209-todo-5-wave3-timer-lifecycle-ui.md`,
> **Tasks 2 and 3 only**. Branch: `feat/wave3-timer-lifecycle-ui`.
> This step does NOT implement fixes.

---

## 1. Verdict

**ACCEPT — implementation plan adherence confirmed across all four commits; all
four 4.5a FAIL findings (FE-01..FE-04) are resolved by `b93b04b`; boundary rules
compliant.**

- No unsanctioned structural, behavioral, or scope deviation was found in the
  reviewed range (`e8bd88e..HEAD`, 4 commits).
- One minor, non-blocking docs follow-up remains (§6, item 1): the new
  `#[path]` lifecycle-test file is missing from the structure map. It does not
  affect Tasks 2+3 code acceptance.
- The 15 PENDING-OPERATOR items from 4.5a are correctly Windows-GUI-only
  checks; deferral to wave-end operator validation is accepted (§5).

---

## 2. Evidence reviewed

- Full commit set `e8bd88e..HEAD`: `9448e63` (implementation, 21 files),
  `fe9b5bb` (F1 split + timer-card doc), `599b8ef` (docs),
  `b93b04b` (FE-01..FE-04 fixes, 6 files). Full `git show` per commit.
- Current source of every touched file, read line-by-line:
  `action_drain.rs`, `app_state.rs`, `app_state_details_tests.rs`,
  `debounce.rs`, `debounce_tests.rs`, `info_window.rs`,
  `info_window_derived_tests.rs`, `info_window_details.rs`,
  `info_window_lifecycle_tests.rs`, `info_window_state.rs`,
  `info_window_state_tests.rs`, `mod.rs`, `style.rs`, `tabs.rs`,
  `tempus_deck_app.rs`, `timer_card.rs`, `window_sizing_tests.rs`,
  `persistence/mod.rs`, `persistence/statements.rs`,
  `persistence/timer_details_update.rs`, `persistence/timer_repository.rs`,
  `persistence/tests/mod.rs`, `persistence/tests/timer_details_update_tests.rs`.
- Scope diff `e8bd88e..HEAD --name-status`: only the sanctioned files + the
  three docs files. `git diff --stat` over protected paths
  (`Cargo.toml`, `Cargo.lock`, `src/domain`, `src/persistence/schema.rs`,
  `src/persistence/settings_repository.rs`,
  `src/persistence/checkpoint_repository.rs`, `scripts/dev-checks.sh`) is
  **empty**.
- Fresh Alpine VM status: `running | sshReachable: true`.
- Fresh prescribed container gate (this step, `19:18:32Z`): exit **0**,
  `fmt-check`/`check`/`test`/`clippy` all PASS, `ALL CHECKS PASSED`,
  **211 passed, 0 failed** (204 pre-fix + 7 new from `b93b04b` = 211 ✓).
  Log: `logs/checks/dev-checks-20261213T191832Z.log`.
- Fresh `wc -l` over all `src/**.rs` (via VM): every file ≤200 lines; largest
  new file `info_window_state.rs` at 199; `timer_details_update_tests.rs`
  at 196; `info_window.rs` 175; `info_window_details.rs` 94;
  `info_window_lifecycle_tests.rs` 76.
- Static greps: `show_viewport` in `src/` → none;
  `request_repaint_after` in `src/` → exactly one call site
  (`tempus_deck_app.rs:136`, running-only, post-drain);
  `now_unix()` in `src/` → definition (`clock.rs`), one display read per frame
  (`tempus_deck_app.rs:111`), and the two drain-time reads only
  (`action_drain.rs:49` Create, `:63` Apply); `egui` in
  `info_window_state.rs` → doc comments only (module is egui-free).

---

## 3. Per-commit adherence

### 3.1 `9448e63` — `feat(app): add per-timer info window with name/comment editing`

- **File scope:** exactly the 21 files listed in plan Step 19. No extras.
- **Step 1 (style.rs):** the four info constants present verbatim
  (`INFO_WINDOW_DEFAULT_WIDTH` 420, `INFO_WINDOW_DEFAULT_HEIGHT` 300,
  `INFO_WINDOW_SECTION_SPACING` 8, `INFO_COMMENT_ROWS` 4 `usize`) after
  `MIN_WINDOW_HEIGHT`; `CARD_HEIGHT_ESTIMATE` = 208.0 with the R19 amendment
  doc comment; module doc extended. No other constant/color/font added. ✓
- **Step 2 (window_sizing_tests.rs):** all eight expectations exactly as
  tabled (392, 612, 832/1272, 22172; floor/cap/tiny unchanged); `window_sizing.rs`
  formula untouched. ✓
- **Steps 3–6 (persistence):** `TimerDetailsUpdate` DTO verbatim; `mod.rs`
  declaration + single re-export; `UPDATE_TIMER_DETAILS_SQL` verbatim after
  `UPDATE_TIMER_STATE_SQL`; transactional `update_details` verbatim
  (load → `rename`/`set_comment` only → name/comment columns → commit; no
  event row, no lifecycle field); six repository tests incl. the
  unknown-id `MissingRow` match and the domain-equality proof. Test mod order
  matches the pinned alphabetical order. ✓
- **Step 7 (debounce):** `DebounceAction { Transition(TimerAction), OpenInfo,
  SaveDetails }` verbatim; map re-keyed `(i64, DebounceAction)`;
  `allow`/`mark_used` signatures changed; creation gate untouched;
  `with_now_fn` keeps `#[cfg(test)]`; tests moved to `#[path]`
  `debounce_tests.rs` with the 4 new boundary/independence tests
  (299/300 ms for OpenInfo and SaveDetails; Transition↔Open↔Save
  independence; Save does not block Open). Domain `TimerAction` unchanged. ✓
- **Step 8 (tabs.rs):** `OpenInfo { timer_id }` and
  `SaveTimerDetails { update: TimerDetailsUpdate }` variants with the plan's
  doc comments; nothing else changed in `tabs.rs`. ✓
- **Step 9 (timer_card.rs):** exact per-state button order
  (Running `Pause/Stop/Info`, Paused `Resume/Stop/Info`, Stopped `Info`);
  lifecycle gates wrapped in `DebounceAction::Transition(...)`; Info button
  allow → `add_enabled` → mark → queue; no inline state/persistence work;
  no constructor args added. ✓
- **Step 10 (info_window_state.rs):** full public surface matches the plan
  (BTreeMap sessions; `open`/private `open_timer` idempotent with
  `unwrap_or("")` drafts; `close` discard; `refresh_snapshot` never touches
  drafts/error; `close_absent`; `reconcile_saved_drafts`;
  `record_save_error`; `is_open`; `session_mut`; `open_session_ids`;
  `InfoWindowSession` accessors incl. the split dirty helpers;
  `pause_resume_events` filter; free `counted_cost`). Eg
  free — no egui/clock/SQL/repository import. ✓
- **Step 11 (state + derived tests):** all 11 session tests and all 7 derived
  tests present with the plan's names and assertions (blank drafts,
  idempotence, multiplicity, close discard, snapshot replace/preserve,
  reconciliation, absence, error record/ignore; ordered pause/resume filter,
  empty filter, cost None/zero/follows-now/paused+stopped frozen/error
  propagation). Both `#[path]` declarations present. ✓
- **Step 12–13 (app_state.rs + details tests):** `stored_timer_by_id`
  (active ∪ stopped, in-memory, no DB) and `update_details` (delegate +
  reload once on success, early return on error) verbatim; module doc
  updated; `#[path] details_tests` declared; 4 tests match the plan. ✓
- **Step 14 (info_window.rs, pre-F1):** R14 body order, stable
  `("timer_info", id)` identity, `.collapsible(false)/.resizable(true)/
  .vscroll(true)/.default_size(R19)`, `InfoWindowView`/`InfoWindowBody`
  param objects, `close_requested` close semantics, `save_changes_enabled`
  compound predicate, error row with `error_fg_color`, money precision
  constant. ✓ (see 3.2 for the F1 split)
- **Step 15 (action_drain.rs):** exhaustive drain match; Create/Apply each
  read one drain-time `now_unix()`; OpenInfo silent unknown-id no-op;
  Save details failure records the full error text and reloads defensively
  once; `synchronize_info_windows` syncs snapshots + `close_absent`. ✓
- **Step 16 (tempus_deck_app.rs):** `InfoWindows` owned; `drain_actions`
  delegates to `ActionDrain`; `show_info_windows` renders with the frame's
  `now`; `update` order fixed cards → windows → drain → single running-only
  repaint; first-frame fit hook untouched. ✓
- **Step 17 (app/mod.rs):** private declarations in the pinned alphabetical
  order; no `pub use` of the new modules; module doc list extended. ✓
- **Steps 0/18/19:** gate was run before commit; commit message matches the
  plan; no push (history stays local on the wave branch). ✓
- **Sanctioned local fixes (review-fix §2):** the 5 implementer local
  corrections (precomputed drafts before `or_insert_with`; `let mut view`;
  reborrow adjustments; `#[allow(dead_code)]` on `is_open`; alphabetical
  `timer_details_update` placement) were all adjudicated **Acceptable** by
  the 4.3 review plan; two of them are since superseded (the allow attribute
  removed in `b93b04b` per FE-02; the reborrow style remains). None of the
  five is a structural deviation. ✓

### 3.2 `fe9b5bb` — `refactor(app): split info window details renderer, refresh timer card doc`

Sanctioned deviation (F1): `info_window.rs` was 236 lines (>200 hard cap,
spec R10), which the green gate cannot catch. The review-fix plan §3
authorized the split; the simplify plan §3 amended it (A1–A5).

- New private `src/app/info_window_details.rs` with the `InfoDetails`
  param object (`pub(super)`, `&self` methods per A2, module-import
  `TimerEvent` per A3); `MONEY_DECIMAL_PLACES` moved with it; body order
  preserved verbatim (editors → save/close → error → separator+details →
  separator+events). ✓
- `info_window.rs` keeps `render_body` delegating last; all other functions
  untouched; imports trimmed. Result 175 lines ≤200. ✓
- `mod.rs` declares `info_window_details` alphabetically and extends the doc
  list (A4). ✓
- `timer_card.rs` doc refresh implements S1 (stale "arrives in Wave 3"
  wording replaced with the info-window edit-route wording). Note: the
  simplify plan mapped S1 to "the §7 docs commit or a docs(app) follow-up —
  caller picks"; it landed inside this refactor commit. Placement-only
  difference within sanctioned latitude — **accepted**. ✓

### 3.3 `599b8ef` — `docs(wave3): document info window and details editing`

Docs commit covering plan §7 touchpoints: `.agent/project-structure.md`
(new app/ + persistence/ entries, refreshed one-liners), 
`.agent/project-info/architecture.md` (Module Map, data-flow Save path,
`DebounceAction` working notes), `docs/egui-ui-conventions.md`
(§4 Info button/Historical edit route, §5 gate keys, §7 drain/snapshot
sync, §8 test placement, §11 constants, info-window pattern section).
Docs-only; no code. Matches §7. ✓

### 3.4 `b93b04b` — `fix(app): correct info window close polarity and sync perf; add lifecycle persistence tests`

Sanctioned deviation: the 4.5a (4.5a report) FAIL findings, fixed with only
6 files. Verified fix-by-fix:

- **FE-01 (close polarity) — RESOLVED.** `show_window` now returns
  `!titlebar_open` (`info_window.rs:97`); the flag variable is renamed
  `titlebar_open` and the doc comment states the contract. Truth table
  verified: normal open → `titlebar_open` stays `true` → returns `false` →
  session kept; titlebar close → returns `true` → removed; Close button →
  `close_requested` → removed; drafts/error discarded only on real close or
  genuine absence. This restores V56 and unblocks V66/V67's runtime halves.
  ✓
- **FE-02 (bulk clone) — RESOLVED.** `synchronize_info_windows` collects the
  active ∪ stopped list once, clones `stored_timer.timer()` only when
  `self.info_windows.is_open(id)` (`action_drain.rs:119–124`);
  `close_absent` still receives the complete id set; `is_open` gained its
  production use and the `#[allow(dead_code)]` was removed
  (`info_window_state.rs:102`). Ordinary frames still perform no DB work and
  no clone of non-open timers (V72/V81). ✓
- **FE-03 (lifecycle sync tests) — RESOLVED.** New
  `src/app/info_window_lifecycle_tests.rs` (76 lines), declared as a nested
  `#[path]` child `lifecycle_tests` from `info_window_state_tests.rs`
  (`info_window_state_tests.rs:4–6`). Eg free: it reaches the private
  `open_timer` through `super::super::{InfoWindows, Timer, UnixSeconds}` and
  reuses `at`/`started_timer_with`. Three tests (pause, resume, stop) each
  make both drafts dirty + record an error, refresh with a real transitioned
  snapshot, and assert continued session presence, the new
  state/`stopped_at`/event-kind sequence, and byte-for-byte draft/error
  preservation. Matches the 4.5a FE-03 fix steps 1–3. ✓
- **FE-04 (persistence matrix) — RESOLVED.**
  `timer_details_update_tests.rs` (196 lines): blank/whitespace
  normalization + ISO `display_name()` fallback now exercised in
  Running, Paused, AND Stopped (extracted `assert_blank_normalization`
  helper); two new comprehensive domain-equality tests —
  `update_details_preserves_multicycle_events_while_paused` (Started/Paused/
  Resumed/Paused + full `Timer` `PartialEq`) and
  `update_details_preserves_rate_and_multicycle_events_while_stopped`
  (rate-bearing 25.5, two cycles, stopped; full equality + rate +
  6-event kind sequence). Unknown-id and reload-persistence tests retained.
  Matches the 4.5a FE-04 fix steps 1–3. ✓
- No other change in the commit: 6 files, all directly serving FE-01..FE-04.
  Test delta 204 → 211 (+7: 3 lifecycle + 2 paused/stopped normalization +
  2 multicycle preservation). ✓

---

## 4. Boundary rules / Working Notes compliance

| Working note / rule | Status | Evidence |
|---|---|---|
| No per-frame DB reads | ✓ | Rendering path (`tabs.rs`, `timer_card.rs`, `info_window.rs`, `info_window_details.rs`) holds no AppState mutation, repository, or SQL access; `drain_open_info` uses the in-memory `stored_timer_by_id`; repository I/O only at boot/Create/Apply/Save/defensive reload. |
| Single repaint site | ✓ | Exactly one `request_repaint_after` (`tempus_deck_app.rs:136`), post-drain, running-only at 250 ms; no new periodic repaint for paused/stopped sessions; Q1 untouched. |
| Debounce pattern | ✓ | `DebounceAction` app-level keys `(i64, DebounceAction)` at 300 ms; lifecycle wrapped in `Transition`; OpenInfo/SaveDetails independent; creation gate separate; domain `TimerAction`/transition table/persistence transitions untouched. |
| Domain egui-free | ✓ | `src/domain` untouched in the whole range; `info_window_state.rs`, `app_state.rs`, `action_drain.rs` contain no egui import. |
| Style constants only | ✓ | `style.rs` gained exactly the four R19 info metrics + the amended `CARD_HEIGHT_ESTIMATE` 208; the sole additional formatting constant is private `MONEY_DECIMAL_PLACES` in `info_window_details.rs` (sanctioned non-style formatting constant). No color/font/icon constants added. |
| Max 200 lines per source file | ✓ | Fresh `wc -l` over all `src/**.rs`: max 199 (`info_window_state.rs`). |
| Single-section boolean rule | ✓ | Compound predicates live behind named helpers (`save_changes_enabled`, `window_should_close`, `is_dirty` split helpers). |
| No commented-out code / no `\n` literals / self-documenting names | ✓ | None found in any reviewed diff. |

---

## 5. 4.5a report disposition

- **FE-01, FE-02, FE-03, FE-04: all resolved by `b93b04b`** (evidence §3.4).
  The 4.5a verdict's FAIL conditions no longer hold.
- **15 PENDING-OPERATOR items:** confirmed to be Windows GUI checks only
  (window persistence across frames/tab switches, per-state editing, rapid
  double-clicks, keyboard-only traversal, resize/scroll behavior, rate-bearing
  data flow, full end-to-end flow, launch sizing). Deferring them to
  wave-end operator validation is **accepted**; nothing in the codebase
  blocks running them anymore (FE-01 was the blocker).
- **4.5a's non-behavioral structural note** (`info_window_details.rs` split)
  is now formally sanctioned via the review-fix plan F1 — closed.
- **Anything else requiring action now:** one item (§6.1). The simplify
  plan's D1–D3 remain explicit planner-decision deferrals — no action now.

---

## 6. Diffs found and dispositions (summary table)

| # | Difference | Disposition |
|---|---|---|
| 1 | `.agent/project-structure.md` (and `architecture.md`'s test enumeration) do not mention `info_window_lifecycle_tests.rs` — the file was added in `b93b04b`, after the `599b8ef` docs pass | **Minor, non-blocking.** One-line docs touch (name the nested `#[path]` lifecycle module under `info_window_state_tests.rs`) in the next docs pass or wave-end docs consolidation. Code acceptance unaffected. |
| 2 | `fe9b5bb` carries S1 (timer-card doc refresh) inside the refactor commit instead of a docs commit | Sanctioned latitude ("caller picks"); accepted. |
| 3 | `fe9b5bb` commit message differs from the review-fix plan's suggested message | Suggestion only; not a plan requirement; accepted. |
| 4 | `b93b04b` declares the lifecycle tests as a nested `#[path]` child of `info_window_state_tests.rs` (not directly from `info_window_state.rs`) | Caller-flagged as sanctioned; keeps `info_window_state.rs` at 199 lines (a direct third `#[path]` declaration would risk the cap) and reuses its fixtures via module scoping. Accepted. |
| 5 | No other spec-to-implementation difference beyond 4.5a's recorded ones and §3 above | — |

No unacceptable deviation exists. **No change plan file is required.**

---

## 7. Completion boundary

- **Done:** per-commit `git show` review, full current-source read of all 23
  touched Rust files, protected-path scope diff, file-length sweep, static
  boundary greps, fresh container gate (exit 0, 211/211), and this report.
- **Not done (by design):** no fixes implemented, no TODO marking, no push,
  no Windows GUI/operator validation, no docs edits.
