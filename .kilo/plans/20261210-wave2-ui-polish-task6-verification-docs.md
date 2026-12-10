# Task 6 Implementation Plan — Wave 2 UI Polish: Consolidated 4.5a Report + Spec Commit + Docs (4.2)

> Source TODO: `.agent/todos/20261210/20261210-todo-1-wave2-ui-polish.md` → **Task 6**.
> Global plan: `.kilo/plans/20261210-wave2-ui-polish.md` → decision **D-I**.
> Critical Workflow step this plan drives: **4.2 Implementation** for Task 6
> (4.1b plan → 4.2 impl → 4.3 review → 4.4 docs pass → 4.5a verification-of-verification
> → 4.5b adherence → 4.6 [DONE]; only 4.2 is in scope here).
> Implementer: JUNIOR developer under 50% restriction — execute exactly the steps
> below; do not expand scope; STOP and return a question to the caller on any
> ambiguity or on any STOP trigger listed in §0.3.

## 0. Scope, Constraints, STOP Rules

### 0.1 What this task IS

- **Docs-only.** Write one consolidated verification report, commit the already-amended
  spec revision file, and update three documentation files. **No `src/` changes
  anywhere. No `Cargo.toml`/`Cargo.lock` changes. No version bump. No CHANGELOG.**
- **Gate NOT required and NOT to be run.** The container gate is only mandatory for
  `src/` changes; this task touches zero source files. State this explicitly in the
  report (see §4 header bullet). If the caller later orders a `src/` change, STOP and
  report — a gate rerun becomes mandatory and that is a new decision.

### 0.2 What this task is NOT (hard out-of-scope)

- Q1 fix (stale-frame) — remains OPEN/escalated; do NOT touch repaint semantics.
- TODO `[DONE]` marking (that is step 4.6), TODO file rename (step 5), merge/push
  (step 5 only), version bump, CHANGELOG, `.agent/project-info/context.md` (planner
  closing step).
- Creating/editing `README.md` content (§7 is strictly a check-only re-verification).
- Staging or committing: `logs/`, `.playwright-mcp/`, other tasks' plan artifacts
  (e.g. `20261210-wave2-ui-polish-task{1..5}-*.md`), or Task 6's own plan artifact
  `20261210-wave2-ui-polish-task6-verification-docs.md` (it is committed in 4.6).

### 0.3 STOP triggers (return question to caller; do NOT improvise)

1. **Branch check fails:** `git rev-parse --abbrev-ref HEAD` is not
   `feat/wave2-ui-polish`.
2. **Spec file state unexpected:** `git status` does not show
   `.kilo/plans/20261209-wave2-app-shell-tabs-frontend-spec.md` as modified
   (it must be committed by §5; if already committed or missing → STOP).
3. **Gate log mismatch:** `logs/checks/dev-checks-20261210T211436Z.log` does not
   exist, or its tail does not show `ALL CHECKS PASSED` and `157 passed; 0 failed`
   (read-only file check; do NOT rerun cargo; report what you found).
4. **Doc claim contradicts `src/` at HEAD:** during the §6–§8 verification passes,
   if any existing claim in the three docs contradicts the actual source, STOP and
   report the exact contradiction. Do NOT fix code; do NOT silently rewrite doc
   claims beyond the sanctioned edits named in §6–§8.
5. **Anything else ambiguous or outside this plan.**

### 0.4 Environment facts

- Host: Windows, git available on host. **No Rust/Cargo on host and none needed here**
  (no cargo commands in this whole plan). The Alpine VM / Docker gate is NOT used in
  this task.
- Use built-in Read/Grep/Glob tools for file inspection; use `bash` (PowerShell)
  only for git commands and single commands only (no `&&` chains).
- Git: never `git add -A` / `git add .`; stage named files only; never push (push is
  step 5, out of scope); never amend; never skip hooks.

## 1. Step 1 — Branch and status check

1. Run `git rev-parse --abbrev-ref HEAD`. Expect `feat/wave2-ui-polish`. If not → STOP (§0.3.1).
2. Run `git rev-parse --short HEAD` and record the hash — it goes into the report
   header as "Reviewed HEAD".
3. Run `git status --short`. Expect at minimum ` M .kilo/plans/20261209-wave2-app-shell-tabs-frontend-spec.md`.
   Note any other modified/untracked entries in your summary (they stay untouched).
4. Run `git status` (full) once and confirm the spec file is the tracked, modified,
   unstaged deliverable required by §0.3.2.

## 2. Step 2 — Evidence gathering (all read-only, BEFORE writing the report)

Gather and record everything this section lists. These values feed the report; if a
value differs from what is written below, use the value you observe and flag the
difference in your completion summary (do not "correct" the source).

### 2.1 Gate log verification (§0.3.3)

- Read `logs/checks/dev-checks-20261210T211436Z.log` (gitignored dir, but readable
  on disk). Confirm it ends with the fmt/check/test/clippy PASS lines, a test total
  of `157 passed; 0 failed`, and the final `ALL CHECKS PASSED` line. Record the
  exact line numbers of `ALL CHECKS PASSED` and the `157 passed; 0 failed` line for
  the report.

### 2.2 README stale-note re-check (feeds the report deferred table; README is NOT edited)

- `README.md:141` — still says `architecture.md` is a "planning-stage draft until Wave 0/1".
- `README.md:178-179` — still says "the app implementation is not started".
- Both confirmed present at the time this plan was written; re-confirm by reading
  README.md and record any line drift (content may shift if README changed).

