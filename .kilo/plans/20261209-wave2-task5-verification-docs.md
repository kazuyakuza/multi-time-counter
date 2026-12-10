# Task 5 Implementation Plan — Wave 2: Consolidated Front-end Verification + Docs (4.5a + D12)

> 4.1b plan for Task 5 of
> `.agent/todos/20261209/20261209-todo-4-wave2-app-shell-tabs.md`:
> "Front-end spec + verification + docs". The 4.1a spec already exists
> (`.kilo/plans/20261209-wave2-app-shell-tabs-frontend-spec.md`). This task's
> implementation cycle delivers:
> 1. the **consolidated wave 4.5a front-end verification report**, and
> 2. the **D12 docs updates** (`.agent/project-structure.md`,
>    `.agent/project-info/architecture.md`, new `docs/egui-ui-conventions.md`).
>
> Global plan: `.kilo/plans/20261209-wave2-app-shell-tabs.md` (D12 is fixed).
> Inputs (read all before editing): the 4.1a spec; the four per-task reports
> `20261209-wave2-task1..task4-frontend-verification.md`; Task 4 plan
> `.kilo/plans/20261209-wave2-task4-live-ticking.md` step 9.
> Implementer: JUNIOR developer under 50% restriction. Every structural and
> content decision is fixed below — do not re-decide anything. If a step is
> ambiguous or blocked, STOP and return a question to the caller.

## 0. Scope & Execution Constraints (fixed)

- **Docs-only task.** NO `src/` file may be created, edited, or deleted. No
  Cargo dependency or lockfile change. No `scripts/` change.
- **Container gate:** because no `src/` file is touched, the container gate is
  **NOT required** for this task. The wave's gate evidence is the already-run
  green gate at HEAD `f46cdf1` (see §2.3) — the report cites it, it does not
  re-run it. If — contrary to this plan — any `src/` file ends up modified, the
  gate becomes MANDATORY before any commit (`docker compose -f
  /multi-time-counter/docker-compose.yml run --rm rust sh scripts/dev-checks.sh`
  via the `alpine-vm` MCP, `vm_status` first) and this plan must be returned to
  the caller as amended.
- All editing via the file `edit`/`write` tools with real newlines (no literal
  `\n`). Docs files are exempt from the 200-line code cap but keep them tight.
  Any doc file ending up > 100 lines must include a TOC/index near the top.
- No TODO-file edits (4.6 marks `[DONE]`), no version bump (D10), no CHANGELOG
  entries, no pushes, no branch changes, no merge.

## 1. Preconditions (verify before any edit; STOP on failure)

1. **Branch check (STOP if not met):**
   `git rev-parse --abbrev-ref HEAD` must print `feat/wave2-egui-app-shell-tabs`.
   Anything else → STOP, return the question to the caller.
2. `git status --porcelain`: expect only the untracked/modified plan file for
   this task and gitignored `logs/` output. Read `.gitignore` and confirm
   `logs/` is ignored; never stage `logs/` content.
3. **Gate evidence check (STOP if not met):** the file
   `logs/checks/dev-checks-20261210T145123Z.log` must exist and contain, near
   its end: `PASS fmt-check exit=0`, `PASS check exit=0`, `PASS test exit=0`
   with 144 tests passed / 0 failed, `PASS clippy exit=0`, and the final line
   `ALL CHECKS PASSED`. If the log is missing, unreadable, or does not end in
   `ALL CHECKS PASSED`, do NOT write the gate-evidence section from memory —
   STOP and ask the caller for the correct evidence. Never re-run the gate to
   "check" it (not needed; docs-only task).
4. Confirm `docs/egui-ui-conventions.md` does not exist yet, and
   `.kilo/plans/20261209-wave2-consolidated-frontend-verification.md` does not
   exist yet (both are created by this task).

## 2. Deliverables Overview

| # | Deliverable | Path | Action |
|---|---|---|---|
| A | Consolidated wave 4.5a verification report | `.kilo/plans/20261209-wave2-consolidated-frontend-verification.md` | new file |
| B | Project structure doc review/extend | `.agent/project-structure.md` | extend only |
| C | Architecture doc review/extend | `.agent/project-info/architecture.md` | extend only |
| D | egui UI conventions for future waves | `docs/egui-ui-conventions.md` | new file |
| E | README accuracy check | `README.md` | check only, no edit |

