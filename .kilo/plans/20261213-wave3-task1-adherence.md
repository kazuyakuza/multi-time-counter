# Adherence Audit — Wave 3 Task 1: Initial Time / Backdating (Cycle A, sub-step 4.5b)

> **Scope:** TODO Task 1 only (`.agent/todos/20261209/20261209-todo-5-wave3-timer-lifecycle-ui.md`).
> **Inputs:** implementation plan `20261213-wave3-task1-backdating.md` (4.1b, binding),
> verification report `20261213-wave3-task1-frontend-verification.md` (4.5a, incorporated).
> **Commits audited:** `f9c55f4` (implementation), `f5806b4` (test-fixture refactor),
> `1c31871` (docs), `4fc2c6c` (fmt fix) — range `f9c55f4~1..4fc2c6c` on
> `feat/wave3-timer-lifecycle-ui`. Working tree at audit time: clean (only untracked
> plan artifacts).

## Verdict

**ACCEPT — no new plan required.** All deviations found are acceptable and are
itemized below with per-deviation verdicts. The gate is green (V54 resolved).

## 1. Implementation-plan adherence (step by step)

| Plan step | Status | Evidence |
|---|---|---|
| Step 0 baseline | Done | Branch `feat/wave3-timer-lifecycle-ui`; clean tree; no unrelated work committed |
| Step 1 `style.rs` constants | Done, exact | Only `INITIAL_TIME_ACTION_SPACING = 8.0` and `INITIAL_TIME_INPUT_HEIGHT_ESTIMATE = 32.0` added after `WINDOW_FIXED_HEIGHT`; doc paragraph extended; no other constants |
| Step 2 `window_sizing.rs` + tests | Done, one deviation → **D1 below** | Formula exact (+40 pt before floor/cap); doc sentence added; width/floor/cap order unchanged |
| Step 3 `initial_time_draft.rs` | Done, exact | Public surface, private `segments`, `Default`, `segments`/`segments_mut`/`reset`, `parse_segment`/`format_segment` match the plan verbatim; all 12 named tests present; inline tests kept (≤200 lines — no fallback needed) |
| Step 4 `initial_time_input.rs` | Done, exact | Constants (`MAX_MINUTE_OR_SECOND`, `SEGMENT_DRAG_SPEED`, `SEGMENT_DECIMAL_COUNT`), `SegmentEdit`, pinned DragValue chain (`speed`/`fixed_decimals`/`update_while_editing(false)`/`range`/`custom_formatter`/`custom_parser`), `.labelled_by(label.id)`; no tests, no extra focus code |
| Step 5 `mod.rs` private mods | Done, exact | `mod initial_time_draft; mod initial_time_input;` in alphabetical position, NOT in the `pub use` block (grep confirms no re-export); module doc list extended |
| Step 6 `tabs.rs` | Done, exact | `TabAction::CreateTimer { initial_segments: OffsetSegments }`; `TabView.initial_time_draft`; `show_creation_controls` with exact order (gate once per frame → input row → `add_space` → button); `mark_creation_used()` before queueing the copy; History/Settings untouched |
| Step 7 `tempus_deck_app.rs` | Done, exact | Struct field + `with_state` init + `update` destructuring; `create_timer_with` helper resets ONLY on `Ok`; `drain_actions` doc updated; per-action `now_unix()` retained |
| Step 8 `app_state.rs` | Done, exact | Two-arg `create_timer(now, initial_segments)`; `InitialOffset::from_segments(?)`; request fields still `None` + boot timezone; single `reload_from_db`; `#[path]` backdating tests declared |
| Step 9 backdating tests | Done, exact | All plan assertions present: `created_at = T`, `started_at = 1_699_996_277`, elapsed `3_723`, one Started event at `started_at`, persisted offset `3_723`, timezone/name/rate checks; MM=60 / SS=60 exact-variant rejections without a timer |
| Step 10 call-site updates | Done, then superseded → **D2 below** | All 15 `create_timer` calls get `zero_segments()`; assertions/intents untouched |
| Step 11 gate | Done | Now exit **0**, `ALL CHECKS PASSED`, 172/172 tests (see §3) |
| Step 12 commit | Done | Message exactly `feat(app): add initial-time (backdating) input for new timers`; no push performed |

## 2. Deviations found and verdicts

### D1 — `window_sizing_tests.rs` single-card expectation: 360.0 vs plan's "unchanged (560.0, 320.0)"

- **Diff:** commit `f9c55f4` changes `single_card_exactly_meets_the_height_floor`
  from `(560.0, 320.0)` to `(560.0, 360.0)`. The plan's Step 2b table said
  "unchanged", with the parenthetical "(360 → floor 320)".
- **Analysis:** the plan table is internally inconsistent: with the new base
  `144 + 32 + 8 = 184`, one card yields `184 + 176 = 360`, which is ABOVE the 320
  floor, so flooring does not apply and 320.0 is not the formula's output. The
  implementer's 360.0 is the arithmetically correct expectation for the unchanged
  formula (consistent with the rest of the table: two cards 548, etc.). The plan's
  parenthetical itself computed 360.
- **Residual nit:** the test name "exactly meets the height floor" is now
  historically descriptive only (360 exceeds the 320 floor). Renaming was outside
  the plan scope and stays out.
- **Verdict: ACCEPT** — plan-table arithmetic error consciously corrected; no
  behavior change; formula and cap/floor precedence are exactly as specified.