### 2.3 Source line-count audit (max-lines rule evidence)

Verify by reading each file (the read output's total-line count is the evidence).
Expected counts — all ≤ 200:

| File | Lines |
|---|---:|
| `src/main.rs` | 70 |
| `src/app/tempus_deck_app.rs` | 117 |
| `src/app/mod.rs` | 25 |
| `src/app/style.rs` | 71 |
| `src/app/window_sizing.rs` | 54 |
| `src/app/window_sizing_tests.rs` | 45 |
| `src/app/tabs.rs` | 122 |
| `src/app/timer_card.rs` | 109 |
| `src/app/app_state.rs` | 132 |
| `src/app/app_state_ordering_tests.rs` | 114 |
| `src/app/debounce.rs` | 139 |
| `src/app/clock.rs` | 43 |
| `src/app/data_dir.rs` | 50 |
| `src/app/boot_error.rs` | 46 |
| `src/app/app_state_tests.rs` | 188 |
| `src/app/app_state_ticking_tests.rs` | 74 |

### 2.4 file:line evidence spot-check for the verdict table

Re-verify the following anchors exist exactly as stated (they were confirmed when
this plan was written; if any drifted, recompute the correct line and use it in the
report, noting the drift in your summary):

- `src/main.rs:1` — exactly `#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]`; sole `windows_subsystem` occurrence under `src/`.
- `src/app/style.rs:15-43` — the 15 constants (Body 18, Heading 24, Button 16, Small 14, Monospace 18, Elapsed 32, CARD_SECTION_SPACING 8, CARD_SPACING 12, CARD_WIDTH_TARGET 520, WINDOW_HORIZONTAL_CHROME 40, CARD_HEIGHT_ESTIMATE 176, WINDOW_FIXED_HEIGHT 144, EMPTY_LIST_HEIGHT 48, MIN_WINDOW_WIDTH 480, MIN_WINDOW_HEIGHT 320); `apply` at `:48-70` mutating only `text_styles` via `ctx.style_mut`.
- `src/app/mod.rs:14` — `mod style;` (private; matches AMENDED spec R2.1). Public exports `:20-25` (`AppState`, `AppStateSources`, `BootError`, `now_unix`, `boot_data_dir`, `DATABASE_FILE_NAME`, `TempusDeckApp`, `content_size`).
- `src/app/tempus_deck_app.rs:31` — sole `style::apply` call, inside `with_state` (`:30-38`); `size_applied: false` at `:36`; one-shot guard `:43-49`; `fit_window_to_content` `:55-66` reading `ctx.input(|input| input.viewport().monitor_size)` at `:56` and sending one `ViewportCommand::InnerSize(egui::Vec2::new(..))` at `:63-65`; `drain_actions` `:71-85`; update order (initial sizing → render → drain → running-only 250 ms repaint) `:89-115`; `TICK_INTERVAL_MS = 250` at `:18`.
- `src/app/timer_card.rs` — frame + composition `:31-41`; name heading+strong+separator `:43-49`; elapsed `.monospace().size(style::ELAPSED_TEXT_SIZE)` `:51-57`; error fallback `--:--:--` `:20,59-64`; timestamps `Started:` unconditional + `Stopped:` only for `TimerState::Stopped` with `-` fallback `:66-76`; buttons per state `:78-90`; debounce pattern `:92-100`; 12 px `CARD_SPACING` after frame `:40`; 8 px section gaps `:35,37`.
- `src/app/tabs.rs` — selector outside ScrollArea `:50-68`; Running: heading + New timer + ScrollArea `:70-76`; single merged list, empty text `No active timers.` `:87-93`; History: heading + ScrollArea + stopped cards `:107-116`; Settings placeholder `:118-121`.
- `src/app/app_state.rs` — four vectors `:16-24`; `reload_from_db` three reads + clone running+paused + `sort_by_key(|t| std::cmp::Reverse(t.id()))` `:48-57`; accessor `active_timers_newest_first` `:72-74`; `has_running_timers` `:90-92`; `create_timer` `:98-110`; `apply` `:115-119`.
- `src/main.rs` — `boot_app_state()` before NativeOptions/run_native `:21-30`; boot chain `:46-58`; `initial_window_size` `:63-70`; `Result<(), Box<dyn Error>>` `:21`.
- `src/app/window_sizing.rs` — `max(timer_count, stopped_count)` `:22`; floors `:25-28`; cap last `:43-50`; nonzero-branch `(count - 1)` `:33-39`.
- `src/app/window_sizing_tests.rs` — `(0,0,None) == (560,320)` `:3-11`; two-card `:14-16`; larger-tab `(1,3,None) == (560,696)` `:18-24`; width independence `:26-30`; cap `(100,0,Some((800,900))) == (560,900)` `:32-35`; tiny screen `(400,300)` `:37-40`; no-cap 18932 `:42-45`.
- `src/app/app_state_ordering_tests.rs` — newest-first `:30-41,99-103`; pause/resume order preserved `:73-86`; stop removes without reorder `:88-97`; empty `:105-114`.
- `src/app/debounce.rs:10-13` — `BUTTON_DEBOUNCE_MS` 300 (verify exact constant lines).
- Empty-history text `No stopped timers.` at `src/app/tabs.rs:111`; Settings text `Settings (implemented in Wave 5).` at `src/app/tabs.rs:120`.

## 3. Step 3 — Write the consolidated 4.5a report

Create **`.kilo/plans/20261210-wave2-ui-polish-consolidated-frontend-verification.md`**
(format follows the Wave 2 precedent `.kilo/plans/20261209-wave2-consolidated-frontend-verification.md`).

### 3.1 Document skeleton (use exactly these sections, in this order)

1. `# Wave 2 UI Polish Consolidated Front-end Verification Report (4.5a — Tasks 1–5)`
   with a contents line linking the seven sections (precedent style).
2. `## 1. Report header` — bullets:
   - Baseline: `.kilo/plans/20261209-wave2-app-shell-tabs-frontend-spec.md`, binding
     revision section "Wave 2 Follow-up Revision — UI Polish & Fixes (4.1a,
     2026-12-10)" (R0–R7, V20–V35); R2.1/V21 as AMENDED (private `mod style;`).
   - Method: consolidated from the five per-task static 4.5a reports; verdicts
     re-verified against `src/` at HEAD (hash from Step 1); no GUI launched anywhere
     in the wave — runtime confirmation is the operator checklist (§7 of the report).
   - **Gate evidence:** caller-supplied HEAD rerun — `ALL CHECKS PASSED`, exit 0,
     157 tests passed / 0 failed, log `logs/checks/dev-checks-20261210T211436Z.log`
     (log inspected read-only; log-existence and totals re-verified in Step 2.1 —
     include the observed line numbers).
   - Docs-only task statement: "Task 6 verification is docs-only; no container gate
     is required (no `src/` change) and none was run."
   - Source reports: the five paths
     `.kilo/plans/20261210-wave2-ui-polish-task{1..5}-frontend-verification.md`.