Note on placement: the caller explicitly directed the consolidated report into
`.kilo/plans/` (same location as the four existing per-task 4.5a reports). This
is caller-sanctioned and overrides the default markdown-file ownership rule for
this one artifact.

## 3. Step 1 — Deliverable A: Consolidated 4.5a Wave Verification Report

Create `.kilo/plans/20261209-wave2-consolidated-frontend-verification.md`.
Title: `# Wave 2 Consolidated Front-end Verification Report (4.5a — Tasks 1–4)`.
Include a short TOC/index after the header (the file will exceed 100 lines).

### 3.1 Header block (verbatim content requirements)

- Baseline: the 4.1a spec path; covers Wave 2 UI Tasks 1–4 (V1–V17 + V19 for
  the whole wave; V18 = gate evidence).
- Method statement: consolidated from the four per-task static-source 4.5a
  reports; no Windows GUI was launched anywhere in the wave — every runtime
  behavior is source/unit-verified, and visual/runtime confirmation is an
  explicit operator checklist (§3.6).
- Reviewed HEAD: `f46cdf1` on `feat/wave2-egui-app-shell-tabs`.
- Gate evidence: green container gate at HEAD `f46cdf1` — exit 0,
  `ALL CHECKS PASSED` (fmt-check, check, test, clippy), 144 tests passed /
  0 failed, log `logs/checks/dev-checks-20261210T145123Z.log` (caller-supplied
  HEAD rerun, verified in precondition §1.3).

### 3.2 Final V1–V19 verdict table (the core of the report)

One row per item with columns: **ID | Item | Final verdict | Consolidated evidence | Manual check (if any)**.
Use the per-task reports as the evidence source; the verdicts below are FIXED.
File:line references are from the reviewed HEAD — re-verify each against the
actual files before writing it into the report.

| ID | Final verdict | Consolidated evidence | Manual check |
|---|---|---|---|
| V1 Window | MET | `src/main.rs:8-22` (`APP_NAME`, `with_title`, `with_resizable(true)`, single `run_native`); Wave 0 placeholder removed | Operator: one window titled TempusDeck, resizable, closes cleanly |
| V2 Modules | MET | Final `src/app/` set is 11 files — the spec's 8 plus sanctioned additions `boot_error.rs` (Task 1 Q1 extraction) and `app_state_tests.rs` / `app_state_ticking_tests.rs` (`#[path]` test splits, T3-D14/T4-D5); `lib.rs` declares `pub mod app`; re-verify current line counts (all ≤ 200) with a real count | — |
| V3 Data dir | MET | `src/app/data_dir.rs` (pure injected resolver, `create_dir_all`, `DATABASE_FILE_NAME`), boot join/open at `src/app/tempus_deck_app.rs:28-31` | Operator: `%APPDATA%\TempusDeck\tempusdeck.sqlite3` created on first run |
| V4 Timezone | MET | `iana-time-zone` in `Cargo.toml`; single boot read `src/app/tempus_deck_app.rs:33`; stored in `AppState`; propagated to every `TimerStartRequest` (`src/app/app_state.rs:84`) | — |
| V5 Tabs | MET (static) | `src/app/tabs.rs:15-30,50-68` (three variants, single-sourced labels, selector row); default `Tab::Running` (`src/app/tempus_deck_app.rs:42`) | Operator: selector works with mouse/keyboard |
| V6 Running tab | MET | `src/app/tabs.rs:70-110` (running before paused, ascending id, `TimerCard` per timer, empty state `No active timers.`) | Operator: mixed running/paused cards appear in order |
| V7 History tab | MET | `src/app/tabs.rs:112-121`, `src/app/timer_card.rs:52-66` (`Stopped: <ISO>`), zero buttons for Stopped (`timer_card.rs:78`) | Operator: stopped cards render name/stop ISO/final elapsed, no buttons |
| V8 Settings tab | MET | `src/app/tabs.rs:123-126` (heading + placeholder label only) | — |
| V9 New timer | MET | `src/app/tabs.rs:78-85` (Running-only button); `src/app/app_state.rs:80-92` (`Timer::start`, name/comment/rate/offset all unset, `save`, `reload_from_db`); tests `src/app/app_state_tests.rs:80-106` | Operator: one click → one new Running card |
| V10 Default name | MET | Unnamed creation ⇒ `display_name()` renders the ISO start date/time (`src/app/timer_card.rs:37-39`) | Operator: new card name equals its Started ISO value |
| V11 Card content | MET | `src/app/timer_card.rs:37-65`: name, full `HH:MM:SS` via `SegmentVisibility::all_visible()`, `--:--:--` error fallback, `Started: <ISO>` for Running/Paused | Operator: readout/label present on every active card |
| V12 Buttons per state | MET | `src/app/timer_card.rs:68-80`: Running → Pause+Stop; Paused → Resume+Stop; Stopped → none; full-word labels (lines 93-99) | Operator: button sets match the state table |
| V13 Debounce | MET (source/unit) | `src/app/debounce.rs:11,47-70` (`BUTTON_DEBOUNCE_MS = 300`, per-`(id, action)` keys, independent creation gate, injected test clock, inline tests 73-139); usage `timer_card.rs:82-90` and `tabs.rs:78-85` | Operator: clicked button shows disabled feedback; second activation within 300 ms does nothing; re-enables ~300 ms later while a timer runs |
| V14 No direct DB writes | MET | No `Connection`/SQL in `tabs.rs`/`timer_card.rs`; boot-only open in `tempus_deck_app.rs:30-32`; all writes via `AppState` → `TimerRepository` (`app_state.rs:89,98`) | — |
| V15 Live tick | MET (structure) + operator-pending | One `request_repaint_after` call site, post-drain, gated by `has_running_timers()` (`src/app/tempus_deck_app.rs:85-91`, `TICK_INTERVAL_MS = 250` at line 18); per-frame `now_unix()` display read (line 69) | Operator item 1 of §3.6 |
| V16 Paused frozen | MET (structure) + operator-pending | `src/domain/elapsed.rs` freezes Paused at last event; predicate excludes paused/stopped/empty (`src/app/app_state.rs:72-74`; tests `app_state_ticking_tests.rs:22-74`) | Operator items 2–3 of §3.6 |
| V17 egui-free logic | MET | `app_state.rs` imports no egui (in-memory SQLite tests via `#[path]`); `debounce.rs` egui-free with inline tests; egui files contain rendering/delegation only | — |
| V18 Gate | MET | `ALL CHECKS PASSED`, exit 0, 144/0 tests, at HEAD `f46cdf1`, log `logs/checks/dev-checks-20261210T145123Z.log` | — |
| V19 Styling | MET (static) | Default egui theme; cards as `Frame::group` + 8 px spacing (`timer_card.rs:15,27-35`); no theme/font/color overrides anywhere in `src/app/` | Operator: separation/labels legible under the default theme |

