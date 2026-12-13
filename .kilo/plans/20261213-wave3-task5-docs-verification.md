# Implementation Plan — Wave 3 Task 5: Docs update + final verification (Cycle D, sub-step 4.1b)

> **Source TODO:** `.agent/todos/20261209/20261209-todo-5-wave3-timer-lifecycle-ui.md`, **Task 5** (last unchecked task; Tasks 1–4 are `[DONE]`).
> **Spec authority:** `.kilo/plans/20261213-wave3-consolidated-frontend-spec.md` §6 (Task 5 consolidated verification and completion criteria).
> **Branch:** `feat/wave3-timer-lifecycle-ui` (stay on it; no merge, no push).
> **Scope guard:** DOCS + verification ONLY. No `src/` change, no dependency, no schema change, no Q1 repair, no harness redesign, no TODO `[DONE]` marking, no push.

---

## 0. Preflight (read-only)

1. Read `.agent/todos/20261209/20261209-todo-5-wave3-timer-lifecycle-ui.md` (Task 5 wording: front-end spec 4.1a done; front-end verification report 4.5a is a LATER separate sub-step — do not create it here; container harness pass; update `.agent/project-structure.md` and `architecture.md` as needed).
2. Read `.kilo/plans/20261213-wave3-consolidated-frontend-spec.md` §6 (docs currency + fresh gate criteria).
3. Confirm branch: `git branch --show-current` → expect `feat/wave3-timer-lifecycle-ui`. If not, STOP and return a question to the caller.
4. Confirm working tree state: `git status --short` → expect ONLY `?? .kilo/plans/20261213-wave3-consolidated-frontend-spec.md` (untracked consolidated spec) plus this plan file `?? .kilo/plans/20261213-wave3-task5-docs-verification.md` once created. No other modified files expected. If more, STOP and return a question to the caller.

---

## 1. Docs drift audit (read-only; record findings)

### 1.1 `src/` tree vs `.agent/project-structure.md`

