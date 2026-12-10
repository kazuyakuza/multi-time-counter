# Wave 2 Task 5 — Docs Simplification Plan (4.3 review outcome)

> Scope: the four Task 5 docs artifacts only (`93c026b`, `df5e286`, `d5d4ba0`).
> No `src/` change, no accuracy change, no structural change — the plan's
> fixed section structures stay untouched. Implementer: JUNIOR under 50%
> restriction; execute exactly the two steps below, verbatim. STOP and return
> a question on any mismatch.

## Findings

1. **[FIX REQUIRED — rule compliance] `architecture.md` exceeds 100 lines
   (110) and has no TOC/index.** Task 5 plan §0 binds every delivered doc:
   "Any doc file ending up > 100 lines must include a TOC/index near the
   top." The file was 92 lines before `df5e286`; the mandated status-block,
   module-map, data-flow and working-notes edits pushed it past the cap.
2. **[FIX — minor noise] `docs/egui-ui-conventions.md` TOC lists itself**
   (`- [2. Contents](#2-contents)`). A table of contents entry pointing at
   the TOC section is redundant.
3. **[NO ACTION — intentional duplication, plan-mandated; do NOT touch]**
   - Repaint/debounce/no-DB-per-frame rules appear in architecture.md
     Working Notes AND `docs/egui-ui-conventions.md` §5–§7: both were fixed
     verbatim by Task 5 plan §5.4 / §6 for different reader scopes. Conventions
     §1 already cross-references architecture.md for rationale.
   - Clippy `--all-targets` gap in the report §4 register AND conventions §9:
     explicitly required by plan §3.4 disposition ("Recorded in the issues
     register AND as a 'Known gaps' note").
   - V18 table row repeating the header gate-evidence line: row content is
     fixed by plan §3.2.
   - Report §5 README paragraph: finding required by plan §7.
   - Architecture `app/` bullet per-task tags ("Task 3", "Task 4"): plan
     §5.2 forbids rewriting the bullet.
4. **[NO ACTION] Duplication/consistency otherwise clean:** the three numeric
   facts (300 ms, 250 ms, 144/0 tests), file paths, `f46cdf1` HEAD and verdict
   vocabulary agree across all four files; the report uses cross-references
   ("Operator item N of §6") instead of restating checklist text. Other files
   are ≤ 100 lines (83 / 87 / 91), so no further TOC is required. No stale or
   contradictory phrasing found.

## Step 1 — Add Contents index to `.agent/project-info/architecture.md`

Insert one line after the status blockquote (currently ends
`> truth: \`brief.md\`.`), before the `## Module Map (src/)` heading. The
compact single-line style matches the consolidated report's Contents line.

Use the `edit` tool with:

- oldString:
  `> truth: \`brief.md\`.`
- newString:
  `> truth: \`brief.md\`.` + blank line + the Contents line below:

```
Contents: [Module Map](#module-map-src) · [Data Flow](#data-flow) · [Boundary Rules](#boundary-rules) · [Critical Paths](#critical-paths) · [Working Notes](#working-notes-for-ai-agents)
```

Result: file becomes 112 lines, index near the top, no content reworded, no
heading renamed, anchors match the existing `##` headings exactly. Do not
modify any other line of this file.

## Step 2 — Remove self-entry from `docs/egui-ui-conventions.md` TOC

Delete exactly one line (current line 15):

```
- [2. Contents](#2-contents)
```

Use the `edit` tool: oldString =
`- [1. Purpose](#1-purpose)\n- [2. Contents](#2-contents)\n- [3. Tab structure](#3-tab-structure)`
(newlines are real newlines in the edit), newString =
`- [1. Purpose](#1-purpose)\n- [3. Tab structure](#3-tab-structure)`
(real newlines). Section numbering stays as-is (`## 2. Contents` keeps its
number; renumbering sections is out of scope). Result: file becomes 90 lines.
Do not modify any other line of this file.

## Acceptance checks (run after both steps)

1. `.agent/project-info/architecture.md`: a `Contents:` line sits between the
   status blockquote and `## Module Map (src/)`; all five links match the
   existing headings.
2. `docs/egui-ui-conventions.md`: TOC has 8 entries, none named "Contents".
3. `git diff --stat` shows ONLY these two files, ~1 insertion and ~1
   deletion each; no `src/` entry in `git status --porcelain`.
4. No wording change anywhere else in the four Task 5 artifacts.

## Commit (single)

Stage only the two files above; never `logs/`. Message:
`docs(wave2): add architecture doc index and tidy conventions TOC`.
No push; no gate run (markdown-only change).

## Explicitly out of scope

- Restructuring/merging any plan-fixed section (report §1–§7, conventions
  §1–§9, architecture sections, project-structure entries).
- Condensing the cross-file rule restatements (plan-mandated; would require a
  planner amendment).
- `README.md`, TODO files, `scripts/`, any `src/` file.
- Heading-level style of `project-structure.md` (pre-existing H1 sections;
  outside Task 5 deliverables and plan §4 forbade touching other lines).