Rules for the table: keep verdict vocabulary exactly `MET`,
`MET (structure) + operator-pending`, `MET (static)`, `MET (source/unit)` as
shown — do not invent new verdict levels; every row must cite file:line
evidence re-checked against the code; rows marked operator-pending must carry
the exact §3.6 item in the Manual check column.

### 3.3 Per-task report summary

Short section (one compact paragraph or mini-table per task): Task 1 (PASS,
4 MET / 3 PARTIAL / 12 later-task, issues Q1 file-split → resolved,
Q2 APPDATA policy), Task 2 (PASS, issues: scroll-region observation → resolved
in Task 3), Task 3 (STATIC PASS, 10 MET / 2 deferred to Task 4, gate rerun
later satisfied), Task 4 (STATIC PASS, V15/V16 structure MET, operator list
issued). Cite each source report by path.

### 3.4 Issues register

| ID | Origin | Summary | Status | Disposition |
|---|---|---|---|---|
| Q1 | Task 4 report §3 | Paused-only Stop may leave a stale card until the next interaction (no follow-up repaint when the post-drain state has no Running timers). NOT runtime-reproduced. | **OPEN — ESCALATED** | Must NOT be fixed silently. Escalate to the caller: any fix requires a planner-approved amendment (one interaction-driven `ctx.request_repaint()` after a successful drain, preserving the no-idle-repaint rule) + full gate. The §3.6 operator check exists to reproduce it. |
| Q2 | Task 1 report §3 | Missing/blank Windows `APPDATA` falls back to the launch directory (matches the approved Task 1 plan, diverges from spec wording). | OPEN — policy clarification deferred to a later wave/planner | Record only; no code change in Task 5. |
| Scroll region | Task 2 report §3 | Long lists lacked a scroll area. | RESOLVED | `egui::ScrollArea` around Running/History lists landed in Task 3 (`tabs.rs:73-75,114-120`). |
| Debounce runtime visibility | Task 3 report §4 Q1 | Disabled-state feedback and idle re-enable need runtime confirmation. | FOLDED into §3.6 operator checks | Record only. |
| Clippy `--all-targets` gap | Wave tooling observation | `scripts/dev-checks.sh:45` runs `cargo clippy --locked -- -D warnings` WITHOUT `--all-targets`, so `#[cfg(test)]` code is not linted. | OPEN — known gap, **do not fix in this task** | Recorded in the issues register AND as a "Known gaps" note in `docs/egui-ui-conventions.md` (§7). Any change to `scripts/dev-checks.sh` is out of scope. |

