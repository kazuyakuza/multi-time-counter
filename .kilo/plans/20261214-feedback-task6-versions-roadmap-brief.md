# Implementation Plan — Task 6 (20261214 Operator Feedback Batch)

- **Task**: Version policy, Wave 5 TODO update, roadmap file, brief updates
- **TODO (authoritative)**: `.agent/todos/20261214/20261214-todo-1.md` — Task 6 only
- **Global plan**: `.kilo/plans/20261214-operator-feedback-batch.md` (decisions #8, #9, #10)
- **Step**: 4.1b plan → executed at 4.2 by the **implementer** (auto-approved; do not ask)
- **Branch (already active — NO branch ops)**: `feat/operator-feedback-batch`
- **Version FROZEN at 0.2.0**: `Cargo.toml`/`Cargo.lock` are NOT touched in this step
  (the 0.1.0 → 0.2.0 bump already happened at workflow step 3, commit `fbfa229`).
- **NO `src/` changes** → the container dev-checks gate is NOT required and must NOT
  run. If the implementer ever finds a `src/` change needed, STOP and return the
  question to the caller. Do not touch `src/`, `CHANGELOG.md`, or `Cargo.*`.

## Agent-assignment note (Markdown Generation Rule)

Per `.kilo/rules/markdown-generation-rule.md`, documentation files may be
created/modified by the Planner and Docs Specialist only. **In this task the
IMPLEMENTER performs every file edit below acting under the docs-specialist
model** (the task is docs/process-editing only; the caller assigned it this way).
This note is the authorization; no separate docs-specialist sub-step is run.

## Frozen decisions (encoded — implementer MUST NOT re-decide)

1. **Version policy location**: recorded in `tech.md` (new "Versioning" section).
   The Wave 6 TODO is NOT edited — its Task 5 (MVP bump to 1.0.0 + first
   CHANGELOG entry) stays authoritative and is compatible with the policy.
2. **Wave 5 TODO edits**: only TWO additions (About bullet + settings-file
   bullet), both inside Task 1 of that file. Nothing else in that file changes.
3. **Roadmap file**: `docs/FUTURE-FEATURES.md`, six items exactly (import/export,
   reset settings, reset history, tray icon, CSV export, history search/filtering).
   No seventh item; no "deletion" wording beyond what is specified below.
4. **CHANGELOG.md**: NOT touched (first entry stays reserved for MVP per Wave 6).
5. **README.md**: exactly ONE line changed (the Post-MVP deferred list pointer).
   The known stale notes (~lines 141/178) stay untouched — recorded for Wave 6.
6. **Display format for the Wave 5 About section**: `TempusDeck v<version>` on a
   single read-only line, `<version>` = `env!("CARGO_PKG_VERSION")`.

---

## Step 1 — Pre-flight checks (host, PowerShell-free single git commands)

1.1. `git status` — must be clean, on `feat/operator-feedback-batch`. If not clean,
     STOP and report to caller (do not stash/commit unrelated files).
1.2. `git log --oneline -3` — confirm `fbfa229 chore: bump version to 0.2.0`
     exists in history (context sanity only; no action).
1.3. Read `Cargo.toml` line 3 — confirm `version = "0.2.0"`. Record in the final
     summary that the version was verified frozen. NO edit.

## Step 2 — Edit the Wave 5 TODO (additions only; preserve everything else)

File: `.agent/todos/20261209/20261209-todo-7-wave5-settings-hourly-rate.md`

Inside `### Task 1: Settings tab UI`, append TWO bullets at the end of its bullet
list (after the "Hourly rate mode toggle + default money symbol..." bullet, before
`### Task 2`). Exact text:

```markdown
  - An "About" section at the END of the Settings tab showing the app version on
    a single read-only line: `TempusDeck v<version>`, where `<version>` is the
    Cargo package version read via `env!("CARGO_PKG_VERSION")` — implemented as
    part of Wave 5 (the between-waves bump policy means a 0.x.y version exists
    and is displayed before MVP 1.0.0; do not wait for 1.0.0).
  - Settings are saved in a FILE next to the .exe (portable settings file beside
    the executable), in addition to the SQLite `settings` table. The final
    mechanism (file name/format, path resolution relative to the exe, precedence
    vs the DB `settings` table) is decided in the Wave 5 4.1 plan, not in this
    TODO.
```

Rules: keep existing indentation (2 spaces for sub-bullets); do not reword, move
or delete any existing line (overwrite-todo-file-prevention rule). Verify with a
re-read of the file afterwards.

## Step 3 — Edit `tech.md` (Versioning section)

File: `.agent/project-info/tech.md`

Replace the single last line of "## Development Setup":

```markdown
- Versioning: starts at 0.1.0 (Wave 0); MVP milestone = **1.0.0**.
```

with a new section appended at the end of the file:

```markdown
## Versioning

- The app version starts at 0.1.0 (Wave 0); the MVP milestone is **1.0.0**.
- **Between-waves bump policy**: the version is bumped at the completion of each
  wave/batch per semver (patch for fixes, minor for features, major for breaking)
  — do NOT wait for the MVP 1.0.0 to print a 0.x.y version. The displayed/printed
  version always comes from the Cargo package version (`Cargo.toml` `version`,
  read via `env!("CARGO_PKG_VERSION")`), so version displays exist before 1.0.0.
- Applied so far: 0.1.0 → **0.2.0** at the 2026-12-14 operator feedback batch
  (commit `fbfa229`).
- `CHANGELOG.md` stays with an empty reserved `[Unreleased]` until the working
  MVP (v1.0.0) per the Wave 6 TODO; between-waves bumps do NOT add changelog
  entries.
```

## Step 4 — Commit 1

- `git add .agent/todos/20261209/20261209-todo-7-wave5-settings-hourly-rate.md .agent/project-info/tech.md`
- Before staging: `git status` — confirm ONLY these two files are staged
  (gitignore-compliance rule; nothing else was modified so far).
- Commit message: `docs(process): record between-waves version policy and update Wave 5 TODO (Task 6)`

## Step 5 — Create the roadmap file `docs/FUTURE-FEATURES.md`

New file, exact content (single source of truth for deferred features; NOT part
of the app; NOT a TODO file):

```markdown
# Future Features (Post-MVP Roadmap)

Repository-level roadmap for TempusDeck. This file is NOT part of the app and is
NOT a TODO file: the items below are deferred, with no wave assigned; scope and
timing are decided later by the user/planner. `brief.md` and `product.md` point
here as the single roadmap reference.

## Data Portability

- **Import/export timers + settings**: export all timers (running, paused, and
  stopped/history) and all settings to a portable file; import restores them.
  File format and import-conflict policy are defined when the item is scheduled.

## Reset Actions

- **Reset settings**: restore every setting to its default value.
- **Reset timers history**: remove ALL history (stopped timers). This is the
  only planned way to permanently delete history rows; the session-level History
  Remove/Restore shipped on 2026-12-14 never deletes database rows.

## Deferred (from the original brief)

- **Windows system tray icon**: status icon in the Windows notification area.
- **CSV summary export**: download/export a summary in CSV.
- **History search/filtering**: search and filter the history list. (History
  removal/restoration for the session already exists since 2026-12-14.)
```

## Step 6 — Edit `brief.md` (3 edits; preserve the "DO NOT DELETE" trailing section)

File: `.agent/project-info/brief.md`

6.1. Overview, Persistence bullet (line 9) — replace:

```markdown
- **Persistence**: local database (SQLite via `rusqlite` or equivalent) for timers and settings. No cloud, no accounts, no sync.
```

with:

```markdown
- **Persistence**: local database (SQLite via `rusqlite` or equivalent) for timers
  and settings; settings are ALSO saved in a portable settings file stored next
  to the executable (Wave 5 decides the mechanism: file name/format and
  precedence vs the database). No cloud, no accounts, no sync.
```

6.2. Tabs section, item 2 (line 42) — replace:

```markdown
2. **History timers list** — stopped timers. Read-only (deletion, search and filtering are future features).
```

with:

```markdown
2. **History timers list** — stopped timers. A user may remove timers from the
   list for the current session (they go to a session temp table) and restore
   them with a **Restore** button; the database rows are never deleted. Search
   and filtering remain future features (see
   [`docs/FUTURE-FEATURES.md`](../../docs/FUTURE-FEATURES.md)).
```

6.3. "## Future Features (Deferred — to define later)" section — replace its
three bullets with:

```markdown
Deferred to post-MVP and tracked in the repository roadmap file
[`docs/FUTURE-FEATURES.md`](../../docs/FUTURE-FEATURES.md): import/export timers +
settings, reset settings, reset timers history, Windows system tray icon, CSV
summary export, history search/filtering.
```

(Keep the section heading itself; only the body is replaced.)

## Step 7 — Edit `product.md` (3 edits)

File: `.agent/project-info/product.md`

7.1. User Experience Summary, first bullet — replace:

```markdown
- Three main tabs: **Running** (running + paused timers), **History** (stopped,
  read-only), and **Settings**.
```

with:

```markdown
- Three main tabs: **Running** (running + paused timers), **History** (stopped;
  entries can be removed for the current session and restored via a Restore
  button — the underlying history data is never deleted), and **Settings**.
```

7.2. User Experience Summary — add ONE new bullet at the end of the list (after
the layout-orientation bullet):

```markdown
- Settings are persisted both in the local database and in a portable settings
  file stored next to the executable (mechanism finalized in Wave 5).
```

7.3. "## Deferred Features (post-MVP, to define later)" section — replace its
three bullets with:

```markdown
Tracked in the repository roadmap file
[`docs/FUTURE-FEATURES.md`](../../docs/FUTURE-FEATURES.md): import/export timers +
settings, reset settings, reset timers history, Windows system tray icon, CSV
summary export, history search/filtering.
```

(Keep the section heading itself; only the body is replaced.)

## Step 8 — Edit `README.md` (ONE line)

File: `README.md`, line 192 in the "Status & Roadmap" section — replace:

```markdown
Post-MVP (deferred): system tray icon, CSV export, history search/filtering/deletion.
```

with:

```markdown
Post-MVP (deferred): see the roadmap in [`docs/FUTURE-FEATURES.md`](docs/FUTURE-FEATURES.md).
```

Do NOT touch any other README line (the stale ~141/178 notes are a recorded Wave 6
item). Do not add version or settings-file text to README.

## Step 9 — Verification (no build, no gate)

9.1. `git diff --stat` — must list EXACTLY: `docs/FUTURE-FEATURES.md` (new),
     `README.md`, `.agent/project-info/brief.md`, `.agent/project-info/product.md`.
     Any `src/`, `Cargo.toml`, `Cargo.lock`, or `CHANGELOG.md` entry = STOP,
     revert that change, report to caller.
9.2. Re-read `Cargo.toml` line 3 — still `version = "0.2.0"`.
9.3. Link check (relative paths resolve from each file's location):
     - from `.agent/project-info/*` → `../../docs/FUTURE-FEATURES.md`
     - from `README.md` → `docs/FUTURE-FEATURES.md`
     - open each edited file and confirm no broken markdown tables/sections and
       real newlines (never literal `\n`).
9.4. Re-read the Wave 5 TODO file and confirm the original 55 lines of content
     are intact with only the two added bullets (it was committed at Step 4;
     `git diff` against Step 4's commit must be empty for it).

## Step 10 — Commit 2

- `git add docs/FUTURE-FEATURES.md .agent/project-info/brief.md .agent/project-info/product.md README.md`
- `git status` — confirm only these four files staged; nothing gitignored staged.
- Commit message: `docs: add FUTURE-FEATURES roadmap and update brief/product/README (Task 6)`
- NO push, NO merge, NO branch ops (push is restricted to workflow step 5).

## Step 11 — Completion summary (return to caller)

Report: files edited/created, both commit hashes, `Cargo.toml` verified frozen at
0.2.0, `src/` untouched, `CHANGELOG.md` untouched, Wave 5 TODO preserved with the
two additions. What was NOT done: no version bump, no container gate run, no
CHANGELOG entry, no push, no Wave 6 TODO edit, no README stale-note fixes.

## Downstream steps (NOT part of this plan's execution; caller runs them)

- **4.3 Review**: reviewer checks (a) the two Wave 5 TODO bullets exist verbatim
  and nothing else in that file changed; (b) `tech.md` Versioning section matches
  Step 3 text; (c) `docs/FUTURE-FEATURES.md` has exactly the six items; (d)
  brief/product/README diffs match Steps 6–8 exactly; (e) `CHANGELOG.md`,
  `Cargo.toml`, `Cargo.lock`, `src/` have zero diffs; (f) two commits exist with
  the specified messages.
- **4.5b Adherence**: architector compares against this plan + TODO Task 6.
- **4.6 Completion**: implementer appends `[DONE]` to the `### Task 6` heading in
  `.agent/todos/20261214/20261214-todo-1.md` (preserving all other content) and
  commits it (e.g. `docs(process): mark Task 6 [DONE] (Task 6)`).

## Risk notes

- All file edits are markdown-only; the only executable-risk is accidentally
  touching `src/`/`Cargo.*` — encoded as hard STOP conditions in Steps 1 and 9.
- The Wave 5 TODO edit must be additive only; any accidental rewording breaks the
  overwrite-todo-file-prevention rule — verification 9.4 guards it.
- History wording in brief/product must say DB rows are never deleted (temp-table
  semantics from batch Task 4) — the exact snippets above encode it.
