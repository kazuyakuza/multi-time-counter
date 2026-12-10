# Task 5 (4.3 Review) — Fix Plan — Wave 2 verification/report + docs

> Produced by the 4.3 code review of Task 5 (docs-only deliverables, commits
> `93c026b`, `df5e286`, `d5d4ba0`). Scope of this fix plan: correct the single
> documentation inaccuracy found during the accuracy spot-check, then re-verify.
> Implementer: JUNIOR (50% restriction) — apply exactly §2; touch nothing else.
> Docs-only. No `src/`, no `Cargo.toml`/`Cargo.lock`, no gate run, no TODO edit,
> no version bump, no CHANGELOG, no `context.md`, no Q1 fix.

## 1. Findings (summary)

All Task 5 plan deliverables are present and pass the accuracy spot-check:

- A (consolidated report): V1–V19 verdict table, per-task summary, issues
  register (Q1 OPEN/ESCALATED + no-silent-fix rule), clippy-gap row, deferred
  table, README check, 5-item operator checklist incl. Q1 paused-only Stop
  reproduction, final disposition — all present.
- B/C (`project-structure.md`, `architecture.md`): extend-only edits correct
  (final-state phrasing, `docs/` list, status block, module-map bullet, data
  flow item 4, four Working Notes bullets). No "in progress" Wave 2 language.
- D (`docs/egui-ui-conventions.md`): 9 sections + TOC, clippy-gap note in §9.
- E (README): untouched; stale-note finding recorded in the report only.

Spot-checked claims matched the source (main.rs, tempus_deck_app.rs,
app_state.rs, tabs.rs, timer_card.rs, debounce.rs, elapsed.rs, lib.rs,
statements.rs `ORDER BY id`, Cargo.toml:10, scripts/dev-checks.sh:45,
README.md:141/179) and all 11 `app/` file line counts in V2.

**One inaccuracy (F1, Minor):** the consolidated report's clippy-gap
disposition cites the conventions doc's "Known gaps" note as **§7**, but that
note lives in **§9** of `docs/egui-ui-conventions.md` (section 7 is
"Immediate-mode data flow"). A future reader following the reference lands on
the wrong section. Root cause: the Task 5 plan §3.4 carries the same "(§7)"
typo, which the report copied verbatim. Fix the deliverable only; the plan is
planner-owned and must not be edited by the implementer.

## 2. Fix F1 — correct the cross-reference in the consolidated report

File: `.kilo/plans/20261209-wave2-consolidated-frontend-verification.md`

In the issues register, the "Clippy `--all-targets` gap" row's **Disposition**
column currently ends with:

```
Recorded in the issues register AND as a "Known gaps" note in `docs/egui-ui-conventions.md` (§7). Any change to `scripts/dev-checks.sh` is out of scope.
```

Change `(§7)` to `(§9)` so the citation matches the conventions doc section
"## 9. Known gaps / observations". Result:

```
Recorded in the issues register AND as a "Known gaps" note in `docs/egui-ui-conventions.md` (§9). Any change to `scripts/dev-checks.sh` is out of scope.
```

Use the `edit` tool with a real-newline, single-occurrence replacement. Do not
change any other character of the row or report.

## 3. Verification (after F1)

1. `grep` the report for `egui-ui-conventions.md` — the only cross-reference
   must read `(§9)`.
2. Open `docs/egui-ui-conventions.md` and confirm `## 9. Known gaps /
   observations` contains the clippy `--all-targets` note.
3. `git status --porcelain` shows only the consolidated report modified (plus
   this review-fixes file and other untracked plan artifacts); no `src/` entry.
4. No gate run required (docs-only).

## 4. Out of scope (do NOT touch)

- `.kilo/plans/20261209-wave2-task5-verification-docs.md` (planner-owned; its
  §3.4 `(§7)` is the source typo — caller/planner may correct it, not this
  fix).
- Any `src/` file, `Cargo.toml`/`Cargo.lock`, `scripts/dev-checks.sh`.
- The TODO file, `context.md`, README.md, CHANGELOG, version.
- Q1 (paused-only stale frame) — remains OPEN/ESCALATED; do not patch.