### 3.5 Out-of-scope / deferred table (verbatim scope)

| Feature | Wave |
|---|---|
| Info window (second window, name/comment editing, pause/resume event list) | Wave 3 |
| Backdating input (initial time before start) | Wave 3 |
| Exit-confirm dialog, crash-checkpoint restore prompt | Wave 4 |
| Settings tab content (segment visibility, layout, exit behavior, rate defaults) | Wave 5 |
| Vertical/horizontal layout switching | Wave 5 |
| Hourly-rate UI on cards (rate display + live total) | Later wave |
| History search/filter/deletion | Future |
| README "Status & Roadmap" refresh (see §6) | Wave 6 docs pass |

### 3.6 Operator manual-validation checklist (required section)

Exactly this list, as numbered items (combines Task 4 plan step 9's five
items + the escalated Q1 reproduction):

1. Click "New timer" and leave the window idle — the running card's HH:MM:SS
   readout advances by itself about every second (250 ms repaint cadence; no
   mouse input).
2. Pause it — the readout freezes at the pause value and does not advance while
   the window stays idle. Resume — ticking restarts.
3. With only paused/stopped timers or no timers, leave the window untouched —
   no readout changes and no recurring repaint/CPU/GPU wake; the UI redraws
   only on interaction.
4. Debounce: a just-clicked button re-enables by itself ~300 ms later — but
   ONLY while at least one timer is Running; in a paused-only/empty state the
   re-enable becomes visible on the next user interaction.
5. Q1 reproduction check (escalated issue): paused-only session → click Stop
   once → leave idle → the card disappears and the timer appears in History
   WITHOUT further interaction. Repeat by pausing the last Running timer and
   stopping it, again leaving the window idle. If the stale card reproduces,
   report it to the caller — do not patch it in this task.

### 3.7 Final disposition paragraph

State: every Wave 2 front-end behavior item (V1–V17, V19) is MET by
static/source/unit evidence or pending operator visual validation; V18 green
at HEAD `f46cdf1`; no Wave 2 UI behavior remains unimplemented; runtime Windows
validation is consolidated in §3.6; Q1 remains open and escalated.

## 4. Step 2 — Deliverable B: `.agent/project-structure.md` (extend only)

The file already reflects the final `app/` map (f46cdf1 updated it). REVIEW,
then make only the edits below — no rewrites, no duplication:

1. Line 8 (`app/` summary): replace the per-task progress phrasing
   "(Wave 2 Task 1: boot wiring, state; Task 2: tab skeleton; Task 3: timer
   cards, debounce, state operations; Task 4: live ticking via repaint-on-tick)"
   with a final-state phrasing, e.g.
   `app/ - egui application shell (Wave 2 complete: boot wiring, app state, tabs, timer cards, debounce, boot errors, live ticking)`.
2. Lines 9–19: verify each per-file description against the actual code (the
   descriptions are currently accurate; fix ONLY factual drift found during
   review, e.g. wrong line-count claims — none are present, so expect NO edits
   in this range).
3. Line 73 (`docs/` entry): after creating `docs/egui-ui-conventions.md`,
   move `egui UI conventions note` out of "planned:" into the real list:
   `docs/ - Documentation files (build.md, egui-ui-conventions.md, how-to-set-up-git.md, how-to-write-todo-files.md; planned: build-windows.md Wave 6, operator-validation.md Wave 6)`.
   (Keep the file list alphabetical; keep the Wave 6 planned items.)
4. Do NOT touch any other line (domain/, time/, persistence/, root files stay
   as-is).

## 5. Step 3 — Deliverable C: `.agent/project-info/architecture.md` (extend only)

1. **Status block (lines 3–9):** update from "Wave 2 in progress" to the
   final Wave 2 state: domain, time, persistence, and the `app/` egui shell
   are implemented and unit-tested (shell, three tabs, timer cards with
   state-valid debounced actions, live ticking via running-only repaint);
   `settings/`, the crash-checkpoint scheduler, and Windows packaging remain
   planned. Keep it ≤ 6 lines.