3. `## 2. Final V20–V35 verdicts` — the table from §3.2 below, preceded by the
   vocabulary sentence from the precedent: verdicts limited to `MET`,
   `MET (static)`, `MET (source/unit)`, `MET (structure) + operator-pending`.
4. `## 3. Source line-count audit (max-lines rule)` — the §2.3 table verbatim, plus
   the sentence "All `src/` files are ≤ 200 lines."
5. `## 4. Per-task report summary` — the §3.3 table.
6. `## 5. Issues register` — the §3.4 table.
7. `## 6. Out-of-scope / deferred` — the §3.5 table plus the README check paragraph.
8. `## 7. Operator manual-validation checklist` — the §3.6 numbered groups A/B/C.
9. `## 8. Final disposition` — one short paragraph: every V20–V35 item is MET by
   static/source/unit evidence or pending operator validation; V18 gate green at
   HEAD; Q1 remains open and escalated; the three Task 5 quality risks carry
   explicit escalation rules.

### 3.2 Section 2 table (write ALL rows; replace any drifted file:line from Step 2.4)

| ID | Item | Final verdict | Consolidated evidence | Manual check |
|---|---|---|---|---|
| V18 | Gate | MET | `ALL CHECKS PASSED`, exit 0, 157/0 tests at HEAD, log `logs/checks/dev-checks-20261210T211436Z.log` (line numbers from Step 2.1) | — |
| V20 | Release/debug launch | MET (static) + operator-pending | `src/main.rs:1` exact D-A attribute; sole `windows_subsystem` occurrence under `src/`; objdump-cited `Subsystem 00000002 (Windows GUI)` release / `00000003 (Windows CUI)` debug (task-1 report) | Group A1 |
| V21 | App-wide style | MET (static) | Constants `src/app/style.rs:15-43`; `apply` `:48-70` via `ctx.style_mut`/`text_styles`; sole call `src/app/tempus_deck_app.rs:31` inside `with_state`; private `mod style;` at `src/app/mod.rs:14` — **amended R2.1 satisfied; the original public-exposure wording is superseded by the 2026-12-10 revision (FE-T2-01 closed by spec amendment, no code change)** | Group B1 |
| V22 | Name separation | MET (static) + operator-pending | `src/app/timer_card.rs:43-49` — `Label` with `.heading().strong()` + immediate `ui.separator()`; shared renderer for Running/Paused/Stopped via `src/app/tabs.rs:95-105,114` | Group B1 |
| V23 | Dominant elapsed | MET (static) + operator-pending | `src/app/timer_card.rs:51-57` — `.monospace().size(style::ELAPSED_TEXT_SIZE)` (32, `src/app/style.rs:25`); fallback `--:--:--` `:20,59-64`; repaint/drain unchanged `src/app/tempus_deck_app.rs:71-85,113-115` | Groups B1/B3 |
| V24 | Hierarchy, spacing, buttons | MET (static) + operator-pending | Plain-`ui.label` Body timestamps `src/app/timer_card.rs:66-76`; section gaps 8 px `:35,37` (`style.rs:27`); inter-card 12 px `:40` (`style.rs:29`); buttons 16 px below all text sizes; state-valid sets `:78-90`; debounce `allow`→`mark_used`→queue `:92-100`, 300 ms in `src/app/debounce.rs` | Group B2 |
| V25 | Single newest-first list | MET (source/unit) + operator-pending | Merge+`sort_by_key(Reverse(id))` only in `reload_from_db` `src/app/app_state.rs:48-57`; accessor `:72-74`; one ungrouped `render_cards` call `src/app/tabs.rs:87-93`; empty text `No active timers.` `:89`; ordering tests `src/app/app_state_ordering_tests.rs:30-41,99-103` | Group C (newest-first incl. close/reopen) |
| V26 | Pause/resume positional stability | MET (source/unit) + operator-pending | Ordering tests assert identical id sequence after Pause and Resume (`src/app/app_state_ordering_tests.rs:73-86`); sort key = persisted id only; renderer performs no reorder | Group C (explicit never-moves-a-card check) |
| V27 | Stop membership | MET (source/unit) + operator-pending | Stop test `src/app/app_state_ordering_tests.rs:88-97` — active `[C,A]`, paused emptied, stopped count 1; membership rebuilt only from repository state | Group C (keep Q1 observation separate) |
| V28 | History both dates | MET (static) + operator-pending | `src/app/timer_card.rs:66-76` — `Started:` unconditional; `Stopped:` only in the `TimerState::Stopped` branch with `-` fallback `:73`; Body style; no buttons `:78-90` | Group B2 |
| V29 | Preloaded boot + initial builder | MET (static) | `src/main.rs:21-30` boot before NativeOptions/run_native; chain `:46-58`; `Result<(), Box<dyn Error>>` `:21`; sole `with_state` constructor `src/app/tempus_deck_app.rs:30-38` (no booting `new`); builder uses `initial_window_size(&app_state)` `src/main.rs:23-29,63-70`; exports `src/app/mod.rs:20-25` | — |
| V30 | Minimum sizing | MET (unit) | Floors `src/app/window_sizing.rs:25-28`; nonzero branch avoids `(count - 1)` underflow `:33-39`; tests `(0,0,None)==(560,320)` and one-card floor `src/app/window_sizing_tests.rs:3-16` | — |
| V31 | Larger-tab estimate, stable width | MET (unit) | `max(timer_count, stopped_count)` `src/app/window_sizing.rs:22`; `(1,3,None)==(560,696)` and width independence `src/app/window_sizing_tests.rs:18-30` | — |
| V32 | Screen cap and precedence | MET (unit) + operator-pending | `clamp_to_screen` after flooring, cap wins over floor `src/app/window_sizing.rs:43-50`; tests `(100,0,Some((800,900)))==(560,900)` and `(0,0,Some((400,300)))==(400,300)` `src/app/window_sizing_tests.rs:32-40` | Group C2 |
| V33 | First-frame API and once guard | MET (static) | `ctx.input(|input| input.viewport().monitor_size)` `src/app/tempus_deck_app.rs:56` (no `screen_rect`/`inner_rect`); one `ViewportCommand::InnerSize(Vec2)` `:63-65`; guard `:43-49`; `None` → uncapped once, no retry | — |
| V34 | Fit every launch, not every action | MET (structure) + operator-pending | Fresh constructor sets `size_applied: false` `:36`; sole fit call site is the guard `:43-49`; update order sizing→render→drain→repaint `:89-115`; no size persistence anywhere | Groups C3/C4 |
| V35 | Regression/scope guard | MET (static) + operator-pending | Drain order + running-only 250 ms repaint unchanged `src/app/tempus_deck_app.rs:71-85,89-115`; selector/heading/actions outside ScrollAreas `src/app/tabs.rs:70-76,107-116`; empty texts `:89,111,120`; no per-frame DB reads/merges/sorts (merge only in `reload_from_db`); no R6 out-of-scope feature present in `src/` | Group C5 |