### D2 — Plan Step 10/Step 9 helper shape superseded by shared `app_state_test_helpers.rs` (commit `f5806b4`)

- **Diff:** the plan prescribed per-file re-declaration of `in_memory_repository`,
  `sources`, `zero_segments` in each `#[path]` test file; `f5806b4` instead
  extracts them into a shared `src/app/app_state_test_helpers.rs`
  (`pub(super)`) declared via `#[cfg(test)] #[path]` from `app_state.rs`, and all
  four test files consume it. This was done to keep `app_state_tests.rs` under the
  200-line rule.
- **Analysis:** sanctioned per the caller's note (Planner adjudication: the F1
  file-move was superseded by the shared helper module). Test-only change; zero
  production impact; assertions and intent preserved. Docs reflect the real state:
  `project-structure.md` documents the helper file (line 16) and the per-file
  "fixtures via `test_helpers`" notes; `docs/egui-ui-conventions.md` §8 documents
  the shared fixture pattern.
- **Verdict: ACCEPT** — documented supersession; docs match reality.

### D3 — `4fc2c6c` fmt fix in `tabs.rs` (V54 / FE-Q1)

- **Diff:** expands `CreateTimer` and `Apply` struct variants to multiline
  rustfmt-canonical form in `TabAction`. No field, behavior, or doc change beyond
  the formatting.
- **Analysis:** exactly the FE-Q1 required fix (Step 11.4 fallback of the plan:
  rerun `cargo fmt`). Diff reviewed: contains only that formatting change.
- **Verdict: ACCEPT** — required by the binding gate; nothing else touched.

### D4 — FE-Q2 test warnings still present (non-blocking, not fixed)

- **Observed:** fresh gate log still shows 3 warnings in
  `initial_time_draft.rs::tests::segments_returns_a_copy`
  (`unused_mut` on `draft`, `copied_segments` assigned but never used, value never
  read). The 4.5a suggested cleanup was not applied.
- **Analysis:** 4.5a classified FE-Q2 as non-blocking; the configured clippy
  command does not lint test targets (pre-existing documented harness gap,
  conventions §9). The warnings do not affect any gate check (fmt-check, check,
  test, clippy all PASS).
- **Verdict: ACCEPT (deferred)** — optional cosmetic tidy; recommend folding the
  two-line test improvement into a later test-tidy touch rather than opening a new
  plan now.

## 3. 4.5a report disposition (CHECK 2)

- **V54 fmt failure: RESOLVED.** Fresh container gate re-run during this audit
  (after `alpine-vm_vm_status` → `running | sshReachable: true`):
  `docker compose -f /multi-time-counter/docker-compose.yml run --rm rust sh scripts/dev-checks.sh`
  → **exit 0**, `PASS fmt-check / check / test / clippy`, `ALL CHECKS PASSED`,
  **172 passed / 0 failed** (log: `logs/checks/dev-checks-20261213T180219Z.log`).
- **12 pending-operator items (V36–V39 static passes, V43–V46, V48–V50, V53):**
  Windows GUI/accessibility/regression checks — **acceptable to defer to operator
  validation at wave end**, per the established wave process; no action now.
- **V54's Windows cross-build half:** also deferred with the operator checklist
  (recorded separately later); container half is now green.
- **Spec issue (V47 malformed sentence): CLOSED.** The binding spec
  `20261213-wave3-task1-backdating-frontend-spec.md` line 355 now reads
  "Q1 receives no ad hoc repaint fix." — repaired already.
- **Anything else requiring action now:** no. The only open carry-over is D4
  (FE-Q2, non-blocking, optional).

## 4. Boundary rules and architecture Working Notes compliance (CHECK 3)

- **Repaint cadence:** exactly one `request_repaint_after` site
  (`tempus_deck_app.rs:138`, post-drain, 250 ms, guarded by `has_running_timers`);
  no blanket repaint, no Q1 repair (grep-verified single site).
- **Debounce:** `debounce.rs` untouched; one `allow_creation()` check per Running
  frame feeding all four controls (3 editors + button); `mark_creation_used()`
  only on button click, before queueing; existing 300 ms and per-key independence
  tests pass unchanged.
- **Style constants:** only the two sanctioned constants added; renderer files
  contain no inline font sizes/colors/icons/widths; `timer_card.rs` unchanged.
- **No per-frame DB reads:** renderers (`tabs.rs`, `initial_time_input.rs`,
  `tempus_deck_app.rs`) have no repository access; reads remain boot +
  `reload_from_db` after create/apply/defensive-error only.
- **Domain egui-free / untouched layers:** scoped diff over `src/domain`,
  `src/persistence`, `src/app/timer_card.rs`, `src/app/debounce.rs`,
  `src/app/clock.rs`, `Cargo.toml`, `Cargo.lock` is empty across the whole range;
  the range changes only `src/app/*` (Task 1 path + test fixtures) and the
  assigned docs.
- **Clock discipline:** `clock.rs` remains the sole `SystemTime::now()` call site;
  one display read per frame + one per drained action.
- **Code rules:** all changed files ≤200 lines; `create_timer_with` keeps the
  success-check as a single simple condition; self-documenting naming throughout;
  no commented-out code introduced.

## 5. Not performed in this 4.5b step

- No code, docs, or TODO fixes implemented (audit only).
- No subsequent workflow steps executed (no 4.6, no TODO marking, no push).
- No Windows GUI/accessibility/cross-build checks run (operator scope).