2. **Module Map `app/` bullet (lines 42–56):** change "(in progress, Wave 2)"
   to "(implemented, Wave 2)". The descriptive content is accurate against the
   code — verify each claim, fix only factual drift; do not rewrite the bullet.
3. **Data Flow item 4 (lines 70–75):** remove the per-task progress language
   ("shell wired in Wave 2 Task 1... from Task 3... (Task 4)") and state the
   final behavior in present tense: UI reads in-memory `AppState` lists every
   frame; button clicks queue `TabAction`s drained by the shell after
   rendering; frames self-schedule a 250 ms repaint only while a timer runs.
4. **Working Notes section (end of file):** append exactly these four bullets
   (tighten wording, do not exceed one bullet each):
   - Repaint cadence rule: one `request_repaint_after(TICK_INTERVAL_MS)` call
     site, positioned after the action drain, requested only while
     `AppState::has_running_timers()`; paused/stopped/empty frames request no
     repaint.
   - Debounce rule: `DebounceClock` gates every click — keyed per
     (timer id, action) plus an independent creation gate, 300 ms window;
     pattern: check `allow` → render enabled/disabled → on click `mark_used`
     then queue the action.
   - No per-frame DB reads: repositories are queried only at boot and on
     `reload_from_db()` after state changes or error recovery; frames read
     in-memory lists only.
   - Clock discipline: one `now_unix()` display read per frame plus one per
     drained action; `clock.rs` remains the sole `SystemTime::now()` call site.
5. Do NOT touch Boundary Rules / Critical Paths / the other Working Notes
   bullets.

## 6. Step 4 — Deliverable D: `docs/egui-ui-conventions.md` (new)

Create the file. Target ~90–130 lines; include a TOC right after the intro
(it will exceed 100 lines). Sections and fixed content:

1. **Purpose** — conventions for future egui waves (3–6), derived from Wave 2;
   points to `architecture.md` and the 4.1a spec for the full rationale.
2. **TOC**.
3. **Tab structure** — tabs live in `src/app/tabs.rs` (`Tab` enum, labels
   single-sourced from `Tab::label()`); selector row rendered OUTSIDE any
   scroll region; tab content = heading + optional action + vertical
   `ScrollArea` list; Wave 5 layout switching must re-render the same content,
   not fork it.
4. **TimerCard composition** — one card component for all states; top-to-bottom
   name → live elapsed → timestamp → buttons; cards separated with
   `egui::Frame::group(ui.style())` + 8 px spacing; buttons are STATE-VALID
   only via an exact `TimerState` match (no Start button — creation IS start);
   card is a param object (`TimerCard`) per the max-args rule; name is
   display-only until the Wave 3 info window.
5. **Debounce (`DebounceClock`)** — 300 ms (`BUTTON_DEBOUNCE_MS`), keyed per
   (timer id, action) plus an independent creation gate; the mandatory pattern:
   check `allow`/`allow_creation` → render with `ui.add_enabled` → on click
   `mark_used`/`mark_creation_used` → queue the action (never apply inline);
   egui-free with an injected `Instant` clock for unit tests.
6. **Repaint cadence rule** — repaint only while running timers exist
   (`AppState::has_running_timers()`); a single `request_repaint_after` call
   site at `TICK_INTERVAL_MS` (250 ms), placed AFTER the action drain; never
   add periodic repaints for paused/stopped/empty frames.
7. **Immediate-mode data flow** — state lives in `AppState` (egui-free); UI
   files are thin renderers; user actions are queued as `TabAction` and drained
   by the shell after rendering; NO direct DB writes from UI code; NO per-frame
   DB reads (DB access only at boot + `reload_from_db`); one `now_unix()`
   display read per frame; error policy: no-op + defensive reload, no logging
   dependency.
8. **Test placement** — egui-free logic (state, debounce) carries its own tests
   (inline `#[cfg(test)]` or `#[path]` split files, in-memory SQLite like
   `persistence/tests/`); rendering files stay thin and untested; every `src/`
   change passes the container gate.
9. **Known gaps / observations** — (a) `scripts/dev-checks.sh` runs clippy
   WITHOUT `--all-targets`, so test code is not linted; known gap recorded for
   a future wave — do not fix ad hoc in a UI task; (b) the paused-only
   stale-frame risk (Q1, escalated — see the consolidated report's issues
   register).