### 3.3 Section 4 — per-task summary table (all five rows)

| Task | Source report | Outcome |
|---|---|---|
| 1 | `20261210-wave2-ui-polish-task1-frontend-verification.md` | STATIC PASS — attribute + cited objdump subsystem evidence; operator-pending `dist/` launch |
| 2 | `20261210-wave2-ui-polish-task2-frontend-verification.md` | PARTIAL at review HEAD (FE-T2-01 public-exposure omission) → **adjudicated RESOLVED: R2.1/V21 amended to private `mod style;`**; V22–V24 static MET; visuals operator-pending; FE-T2-02/03 registered |
| 3 | `20261210-wave2-ui-polish-task3-frontend-verification.md` | STATIC/UNIT PASS — R3 + V25–V27 MET; `sort_by_key(Reverse)` plan delta already accepted in simplification review; operator-pending visuals |
| 4 | `20261210-wave2-ui-polish-task4-frontend-verification.md` | STATIC PASS — R4-1..R4-9 MET, 0 FAIL; V28 operator-pending |
| 5 | `20261210-wave2-ui-polish-task5-frontend-verification.md` | STATIC/UNIT PASS — R5 + V29–V33 + static V35 MET; Q-T5-01/02/03 registered with escalation rules; cap/scroll/relaunch operator-pending |

### 3.4 Section 5 — issues register (all rows; statuses are FINAL for this wave)

