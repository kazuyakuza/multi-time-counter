# Task 6 Adherence Fixes — FE-T6-01 Consolidated Checklist Correction (docs-only)

> Origin: **4.5b overall plan adherence** of Task 6
> (`.kilo/plans/20261210-wave2-ui-polish-task6-verification-docs.md`), adjudicating
> **FE-T6-01** from the verification-of-verification report
> (`.kilo/plans/20261210-wave2-ui-polish-task6-frontend-verification.md` §6).
> Drive Critical Workflow step 4.2 for this docs correction only; then 4.3/4.5b
> re-verify. Must be executed **NOW, before 4.6 [DONE] and step 5 (merge/push)** —
> the whole-wave verdict is "CONSOLIDATED HANDOFF CONDITIONAL ON FE-T6-01
> DOCUMENTATION CORRECTION" and step 5 would otherwise publish a defective
> operator handoff artifact to `main`.
>
> Implementer: JUNIOR developer under 50% restriction — execute exactly the steps
> below; do not expand scope; STOP and return a question to the caller on any
> ambiguity or any §0.3 STOP trigger.

## 0. Scope, constraints, STOP rules

### 0.1 What this fix IS

- **Markdown-only correction of ONE file:**
  `.kilo/plans/20261210-wave2-ui-polish-consolidated-frontend-verification.md`
  (130 lines at HEAD `5ad36d7`). Two edit areas: (A) the six misaligned
  "Manual check" cells in §2 plus the three V25–V27 manual-check cells, and
  (B) one new checklist Group D in §7. Nothing else in the file changes.
- **Docs-only ⇒ NO container gate and NO cargo command anywhere.** Markdown
  changes cannot affect the gate; the 157-test evidence at
  `logs/checks/dev-checks-20261210T211436Z.log` (line 450 `157 passed; 0 failed`,
  line 468 `ALL CHECKS PASSED`) remains the current gate evidence.

### 0.2 What this fix is NOT (hard out-of-scope)

- No `src/` change of any kind. No `Cargo.toml`/`Cargo.lock`. No version bump.
  No CHANGELOG. No spec behavior change (`.kilo/plans/20261209-wave2-app-shell-tabs-frontend-spec.md`
  stays untouched — V25–V27 requirements are already correctly specified there).
- No change to §1 (header), §3 (line-count audit), §4 (per-task summary),
  §5 (issues register), §6 (deferred table), §8 (disposition) of the consolidated
  report. FE-T6-01's adjudication record lives in the two verification reports;
  the consolidated report is not amended beyond the sanctioned cells + Group D.
- No edits to `docs/egui-ui-conventions.md`, `.agent/project-structure.md`,
  `.agent/project-info/architecture.md`, README, TODO files, or `context.md`.
- No TODO `[DONE]` marking, no branch rename, no merge, no push (steps 4.6/5
  of the global plan; out of scope here).

### 0.3 STOP triggers (return question to caller; do NOT improvise)

1. `git branch --show-current` is not `feat/wave2-ui-polish`.
2. `git status --short` shows ANY tracked file modified (the tree at HEAD
   `5ad36d7` must be clean except untracked plan artifacts and `.playwright-mcp/`).
3. The target report file is missing or its §2/§7 content does not match the
   "Before" states pinned in §1/§2 below (a prior edit would invalidate the plan).
4. Any instruction below appears impossible or ambiguous.

### 0.4 Environment facts

- Host: Windows, git on host. No Rust/Cargo on host and none needed.
- Use built-in Read/Edit tools for the file edit; use `bash` only for single git
  commands (no `&&` chains). Stage the named file only; never `git add -A`;
  never amend; never push.

## 1. Edit A — §2 "Final V20–V35 verdicts" Manual-check cells

In the §2 table, change ONLY the last-column ("Manual check") cells listed here.
Do NOT touch the ID / Item / Final verdict / Consolidated evidence columns.
Exact before → after per row (before-strings are unique in the file):

| Row ID | Before (column 5) | After (column 5) |
|---|---|---|
| V20 | `Group A1` | `Group B1` |
| V21 | `Group B1` (V21 row) | `Group B2` |
| V22 | `Group B1` (V22 row) | `Group B3` |
| V23 | `Groups B1/B3` | `Groups B3/B4` |
| V24 | `Group B2` (V24 row) | `Groups B3/B4` |
| V25 | `Group C (newest-first incl. close/reopen)` | `Group D1 (newest-first incl. close/reopen)` |
| V26 | `Group C (explicit never-moves-a-card check)` | `Group D2 (explicit never-moves-a-card check)` |
| V27 | `Group C (keep Q1 observation separate)` | `Group D3 (keep Q1 observation separate)` |
| V28 | `Group B2` (V28 row) | `Group B3` |

Disambiguation for the junior implementer: three rows currently say exactly
`Group B1` (V21, V22) and two rows say exactly `Group B2` (V24, V28) — the Edit
tool will report multiple matches. Include enough of the row's "Consolidated
evidence" column text in the old-string to make each match unique (e.g. for V21
include `private \`mod style;\` at \`src/app/mod.rs:14\``; for V22 include
`src/app/tabs.rs:95-105,114`; for V24 include `300 ms in \`src/app/debounce.rs:11,13\``;
for V28 include `no buttons \`:78-90\``). Never use replace-all on `Group B1`,
`Group B2`, or `Group C` substrings.