## 7. Step 5 — README check (no edit)

1. Read `README.md` lines ~133–145 and ~176–180. Both stale notes remain:
   line ~141 "planning-stage draft until Wave 0/1" and the Status section's
   "the app implementation is not started".
2. Decision (FIXED): do NOT edit README.md in Task 5. Rationale to record in
   the consolidated report's deferred table (§3.5): both stale notes are
   already recorded deferred items (Wave 1 decision + context.md "Known
   deferred items"); the roadmap refresh belongs to the Wave 6 docs pass and
   the wave-close context refresh (planner-owned). Write the finding into the
   report only.

## 8. Step 6 — Quality / accuracy checks

1. **Docs accuracy vs code:** for every file:line reference written into the
   consolidated report and conventions doc, open the cited file and confirm
   the claim (symbol names, constants, call sites). No claim may cite a line
   that does not contain it.
2. Line-count check: run a real line count on all 11 `src/app/` files +
   `src/main.rs`; use those numbers in the report's V2 row.
3. Markdown basics: headings hierarchy correct; every table row has matching
   column count (tables render); no literal `\n` in content; no HTML.
4. Consistency: the four Working Notes bullets in architecture.md, the
   conventions doc's rules, and the report's verdicts must agree with each
   other (same numbers: 300 ms, 250 ms, same file paths).
5. Confirm nothing under `src/` changed: `git status --porcelain` shows no
   `src/` entries.

## 9. Step 7 — Git commits (one per deliverable)

Rules: stage ONLY the files listed per commit (never `logs/`, never `src/`);
after each commit `git status --porcelain` must show clean except gitignored
`logs/` and any still-uncommitted plan file. No pushes.

| # | Files | Message |
|---|---|---|
| C0 (optional, only if this plan file is still untracked — caller decides by precedent) | `.kilo/plans/20261209-wave2-task5-verification-docs.md` | `docs(wave2): add Wave 2 Task 5 verification-docs plan` |
| C1 | `.kilo/plans/20261209-wave2-consolidated-frontend-verification.md` | `docs(wave2): add consolidated front-end verification report` |
| C2 | `.agent/project-structure.md`, `.agent/project-info/architecture.md` | `docs(wave2): finalize app shell structure and architecture docs` |
| C3 | `docs/egui-ui-conventions.md` | `docs(wave2): add egui UI conventions for future waves` |

## 10. Acceptance Criteria

1. All four deliverable files exist with the content specified in §3–§6; the
   consolidated report covers V1–V19 with final verdicts, per-task summary,
   issues register (Q1 escalated, clippy gap recorded), gate evidence at
   `f46cdf1` / log `dev-checks-20261210T145123Z.log` / 144-0 tests, deferred
   table, and the exact 5+1 operator checklist.
2. `project-structure.md` and `architecture.md` contain no Wave 2
   "in progress" language for `app/`, no duplicate of prior f46cdf1 content,
   and the four new Working Notes bullets.
3. `docs/egui-ui-conventions.md` exists with the nine sections incl. TOC and
   the clippy-gap observation.
4. README.md untouched; TODO file untouched; `src/` untouched; no gate run
   performed (or, if one was forced by an out-of-plan `src/` touch, it is
   green and reported).
5. Three (or four with C0) commits on `feat/wave2-egui-app-shell-tabs` with
   the exact messages above; tree clean except gitignored `logs/`.

## 11. Explicit Out of Scope (do NOT touch)

- `.agent/project-info/context.md` refresh (workflow closing step,
  planner-owned).
- TODO file `[DONE]` marking (4.6) and TODO rename (workflow step 5).
- Merge, push, branch changes; version bump; CHANGELOG (stays empty until
  Wave 6).
- Fixing Q1 (paused-only stale frame) — escalate, never patch silently.
- `scripts/dev-checks.sh` (clippy `--all-targets` gap is recorded, not fixed).
- Any `src/` file; `Cargo.toml` / `Cargo.lock`; `Dockerfile` /
  `docker-compose.yml`.

## 12. Stop / Escalate Rules

- Wrong branch, missing/invalid gate log, or any instruction conflict → STOP
  and return the question to the caller.
- If, while verifying docs accuracy, a code fact contradicts a fixed verdict
  above (e.g. a cited line no longer matches) → STOP; do not adjust verdicts
  yourself — return the discrepancy to the caller.
- VM/Docker problems: irrelevant to this task unless the caller orders a gate
  rerun; do not start the container for docs-only work.
