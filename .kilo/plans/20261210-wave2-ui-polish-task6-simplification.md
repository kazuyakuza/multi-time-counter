# Wave 2 Task 6 — Docs Simplification Plan (4.3 review outcome)

> Scope: the Task 6 docs artifacts only (`69d4d4b` spec revision, `5d22a19`
> consolidated report, `c38736e` conventions + architecture). No `src/` change,
> no content/accuracy change, no structural change — the plan-pinned section
> structures stay untouched. Implementer: JUNIOR under 50% restriction; execute
> exactly the one step below, verbatim. STOP and return a question on any
> mismatch.

## Findings

1. **[FIX REQUIRED — consistency] `.agent/project-info/architecture.md` lines
   68–72 still carry the 3-space continuation indent inside the
   `- \`app/\` (implemented, Wave 2)` bullet**, while the rest of that bullet
   (lines 47–67) uses the 2-space indent. Task 6 plan §8.1 normalized exactly
   this defect for lines 58–62 but its range stopped short of the bullet tail.
   Whitespace-only completion; words identical. This is the only genuine
   simplification value found.
2. **[NO ACTION — rule compliance verified] TOC rule (>100 lines):** the
   consolidated report (130) has its Contents line (`:3`),
   `docs/egui-ui-conventions.md` (186) has §2 Contents listing all sections
   with valid anchors, `.agent/project-info/architecture.md` (137) has the
   Contents line (`:10`) — all compliant. The spec file (700) has no TOC, but
   it is a plan artifact whose baseline (301 lines) predates the rule check,
   its structure is plan-pinned (baseline §§1–9 + revision R0–R7) and editing
   an approved normative spec requires a planner decision, not a 4.3 fix.
3. **[NO ACTION — intentional duplication, plan-mandated; do NOT touch]**
   - Cross-file restatements of the style/hierarchy/sizing/ordering rules in
     the spec revision (normative source), conventions §3–§4/§10–§11
     (implementer reference, already cross-referencing the spec), architecture
     Working Notes (agent-summary scope) and the report (point-in-time audit
     evidence): fixed verbatim by Task 6 plan §3.2/§3.4/§6.2/§6.4/§8; matches
     the Task 5 simplification adjudication
     (`.kilo/plans/20261209-wave2-task5-simplification.md` §3).
   - Report §1 gate-evidence bullet vs §2 V18 row: both fixed by plan
     §3.1/§3.2; the report is an immutable audit artifact — do NOT edit it
     for style.
   - Conventions §6 vs §9 dual Q1 references: plan §6.3 Edit C mandated
     updating BOTH occurrences.
4. **[NO ACTION — consistency verified, no contradictions or stale phrasing]**
   All shared facts agree across the four files: 300 ms debounce, 250 ms
   repaint, 8 px section / 12 px inter-card spacing, floors (480, 320),
   content width 560, text sizes 18/24/16/14/18/32, log citations
   (`157 passed; 0 failed` at `logs/checks/dev-checks-20261210T211436Z.log:450`,
   `ALL CHECKS PASSED` at `:468` — both re-verified). Q1 references already
   point to the new consolidated report path. The `(250ms)` spacing variant at
   architecture `:66` is inside plan-pinned bullet wording — leave unchanged.
   `.agent/project-info/context.md` still cites the old 20261209 report path:
   context.md is outside Task 6 scope (planner closing step) — report to the
   caller, do not edit.

## Step 1 — Dedent architecture.md bullet tail to the 2-space continuation

In `.agent/project-info/architecture.md`, lines **68–72** (the block starting
`   (\`clock.rs\`; click gates ...`): remove exactly ONE leading space from each
of the five lines so each starts with 2 spaces, matching lines 63–67. Words and
line breaks unchanged; file stays 137 lines.

Use the `edit` tool with REAL newlines (not `\n` escapes) in both parameters.

- oldString — exactly these 5 lines, each starting with THREE spaces (current
  file state, lines 68–72):

  ```text
     (`clock.rs`; click gates use `debounce.rs`'s `Instant`, injectable in tests) and
     data-dir resolution (`data_dir.rs`); `window_sizing.rs` (egui-free) estimates the
     launch window size from the timer-list content (constants in `style.rs`), and the
     shell applies a one-shot first-frame fit. Planned: info window (Wave 3), dialogs —
     exit confirm and crash restore prompt (Wave 4), layout switching (Wave 5).
  ```

- newString — the SAME 5 words/line breaks with each line starting with TWO
  spaces instead of three (i.e. oldString with exactly one leading space removed
  from the start of each of the 5 lines). No other character changes.

Sanity gate before editing: `git grep -nP "^ {3,}\S" --
.agent/project-info/architecture.md` must list the five lines 68–72 plus the
untouched legitimate matches at lines 22–42 and 80–88 (sub-bullet / ordered-list
continuations — MUST NOT be modified). If line 68 does not match the first line
of oldString above, STOP.

## Acceptance checks (run after the step)

1. `git diff --ignore-all-space -- .agent/project-info/architecture.md` →
   EMPTY (proves whitespace-only change).
2. `git diff --stat` shows ONLY `.agent/project-info/architecture.md`,
   5 insertions / 5 deletions; line count still 137
   (`(Get-Content ...).Count`).
3. `git grep -nP "^ {3,}\S" -- .agent/project-info/architecture.md` returns no
   match for the words `clock.rs`; click gates` / `data-dir resolution` /
   `launch window size` / `shell applies a one-shot` / `exit confirm and crash`;
   matches at lines 22–42 and 80–88 remain unchanged.
4. No `src/` entry in `git status --porcelain`.

## Commit (single)

Stage only `.agent/project-info/architecture.md` (never `git add -A`; `logs/`
and `.agent/project-structure.md` untouched). Message:
`docs(wave2): finish app-bullet continuation indent normalization`.
No push; no gate run (markdown-only, no `src/` change).

## Explicitly out of scope

- Editing the consolidated report (audit artifact) or the committed spec
  revision (normative, plan-pinned; any change needs a planner amendment).
- Restructuring/condensing the architecture `app/` bullet into sub-bullets,
  splitting conventions sections, or cross-referencing away plan-mandated
  restatements (all would alter plan-pinned content).
- `.agent/project-info/context.md` old-report path (planner closing step).
- `README.md` stale notes (Wave 6 docs pass, already registered), TODO files,
  `scripts/`, any `src/` file.