Rationale (do not add to the file): A1 is the carried ticking check, not the
V20 no-console launch (B1); V21 readability is B2; the hierarchy visuals are B3;
ticking/debounce-on-buttons is B4; V28's timestamps check is inside B3's visual
item. V25–V27 currently point at Group C, which contains only window-sizing and
regression items — a real coverage omission fixed by Group D below.

## 2. Edit B — §7 add "Group D" after Group C (merge without duplication)

Append the following block at the end of §7 (after the current Group C item 5
"Regression pass (V35):" bullet), separated by one blank line, verbatim:

```markdown
**Group D — stable Running-list checks (V25–V27; FE-T6-01 correction, 4.5b):**

1. **D1 / V25 — newest-first, incl. relaunch:** create at least three timers;
   confirm ONE ungrouped Running list with the last-created card at the top
   (creation id descending, no running/paused group headings); close the app and
   reopen it — the same newest-first order must come back from the database
   (persists across relaunch). Ticking during this check is already covered by
   A1 — do not re-verify it here.
2. **D2 / V26 — pause/resume positional stability:** with at least three cards
   in mixed Running/Paused states, Pause a middle card, then Resume it. Confirm
   ONLY its readout (freeze/advance) and buttons change — neither the card
   itself nor any other card moves position. (A2 checks that pausing freezes
   the readout; D2 checks that the POSITION never changes — both are required.)
3. **D3 / V27 — stop membership and survivor order:** Stop a middle card;
   after the next rendered frame it must leave the Running list, appear in
   History, and every surviving active card must keep its previous order. Record
   any delayed disappearance in a paused-only session separately under Q1/A5 —
   do not patch repaint semantics.
```

Merge-without-duplication rules (enforced by the wording above; verify when done):

- Group A, Group B, and Group C items remain byte-identical — no renumbering,
  no rewording, no deletion.
- A5 stays the Q1-specific stale-frame reproduction check; D3 references it
  instead of duplicating it.
- D1 explicitly defers ticking to A1; D2 explicitly distinguishes itself from
  A2's freeze check.
- The §7 heading line and Groups A–C text are untouched; only the new block is
  appended.

## 3. Verification pass (after both edits)

1. Read the full file again and confirm: §2 cells match the "After" column of
   §1 exactly (9 changed cells; all other cells untouched); §7 contains Groups
   A (5 items), B (4 items), C (5 items), D (3 items) in that order; no other
   section gained or lost content; the Contents line at the top is unchanged.
2. Confirm the corrected references are consistent with §7 content:
   B1 = V20 launch, B2 = V21 readability, B3 = V22–V24/V28 visuals, B4 = ticking/
   debounce on real buttons, D1/D2/D3 = V25/V26/V27.
3. `git diff --stat` — exactly ONE path modified:
   `.kilo/plans/20261210-wave2-ui-polish-consolidated-frontend-verification.md`.

## 4. Commit

1. Read `.gitignore` (gitignore-compliance rule) — confirm the target file is
   not ignored (it is tracked and committed; it is not).
2. Stage exactly one file: `git add .kilo/plans/20261210-wave2-ui-polish-consolidated-frontend-verification.md`
3. Verify: `git diff --cached --name-only` → exactly that one path.
4. Commit: `git commit -m "docs(wave2): fix checklist references and add group D (V25-V27)"`
5. Confirm `git status --short` afterwards: no staged changes; untracked entries
   unchanged (plan artifacts + `.playwright-mcp/` only).

## 5. Completion summary to return to the caller

Report: (a) this plan path; (b) branch + new commit hash + subject; (c) the 9
corrected cells and the appended Group D confirmation; (d) explicit statement:
no `src/` change, no gate run (docs-only), no spec/other-doc change, no TODO
[DONE], no merge/push.

---

## Adjudication record (planner — why this fix is required NOW)

Independent inspection of the committed consolidated report at HEAD `5ad36d7`
confirms every FE-T6-01 defect:

- **6 misaligned §2 manual-check references:** V20→"Group A1" (A1 is the ticking
  check; the V20 no-console launch is B1); V21→"Group B1" (readability is B2);
  V22→"Group B1" (hierarchy visuals are B3); V23→"Groups B1/B3" (should be
  B3/B4); V24→"Group B2" (should be B3/B4); V28→"Group B2" (timestamps check is
  in B3).
- **3 missing operator procedures:** V25's "Group C (newest-first incl.
  close/reopen)", V26's "Group C (explicit never-moves-a-card check)" and V27's
  "Group C (keep Q1 observation separate)" reference a Group C that contains
  only window-sizing/regression items (C1–C5); no checklist procedure anywhere
  covers newest-first incl. relaunch, positional stability on pause/resume, or
  normal stop membership/survivor order (A5 covers only the Q1 stale-frame
  hypothesis).
- **Consequence:** the spec's operator execution set (spec line 699: "V20–V28,
  V32's visual cap check, V34, and V35's interactive") requires V25–V27 to be
  operator-executable; the consolidated checklist is the operator handoff and
  the whole-wave 4.5a verdict is conditional on this correction. Deferring past
  4.6 [DONE]/step 5 merge would publish a knowingly incomplete handoff.
- **Fix classification:** docs-only; no gate rerun warranted; no source impact.