| ID | Origin | Summary | Status | Disposition |
|---|---|---|---|---|
| Q1 | Wave 2 Task 4; carried | Paused-only Stop may leave a stale card until the next interaction (no follow-up repaint when the post-drain state has no Running timers). NOT runtime-reproduced. | **OPEN — ESCALATED (do NOT fix)** | Any fix requires a planner-approved repaint-semantics amendment + full gate. Group A5 operator check exists to reproduce it. |
| FE-T2-01 | Task 2 report §3 | Required public style-module exposure absent (`mod style;` private vs original R2.1 wording). | **RESOLVED (spec amended)** | R2.1/V21 revised 2026-12-10 to private `mod style;` + `super::style` consumers, no same-name re-export. No code change required; amendment is committed in this task (§5). |
| FE-T2-02 | Task 2 report §3 | Task 2 docs commit `0e2276f` modified `.agent/` docs despite the deferred-docs boundary. | **ACCEPTED** | Content matches the implemented reality; Task 6 consolidates rather than reverts; recorded as an accepted process deviation. |
| FE-T2-03 | Task 2 report §3 | `docs/egui-ui-conventions.md` still had 8 px `CARD_SPACING` and singular timestamp wording. | **RESOLVED** | Fixed in this task's conventions pass (§6 of this plan). |
| T3 sort-call delta | Task 3 report | Plan pinned `sort_by(|a,b| b.id().cmp(&a.id()))`; HEAD uses `sort_by_key(Reverse(id))`. | **ACCEPTED** | Equivalent ordering for unique ids; already accepted in `.kilo/plans/20261210-wave2-ui-polish-task3-simplification.md`. |
| T3 optional hardening | Task 3 report | (a) cold-boot mixed-state ordering is structural, not directly unit-seeded; (b) stop test asserts History count, not exact stopped id. | **OPEN — optional, not a blocker** | Only if a later planner sanctions a test-hardening TODO; requires a gate rerun then. No production-code change indicated. |
| Q-T5-01 | Task 5 report §3 | Fixed 176 px card estimate not validated against real 1–3 card layouts; renderer adds `CARD_SPACING` after the last card while the formula models `count - 1` gaps. | **ACCEPTED RISK (escalation rule fixed)** | Operator validates fit at 0/1/2/3 cards + History-larger + long names (Group C1). If drift is visible: capture measured heights, escalate; planner amends R5.2 constants/formula. NEVER tune constants locally. |
| Q-T5-02 | Task 5 report §3 | Monitor cap is applied to inner size with no native-chrome/work-area allowance. | **OPEN — operator-pending** | Group C2 checks outer bounds on small/high-DPI monitors. If the outer window exceeds usable bounds: escalate for a planner amendment (work-area cap), preserving cap-after-floor precedence. |
| Q-T5-03 | Task 5 report §3 | Missing first-frame monitor info leaves a long list uncapped (one-shot guard forbids retry; 100-card uncapped height 18932 px pinned by test). | **ACCEPTED RISK (by R5.3 design)** | Group C2 confirms capped launches in practice. If an uncapped launch occurs: escalate for a spec amendment (defer the fit until monitor data exists, or an approved pre-launch monitor query). No polling/retries under the current contract. |
| Clippy `--all-targets` gap | Wave tooling | `scripts/dev-checks.sh` runs clippy without `--all-targets`; `#[cfg(test)]` code is not linted. | **OPEN — known gap, do not fix** | Recorded in `docs/egui-ui-conventions.md` §9; harness changes are out of scope. |
| Q2 APPDATA fallback | Wave 2 Task 1 | Missing/blank `APPDATA` falls back to the launch directory (matches approved plan, diverges from spec wording). | **OPEN — deferred** | Policy clarification deferred to a later wave/planner. |

### 3.5 Section 6 — deferred table (all rows) + README paragraph

Rows:

| Item | Wave |
|---|---|
| README stale notes (`README.md:141` "planning-stage draft"; `README.md:178-179` "app implementation is not started") | Wave 6 docs pass |
| Wave 5 manual window-size retention ("keep my size") setting | Wave 5 |
| Vertical ↔ horizontal layout switch (reuses `fit_window_to_content` hook) | Wave 5 |
| Info window (name/comment editing, pause/resume event list), backdating input | Wave 3 |
| Exit-confirm dialog, crash-checkpoint restore prompt | Wave 4 |
| Settings tab content (segment visibility, layout, exit behavior, rate defaults) | Wave 5 |
| Hourly-rate UI on cards (rate + live total) | Later wave |
| History search/filter/deletion | Future |
| CHANGELOG entries | After MVP v1.0.0 (Wave 6) |

README paragraph (below the table): record that the Step 2.2 re-check confirmed
both stale notes still present (with the observed line numbers) and that README.md
was NOT edited — the refresh belongs to the Wave 6 docs pass.

### 3.6 Section 7 — operator manual-validation checklist (three groups, numbered)

**Group A — carried Wave 2 runtime checks (still relevant):**
1. Click "New timer" and leave idle — running readout advances by itself (~250 ms repaint cadence, no mouse input).
2. Pause — readout freezes while idle; Resume — ticking restarts.
3. With only paused/stopped timers or no timers, idle — no readout changes, no recurring repaint.
4. Debounce: a just-clicked button re-enables ~300 ms later ONLY while at least one timer is Running; in paused-only/empty states the re-enable appears on next interaction.
5. Q1 reproduction check (escalated): paused-only session → click Stop once → leave idle → card must disappear to History WITHOUT further interaction; repeat after pausing the last Running timer. If the stale card reproduces, report it — do not patch.

**Group B — UI polish visual checks (V20 re-check + V21–V24, V28):**
1. **V20 re-check:** launch `dist/tempusdeck.exe` (after the planner copies the fresh release exe in step 6 of the global plan) — TempusDeck GUI opens with NO console/cmd window.
2. App-wide readability: ordinary labels, empty states, ISO timestamps visibly larger with default egui fonts/colors/theme (V21).
3. Card hierarchy: strong Heading name + immediate separator; clearly dominant 32 px monospaced readout; Body-size timestamps (Started always; Stopped additionally on stopped cards); smaller full-label tertiary buttons; 8 px section / 12 px inter-card spacing (V22–V24, V28). Include a long timer name and long elapsed value; check the 32 px readout for clipping/truncation/wrapping at default and narrowed widths — if a defect appears, capture the window size/readout and report it (no layout change during validation).
4. Running readout ticks, paused/stopped frozen, debounce disable/enable visible on real buttons.