- Run `git ls-files src` and compare file-by-file against the map.
- **Pre-audited expected result (planner already verified): the map is file-for-file accurate** — every actual `src/**/*.rs` file (incl. `app/info_window_lifecycle_tests.rs`, `app/action_drain.rs`, `app/debounce_tests.rs`, `persistence/tests/timer_details_update_tests.rs`) has a map entry, and no map entry points to a nonexistent file. Only ONE textual refresh is needed (Step 2.1 below: the `app/` folder line's wave-status parenthetical).
- If the implementer's audit finds ANY additional missing/stale entry: STOP, do not improvise edits, return the exact finding to the caller.

### 1.2 `docs/egui-ui-conventions.md`

- Verify-only. Checklist (all expected PASS, no edits):
  1. §3 contains the "Initial-time (backdating) input (Wave 3 Task 1)" bullet and the stable running-list order rule.
  2. §5 contains "Combined creation gate (Wave 3 Task 1)" and `DebounceAction` = `Transition`/`OpenInfo`/`SaveDetails`.
  3. §12 "Info window (`egui::Window`)" exists with R14 body order, stable `("timer_info", timer_id)` identity, explicit debounced Save.
  4. §11 references R19 constants (`INFO_WINDOW_*`, `INFO_COMMENT_ROWS`, `CARD_HEIGHT_ESTIMATE` 208) and spec path `.kilo/plans/20261213-wave3-tasks23-info-window-frontend-spec.md`.
  5. §9's clippy `--all-targets` gap note still matches `scripts/dev-checks.sh` (no `--all-targets` on the clippy line) — confirm by reading the script, do NOT change it.
- **If any item fails: STOP and return the finding to the caller.** The consolidated spec §6.4 authorizes updates "only where that check finds staleness"; the planner's check found none, so no conventions edits are planned. Do not preemptively rewrite.

### 1.3 Other drift found by the planner's audit (to be fixed in Step 2)

- `.agent/project-info/architecture.md`: status blockquote still says "Status (Wave 2 complete)"; the `app/` module-map bullet header says "Wave 2 shell + Wave 3 Tasks 1–3"; one mislabeled "(Task 3)" on the combined creation gate (conventions §5 assigns it to Task 1).
- `.agent/project-info/context.md`: "Current Work Focus" says Wave 2 merged / "Next: Wave 3" / 157 tests; "Immediate Next Steps" items 1–2 are Wave 3-startup text; the "Known open items" list still lists "info window + name/comment editing + backdating input Wave 3" as future work.
- `.agent/project-structure.md`: only the `app/` folder line's wave-status parenthetical (see 2.1).
- `README.md` stale notes are a **Wave 6** item — do NOT touch.

---

## 2. Doc edits (exact, atomic)

All edits use real newline characters (newline-prevention rule). The 200-line rule does not apply to these files. Preserve every other line byte-for-byte.

### 2.1 `.agent/project-structure.md` — one edit (line 8)

Inside the `app/` folder line, replace the parenthetical tail:

- **Old:** `... (Wave 2 complete: app state, tabs, timer cards, debounce, boot errors, live ticking, visual style and window sizing; Wave 3 Task 1 adds the initial-time (backdating) input; Wave 3 Tasks 2–3 add the per-timer info window with name/comment editing (`info_window_state`/`info_window`/`info_window_details`, the extracted `action_drain` and the generalized `DebounceAction` gates); boot wiring lives in `main.rs`)`
- **New:** `... (Wave 2 complete: app state, tabs, timer cards, debounce, boot errors, live ticking, visual style and window sizing; Wave 3 complete: the initial-time (backdating) input, the per-timer info window with name/comment editing (`info_window_state`/`info_window`/`info_window_details`), the extracted `action_drain`, the generalized `DebounceAction` gates and the combined creation gate; boot wiring lives in `main.rs`)`

No other line in this file changes.

### 2.2 `.agent/project-info/architecture.md` — three edits

**Edit A — status blockquote (lines 3–8).** Replace the whole blockquote:

Old:
```
> **Status (Wave 2 complete):** the timer domain model, time helpers, SQLite persistence
> core and the `app/` egui shell are implemented and unit-tested — shell, three tabs
> (Running / History / Settings), timer cards with state-valid debounced actions, and
> live ticking via running-only repaint. The settings module (`settings/`), the
> crash-checkpoint scheduler and Windows packaging remain planned. Scope source of
> truth: `brief.md`.
```

New:
```
> **Status (Wave 3 complete):** the timer domain model, time helpers, SQLite persistence
> core and the `app/` egui shell are implemented and unit-tested — shell, three tabs
> (Running / History / Settings), timer cards with state-valid debounced actions, live
> ticking via running-only repaint, the initial-time (backdating) creation input, and the
> per-timer info window (name/comment editing in every state; all other data readonly,
> especially once stopped). The settings module (`settings/`), the crash-checkpoint
> scheduler and Windows packaging remain planned. Scope source of truth: `brief.md`.
```

**Edit B — `app/` bullet header (line 49).**

- Old: `- `app/` (implemented; Wave 2 shell + Wave 3 Tasks 1–3) — egui shell: boot wiring in `main.rs` (before`
- New: `- `app/` (implemented; Wave 2 shell + Wave 3 Tasks 1–4) — egui shell: boot wiring in `main.rs` (before`

**Edit C — creation-gate label (line 76).** The combined creation gate is Wave 3 Task 1 per `docs/egui-ui-conventions.md` §5:

- Old: `... plus an independent creation gate that disables the` → `three segment editors and "New timer" together (Task 3); ...`
- New: same sentence with `(Task 3)` → `(Task 1)`.

Nothing else in `architecture.md` changes (Working Notes, Data Flow, Boundary Rules were audited and are current).

### 2.3 `.agent/project-info/context.md` — four edits

**Edit A — "Current Work Focus" paragraph (replace lines 3–14's paragraph text):**

Old:
```
Wave 2 **and its UI-polish follow-up** are **implemented, validated and merged**
(2026-12-10, Critical Workflow sessions). `src/app/` now has: eframe app shell
(boot in `main.rs` before `run_native`), three-tab UI, timer cards with bold
name + separator, large 32px monospaced live readout, state-valid buttons with
300 ms debounce, single stable Running list (newest first; pause/resume never
moves a card), History showing both Started and Stopped ISO dates, live ticking
(250 ms repaint, running-only), fit-to-content window sizing (floor + monitor
cap, one-shot first-frame clamp, Wave 5 hook), and GUI-only release launch
(no console window). Container gate green (`ALL CHECKS PASSED`, exit 0,
157 tests); Windows cross-build exit 0. Next: Wave 3.
```

New:
```
Wave 3 (full timer lifecycle UI) Tasks 1–4 are **implemented and gate-validated**
on branch `feat/wave3-timer-lifecycle-ui` (2026-12-13, Critical Workflow Cycle D).
`src/app/` now additionally has: the initial-time (backdating) creation input
(`initial_time_draft.rs` + `initial_time_input.rs`, reset only on successful create),
the per-timer info window (`info_window_state.rs` with `info_window_state_tests.rs`,
`info_window_derived_tests.rs`, `info_window_lifecycle_tests.rs`; thin renderers
`info_window.rs` + `info_window_details.rs`; name/comment editable in every state,
readonly details), the name/comment-only `update_details` persistence path, the
extracted egui-free `ActionDrain` (`action_drain.rs`), generalized debounce keys
(`Transition`/`OpenInfo`/`SaveDetails`) with the combined creation gate disabling the
three editors + `New timer` together, and the R7/R19 style constants with
`CARD_HEIGHT_ESTIMATE` 208. Container gate green (`ALL CHECKS PASSED`, exit 0,
211 tests). Remaining for the wave: Task 5 docs wrap-up (this file), the consolidated
4.5a verification report, operator validation (consolidated spec section 4, OP-1..OP-11,
all PENDING), then merge.
```

**Edit B — add a Wave 3 bullet as the FIRST item under "Recent Changes" (immediately after the `## Recent Changes` heading, before the existing `Wave 2 (branch ...)` bullet):**

```
- Wave 3 (branch `feat/wave3-timer-lifecycle-ui`; Tasks 1–4 `[DONE]` in
  `20261209-todo-5`): backdating creation input; per-timer info window with
  name/comment editing in every state (save via `update_details`, blank normalizes to
  ISO `display_name()` fallback); extracted `ActionDrain`; generalized
  `DebounceAction` keys; combined creation gate; `BUTTON_DEBOUNCE_MS` made private
  (300 ms value unchanged, `61af13c`). Spec/verification/adherence artifacts:
  `.kilo/plans/20261213-wave3-task1-*`, `-tasks23-*`, `-task4-debounce-wiring-*`,
  and the wave-level `20261213-wave3-consolidated-frontend-spec.md`.
```

**Edit C — "Known open items" (line ~59):** delete the trailing clause `; info window + name/comment editing + backdating input Wave 3.` (that work is now done). Keep everything else in that list untouched (Q1 stays OPEN/ESCALATED; README notes stay Wave 6; clippy gap stays recorded).

**Edit D — "Immediate Next Steps" items 1–2 (replace lines 66–71):**

Old items 1–2:
```
1. Operator: test the refreshed exe in `dist/` (rebuilt after UI polish) —
   checklist in `20261210-wave2-ui-polish-consolidated-frontend-verification.md`
   Groups A–D (launch/readability/ordering/history-dates/sizing + V20 no-console).
2. Start a NEW chat session and run the Critical Workflow on the next undone
   wave TODO file (Wave 3; check `.agent/todos/20261209/` — todo-5 is the next
   non-DONE file; todo-1/2/3/4 and 20261210-todo-1 are `-DONE`).
```

New items 1–2:
```
1. Operator: run the consolidated Wave 3 Windows checklist (section 4 of
   `.kilo/plans/20261213-wave3-consolidated-frontend-spec.md`, OP-1..OP-11, all
   currently PENDING) on a cross-built release exe copied to `dist/`.
2. Produce the consolidated 4.5a report
   `.kilo/plans/20261213-wave3-consolidated-frontend-verification.md` (Cycle D
   sub-step after 4.1b), indexing V36–V101 against the three per-task reports.
```

Leave items 3–6 of that list exactly as they are.

---

## 3. Edit verification (before gate)

1. `grep "Wave 2 complete" .agent/project-info/architecture.md` → must return ONLY the new blockquote header `Status (Wave 3 complete)` context (i.e., zero remaining `Status (Wave 2 complete)` matches).
2. `grep -n "Next: Wave 3" .agent/project-info/context.md` → zero matches.
3. `grep -n "157 tests" .agent/project-info/context.md` → zero matches.
4. `grep -n "Wave 3 Tasks 1–3" .agent/project-info/architecture.md` → zero matches.
5. `grep -n "Tasks 1–4" .agent/project-info/architecture.md` → one match (Edit B).
6. `grep -n "info window + name/comment editing + backdating input Wave 3" .agent/project-info/context.md` → zero matches.
7. `git diff --stat` → expect exactly three modified files: `.agent/project-info/architecture.md`, `.agent/project-info/context.md`, `.agent/project-structure.md`. Confirm no `src/` file is touched.
8. Re-read each edited region once to confirm real newlines and no stray `\n` literals.

---

## 4. Final container gate (fresh, after doc edits)

- Host has **no Cargo** — all Rust/Cargo commands run inside the Docker container on the Alpine VM via the `alpine-vm` MCP. Never run cargo on the Windows host.
- Call `alpine-vm_vm_status` FIRST. If the VM is not running/SSH-reachable, STOP and report.
- Then run exactly (single `alpine-vm_vm_run_command` call, `timeoutMs` ≥ 1200000):

```
docker compose -f /multi-time-counter/docker-compose.yml run --rm rust sh scripts/dev-checks.sh
```

- **Expected:** exit code `0` (authoritative — cargo stderr capture may be incomplete via the MCP caveat), output containing `ALL CHECKS PASSED`, and test summary lines summing to **211 passed / 0 failed** (fmt-check, cargo check --locked, 211 tests, clippy).
- Record in the final report: exact exit code, the `ALL CHECKS PASSED` line, the test count, and the log path under `logs/checks/` (gitignored; find the newest `dev-checks-*.log`).
- If exit ≠ 0 or the count differs from 211 with a docs-only diff: STOP and return full output to the caller (do not fix source, do not re-run repeatedly).

---

## 5. Git (commit only; PUSH FORBIDDEN)

Before staging, read `.gitignore` and run `git status` (gitignore-compliance rule): ensure `logs/`, `dist/`, `target/`, `node_modules`-like paths are never staged.

**Commit 1 — plans/spec artifacts:**
```
git add .kilo/plans/20261213-wave3-consolidated-frontend-spec.md .kilo/plans/20261213-wave3-task5-docs-verification.md
git commit -m "docs(wave3): add consolidated wave 3 frontend spec and task 5 plan"
```

**Commit 2 — docs updates:**
```
git add .agent/project-structure.md .agent/project-info/architecture.md .agent/project-info/context.md
git commit -m "docs(wave3): update structure, architecture and context for wave 3 completion"
```

- Verify `git status --short` afterwards → clean (no modified/untracked leftovers except gitignored paths).
- Verify `git log --oneline -3` shows the two new commits on top of `05bc196`.
- Do NOT push to any remote (`origin` included) — Task 5 explicitly forbids push; merging happens in a later caller step.
- Do NOT mark Task 5 `[DONE]` in the TODO file — that is a later Critical Workflow step by the caller.

---

## 6. Verification checklist vs TODO Task 5 wording

| TODO Task 5 item | Plan coverage | Expected evidence |
|---|---|---|
| Front-end technical spec (4.1a) before UI implementation | Done in prior sub-steps; untracked consolidated spec committed here (Commit 1) | `.kilo/plans/20261213-wave3-consolidated-frontend-spec.md` tracked |
| Front-end verification report (4.5a) after | Explicitly OUT of this step (later sub-step); Edit D of context.md points to it | Report filename recorded in context.md Immediate Next Steps |
| Container harness must pass | Step 4 | exit 0, `ALL CHECKS PASSED`, 211/211, log path recorded |
| Update `.agent/project-structure.md` as needed | §1.1 audit + Step 2.1 | `app/` line says "Wave 3 complete"; file list unchanged and accurate |
| Update `architecture.md` as needed | Steps 2.2 A/B/C | Blockquote "Wave 3 complete"; bullet header Tasks 1–4; gate label Task 1 |
| Docs consistency (`docs/egui-ui-conventions.md`) | §1.2 verify-only; STOP+report if stale | All 5 checklist items PASS, zero edits |
| No scope creep (spec §6.6) | Scope guard header + §5 exclusions | `git status` clean, no `src/` diff, no push, no TODO marking |

## 7. Final report to caller

Summarize: audit results (structure map accurate / conventions 5/5 PASS), the three docs files edited, edit-verification greps all zero-match, gate exit code + test count + log path, two commit hashes, confirmation that push was NOT performed and TODO was NOT marked. Flag any STOP encountered with the exact evidence.