**Group C — window sizing checks (Task 5 additions, Q-T5-01/02/03 + V32/V34/V35):**
1. **Fit-to-content (Q-T5-01):** launch separately with 0, 1, 2, 3 active cards, and with History the larger list; include long names and both timestamp lines. Compare against 320 / 320 / 508 / 696 px estimates; the final card and its buttons/dates must be fully visible without initial scrolling when below the monitor cap. If drift: record measured worst-case heights and report (planner amends R5.2; never tune constants locally).
2. **Screen bounds (Q-T5-02/Q-T5-03):** long list on a normal monitor AND a small/high-DPI monitor with the taskbar visible — outer window stays fully on screen, title bar and controls reachable, list scrolls to the final card; confirm the capped size is actually received on the first frame.
3. **Relaunch refit (V34):** manually resize, close, reopen with unchanged data — fit runs again; manual size is NOT retained; empty/small data opens at the floor.
4. **No in-session auto-resize (V34):** create, pause, resume, stop, switch tabs — the window never auto-resizes within a session.
5. **Regression pass (V35):** selector/headings/New timer stay visible and outside the scrolling list; empty texts exact (`No active timers.` / `No stopped timers.` / Settings placeholder); ticking and actions behave as before; no out-of-scope UI (no info window, no settings controls, no rate labels).

## 4. Step 4 — Commit the spec revision file (Task 6 deliverable record)

1. Confirm via `git status --short` that
   `.kilo/plans/20261209-wave2-app-shell-tabs-frontend-spec.md` is modified-unstaged (§0.3.2).
2. Read `.gitignore` (gitignore-compliance rule). Note `logs/` and similar are ignored; none of the files staged below match ignore patterns.
3. Stage exactly one file: `git add .kilo/plans/20261209-wave2-app-shell-tabs-frontend-spec.md`
4. Verify: `git diff --cached --name-only` → exactly that one path.
5. Commit: `git commit -m "docs(wave2): record ui-polish spec revision (R1-R5, V20-V35)"`

## 5. Step 5 — Commit the consolidated report

1. Stage exactly: `git add .kilo/plans/20261210-wave2-ui-polish-consolidated-frontend-verification.md`
2. Verify: `git diff --cached --name-only` → exactly that one path.
3. Commit: `git commit -m "docs(wave2): add consolidated ui-polish verification report"`

(Report is written before the docs commits so the doc edits in §6–§8 cannot
invalidate report evidence; the report documents Tasks 1–5 state, not these edits.)

## 6. Step 6 — `docs/egui-ui-conventions.md` update

File: `docs/egui-ui-conventions.md` (115 lines today). Keep the existing section
structure; do NOT renumber §3–§9. Make exactly these edits:

### 6.1 Edit A — §3 "Tab structure" (stable ordering rule; append after the Wave 5 bullet, before "Real examples")

Add this bullet:

```markdown
- **Stable running-list order:** the Running tab renders ONE list = running ∪
  paused, ordered by persisted creation id descending
  (`AppState::active_timers_newest_first()`). No running/paused group headings or
  separate sections. Pause/Resume changes only a card's readout and buttons,
  never its position; the merged list is rebuilt ONLY inside
  `AppState::reload_from_db` (boot, create, apply, defensive error reload) —
  never per frame, never in `tabs.rs`. Stop removes the id from the active list
  and it reappears in History (ascending id, unchanged order).
```

### 6.2 Edit B — §4 "TimerCard composition" (plural timestamps, 12 px, hierarchy)

Replace the two bullets at current lines 40–41:

- Old: `- Top-to-bottom order: name → live elapsed → timestamp → buttons.`
- Old: `- Separate cards with `egui::Frame::group(ui.style())` plus 8 px spacing (`CARD_SPACING`).`

with:

```markdown
- Top-to-bottom order: name → live elapsed → timestamps → buttons. Running and
  Paused cards show `Started:` only; Stopped cards show `Started:` then
  `Stopped:` (preserving the existing `-` stop fallback).
- Separate cards with `egui::Frame::group(ui.style())`; the inter-card gap is
  12 px (`style::CARD_SPACING`), and the in-card section gap before the
  timestamps and the buttons is 8 px (`style::CARD_SECTION_SPACING`) — two
  different constants, do not conflate them.
- **Card hierarchy (pinned by the spec revision, no inversions):** PRIMARY = the
  live HH:MM:SS elapsed readout, 32 px monospace (`style::ELAPSED_TEXT_SIZE`);
  SECONDARY = the timer name as strong Heading text (24 px) immediately followed
  by `ui.separator()`, plus Body-size (18 px) ISO timestamps; TERTIARY = the
  state-valid buttons (16 px Button text, full-word labels). Do not restyle
  individual buttons per card.
```

### 6.3 Edit C — Q1 report references (two places)

Update BOTH occurrences of the old consolidated-report path
`.kilo/plans/20261209-wave2-consolidated-frontend-verification.md` (§6 repaint
cadence "tracked as Q1" bullet, and §9 Known gaps bullet) to the new report path
`.kilo/plans/20261210-wave2-ui-polish-consolidated-frontend-verification.md`
(keep the surrounding sentence and the "do not add a blanket repaint" warning).

### 6.4 Edit D — append two new sections AFTER §9 (no renumbering of §1–§9)

Append, in this order:

```markdown
## 10. Window sizing rule

- The window is fit to content on EVERY launch: `main.rs` computes
  `content_size(active, stopped, None)` before `run_native` for the initial
  builder size, and the shell applies the monitor-capped value once on the first
  frame. No manual size is persisted.
- Formula ownership: `src/app/window_sizing.rs::content_size` (egui-free); all
  constants live in `src/app/style.rs` and are frozen by spec R5.2 — changing a
  value requires a spec amendment, never local tuning.
- Order of operations: fit the LARGER of the Running/History lists → floor at
  (`MIN_WINDOW_WIDTH`, `MIN_WINDOW_HEIGHT`) = (480, 320) → cap by the monitor
  LAST (the cap wins over the floor: "never larger than the screen").
- One-shot guard: `TempusDeckApp::size_applied` makes the first-frame fit run
  exactly once; create/pause/resume/stop/tab switching never auto-resize, so
  user resizes are never fought.
- The unguarded `fit_window_to_content(&self, ctx)` helper is the Wave 5
  vertical↔horizontal layout-switch hook (recompute the fit on switch); a future
  Wave 5 "keep my size" setting may replace auto-fit (note only, not implemented).
- Monitor data comes from `ctx.input(|input| input.viewport().monitor_size)`
  (NOT `screen_rect`/`inner_rect`); the command is
  `ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(egui::Vec2::new(w, h)))`.
  A `None` monitor sends the uncapped estimate once; never poll or retry.
- **Real examples:** `src/main.rs::initial_window_size`;
  `src/app/tempus_deck_app.rs::apply_initial_window_size_once` +
  `fit_window_to_content`; `src/app/window_sizing.rs` +
  `src/app/window_sizing_tests.rs`.

## 11. Style policy (`style.rs`)

- `src/app/style.rs` is the SINGLE source of all visual constants: text sizes
  (Body 18, Heading 24, Button 16, Small 14, Monospace 18, Elapsed 32), spacing
  (`CARD_SECTION_SPACING` 8, `CARD_SPACING` 12) and window-sizing metrics
  (`CARD_WIDTH_TARGET` 520, `WINDOW_HORIZONTAL_CHROME` 40, `CARD_HEIGHT_ESTIMATE`
  176, `WINDOW_FIXED_HEIGHT` 144, `EMPTY_LIST_HEIGHT` 48, `MIN_WINDOW_WIDTH` 480,
  `MIN_WINDOW_HEIGHT` 320).
- Rendering files import these constants via `super::style`; no hard-coded sizes
  in `tabs.rs`/`timer_card.rs`/`tempus_deck_app.rs` (no magic numbers).
- `style::apply(ctx)` mutates ONLY `style.text_styles` through `ctx.style_mut`,
  runs ONCE per app lifetime (from the `TempusDeckApp::with_state` constructor,
  never per frame); default egui font families, colors and theme are kept; no
  custom font files, no theme overrides.
- `style` is a PRIVATE module (`mod style;` in `src/app/mod.rs`); consumers use
  `super::style` — no same-name re-export (amended spec R2.1).
- The values are frozen by the "Wave 2 Follow-up Revision" (R2.1, R5.2) of
  `.kilo/plans/20261209-wave2-app-shell-tabs-frontend-spec.md`; changing a value
  requires a spec amendment.
- **Real examples:** `src/app/style.rs` (constants + `apply`);
  `src/app/timer_card.rs` (constant-driven hierarchy).
```

### 6.5 Edit E — §2 Contents

Append to the Contents list two entries: `10. Window sizing rule` and
`11. Style policy (style.rs)` (anchor slugs `#10-window-sizing-rule` and
`#11-style-policy-stylers`). Do not modify the existing entries.

## 7. Step 7 — `.agent/project-structure.md` consolidation pass

File: `.agent/project-structure.md` (92 lines today; partially updated by Tasks 2–5
docs commits). **Sanctioned edits this step: none anticipated** — the document was
written against the post-Task 5 reality and every claim below was verified when
this plan was prepared. Your job is to RE-VERIFY each claim against `src/` at HEAD:

1. `src/lib.rs` declares `pub mod app`, `pub mod domain`, `pub mod persistence`, `pub mod time`.
2. `src/main.rs` bullet (line 7): boot before `run_native`, `with_state`, stderr + non-zero exit on boot failure, silent release GUI failure, debug console retained.
3. `mod.rs` bullet (line 9): module list includes `window_sizing`; public re-export list matches `src/app/mod.rs:20-25` exactly (`AppState`, `AppStateSources`, `BootError`, `TempusDeckApp`, `now_unix`, `boot_data_dir`, `DATABASE_FILE_NAME`, `content_size`).
4. `tempus_deck_app.rs`, `app_state.rs`, the three `app_state_*_tests.rs`, `boot_error.rs`, `tabs.rs`, `timer_card.rs`, `style.rs`, `window_sizing.rs`, `window_sizing_tests.rs`, `debounce.rs`, `clock.rs`, `data_dir.rs` bullets: each description matches the code (hierarchy wording, `TICK_INTERVAL_MS` 250 ms, `active_timers_newest_first` semantics, `content_size` semantics, 300 ms debounce, `BootError` variants).
5. "planned (not yet present)" block (lines 70–71) and the Other-folders/Root-files sections unchanged and accurate.

- If EVERY claim verifies → make NO edit to this file in this step. The §8 commit
  then stages it only if Step 8's architecture work also leaves it untouched —
  in that case this file simply has no diff and MUST NOT be listed in the commit
  (an empty file in a commit is impossible; just omit it).
- If any claim FAILS verification → STOP per §0.3.4 (report the contradiction;
  do not edit the doc and do not fix code).

## 8. Step 8 — `.agent/project-info/architecture.md` consolidation pass

File: `.agent/project-info/architecture.md` (138 lines today; already carries the
Tasks 2–5 doc updates — consolidate, do not duplicate and do NOT revert earlier
accurate edits).

### 8.1 Sanctioned edit (the only pre-approved one): normalize the continuation indent

In the `- \`app/\` (implemented, Wave 2)` bullet of "Module Map (src/)", the
continuation lines wrapping the card-hierarchy/style description — currently
lines **58–62** (`readout, secondary name heading…` through `never per frame) and`)
— carry a 3-space continuation indent while the rest of that bullet uses 2 spaces.
Re-flow those five lines to the 2-space continuation indent used by the
neighbouring lines (`:47` `run_native`), and `:63` `keeps default egui fonts…`),
keeping the words unchanged. The corrected passage reads (2-space indent):

```markdown
  card per stored timer with a visual hierarchy — primary live HH:MM:SS elapsed
  readout, secondary name heading + ISO timestamps (Started always; Stopped on
  stopped cards), tertiary state-valid buttons — sized from `style.rs`, the
  single source of text-size/spacing/window-sizing constants whose one-shot
  `apply` runs once in `TempusDeckApp::with_state` (boot, never per frame) and
```

(Re-wrap only whitespace/line breaks so no line becomes overly long; the words
must stay identical. Verify the edit with a re-read of lines 46–75.)

### 8.2 Verification checklist (no other edits without escalation)

Verify against `src/` at HEAD, section by section:

1. Status banner (lines 3–8): Wave 2 complete framing still accurate.
2. Intro paragraph (14–18): `lib.rs` exports, boot-before-window, `with_state`, stderr/non-zero boot failure.
3. Module map `domain/`, `time/`, `persistence/` bullets: unchanged from Wave 1/2 — confirm nothing drifted (they were untouched by Tasks 1–5).
4. Module map `app/` bullet (46–73): merged view + rebuild-only-in-reload claim (`app_state.rs:48-57`), one ungrouped Running list (`tabs.rs:87-93`), hierarchy text (matches `timer_card.rs`), `style.rs` role + one-shot apply (`tempus_deck_app.rs:31`), debounce 300 ms, drain post-render, 250 ms running-only repaint, `clock.rs` sole wall-clock, `window_sizing.rs` one-shot first-frame fit, planned items list.
5. Data Flow (79–89), Boundary Rules (92–101), Critical Paths (103–108): unchanged claims still true.
6. Working Notes (110–138): test placement, boundary rules, gate, repaint cadence rule, debounce rule, style rule, window sizing rule (`content_size(active, stopped, None)` in `main.rs`, one-shot clamp, cap last, unguarded `fit_window_to_content` = Wave 5 hook), no per-frame DB reads, clock discipline — each matches the code anchors from §2.4.

- If every claim verifies → the ONLY diff in this file is §8.1.
- If any claim fails → STOP per §0.3.4.

## 9. Step 9 — Commit the docs updates

1. Stage exactly the files that actually have diffs from Steps 6–8 (expected: all three):
   `git add docs/egui-ui-conventions.md .agent/project-structure.md .agent/project-info/architecture.md`
   — omit any file with no diff from the add list.
2. Verify: `git diff --cached --name-only` → only the files you intended (2 or 3 paths).
3. Commit: `git commit -m "docs(wave2): sync conventions, structure and architecture with ui-polish"`

## 10. Step 10 — Final compliance check (before returning the summary)

1. `git status --short` — confirm: no staged changes left; remaining unstaged
   entries are only pre-existing ones noted in Step 1 plus any new plan/report
   artifacts you were told not to stage (e.g. Task 6's own plan file).
2. `git log --oneline -4` — confirm the three new commits exist with the exact
   messages from §4, §5, §9, on top of the Step 1 HEAD.
3. Re-read the consolidated report once and confirm: no `src/` change claims, the
   docs-only/gate-not-required statement present, the README stale lines recorded,
   all 16 V-rows + gate row present, all register rows present, checklist groups A/B/C present.
4. Confirm zero modifications under `src/` (no file in your three commits touches `src/`).

## 11. Completion summary to return to the caller

Report: (a) plan path; (b) Step 1 HEAD hash and branch; (c) the three commit hashes
+ subjects; (d) the consolidated report path; (e) results of §2 verifications
(any drift in line numbers/counts, gate log line numbers, README stale-line numbers);
(f) explicit statement of what was NOT done: no `src/` changes, no gate run (docs-only),
no Q1 fix, no TODO [DONE], no rename/merge/push, no version bump, no CHANGELOG,
no context.md update, README not edited.

---

## Verification of this plan against Task 6 (self-check, done by the planner)

- TODO Task 6 items → plan coverage: spec update already produced and amended
  (committed in §4 — this is Task 6's deliverable to record) ✔; 4.5a verification
  report after implementation (§3–§5) ✔; conventions font-sizing policy/hierarchy/
  stable ordering/window sizing (§6) ✔; project-structure + architecture to the new
  reality (§7–§8) ✔. 4.5b carry-forwards: conventions staleness (§6.2, §6.4),
  plural timestamps (§6.2), architecture indent (§8.1), actual line counts (§2.3,
  report §3), Task 5 operator checklist additions (§3.6 Group C), Q-T5-01/03
  adjudication with escalation rules + Q-T5-02 operator-pending (§3.4), clippy gap
  and Q2 recorded (§3.4), gate evidence at HEAD (§2.1, §3.1), README check-only (§2.2,
  §3.5) ✔. D-I followed (existing spec amended, new 4.5a report file, three docs
  updated, conventions got style policy + hierarchy + stable ordering + sizing) ✔.
