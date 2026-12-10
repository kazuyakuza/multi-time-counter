# Plan — Wave 1 Task 5: Adherence Fixes (doc accuracy)

> Source verification: Step 4.5b (Overall Plan Adherence) for Task 5.
> Source plan: `.kilo/plans/20261209-wave1-task5-docs.md`.
> Target implementer: JUNIOR developer under 50% restriction. Execute steps in order. Change only what is listed here.

## 0. Findings driving this plan

- Plan adherence: PASS. Only `.agent/project-structure.md` and `.agent/project-info/architecture.md` changed (commits `09cd7b6`, `3a452f7`). 44 `src/**/*.rs` files all present in the structure map. No planning-draft wording left. `docs/`, `README.md`, `Cargo.toml`, `src/`, `scripts/` untouched.
- Accuracy vs `src/`: two statements contradict the code. Fix them here.
  - F1: `architecture.md` Boundary Rules say persistence exchanges values "through `TimerRecord` (in)". Code: `TimerRepository::save(&mut self, timer: &Timer)` takes a `Timer`. `TimerRecord` is used only for rehydration inside `timer_reader.rs` (`Timer::from_record`). Output is `StoredTimer`.
  - F2: `project-structure.md` describes `timer_transition.rs` as "(action + timestamp)". Code: `TimerTransition` has three public fields: `timer_id`, `action`, `at`.
- Sanctioned deviations (not fixed): agent-guidance section in `architecture.md` (commit `3a452f7`, step 4.4, ≤10 lines, single file) and its commit subject.

## 1. Preconditions

- Branch must be `feat/wave1-domain-model-persistence`. Verify with `git branch --show-current`. If different, STOP and report.
- Working tree: only the untracked plan files may exist under `.kilo/plans/`. No modified tracked files.
- Tools: `read`, `grep`, `edit`. `bash` only for single git commands (one per call, no chaining).

## 2. Files changed by this fix (exact list)

1. `.agent/project-info/architecture.md` (edit: one bullet)
2. `.agent/project-structure.md` (edit: one line)

Any other file = failure. Revert with `git restore -- <file>` (single file per call).

## 3. Steps

### 3.1 Fix F1 — `.agent/project-info/architecture.md`

1. `read` the file (full).
2. Using `edit`, replace this exact old text:

```text
- Persistence exchanges domain values through `TimerRecord` (in) and `StoredTimer` (out);
  SQL text encoding lives only in `persistence/`.
```

with this new text (real newlines, two-space continuation indent, same as the surrounding bullets):

```text
- Persistence writes a domain `Timer` (`TimerRepository::save`, `apply_transition`) and reads
  timers back by rehydrating a `TimerRecord` (`timer_reader.rs` → `Timer::from_record`), returning
  `StoredTimer`; SQL text encoding lives only in `persistence/`.
```

3. Confirm every other line of the file is unchanged. The file must still have 82 lines. The line count changes by +1 (this bullet grows from 2 to 3 lines), so expect 83 lines total. Only the Boundary Rules bullet differs.

### 3.2 Fix F2 — `.agent/project-structure.md`

1. `read` the file (full).
2. Using `edit`, replace this exact old text:

```text
    - timer_transition.rs - `TimerTransition` request (action + timestamp)
```

with:

```text
    - timer_transition.rs - `TimerTransition` request (timer id + action + timestamp)
```

3. Keep every other line unchanged.

## 4. Verification (read-only)

1. `grep` for `TimerRecord\) \(in\)` in `.agent/project-info/architecture.md`. Expected: no match.
2. `grep` for `timer id \+ action \+ timestamp` in `.agent/project-structure.md`. Expected: exactly one match.
3. `grep` for `planning-stage|no folders yet|Planned Module Map` in `.agent/`. Expected: no match in the two target files.
4. `git status --porcelain`. Expected: exactly two modified entries (` M .agent/project-info/architecture.md`, ` M .agent/project-structure.md`) plus the untracked plan files already present. Nothing else.
5. `git diff --stat`. Expected: exactly two files, each with a small change (architecture.md: 2 lines removed, 3 added; project-structure.md: 1 line changed).
6. Check `.gitignore` does not match the two files (it does not; they are tracked).

## 5. Git actions

1. `git add .agent/project-info/architecture.md`
2. `git add .agent/project-structure.md`
3. `git status --porcelain`. Expected: exactly two staged entries (`M ` prefix). Nothing unstaged in those paths.
4. Commit (new commit, never amend):
   `git commit -m "docs(wave1): fix doc accuracy for persistence boundary and transition request"`
5. `git log --oneline -1`. Confirm the subject.
6. Do NOT push, tag, amend, bump version, or use `--no-verify`.

## 6. Acceptance criteria

1. Boundary Rules bullet in `architecture.md` matches section 3.1 and no longer says `TimerRecord (in)`.
2. `timer_transition.rs` line in `project-structure.md` lists timer id, action, timestamp.
3. Commit touches exactly the two files above.
4. No other file changed; no src, docs, README, Cargo, or TODO change.

## 7. Exclusions

- `README.md` line 141 "planning-stage draft" phrase: recorded follow-up for Wave 6 docs pass (per plan section 6). Not part of this fix.
- `.agent/project-info/context.md`: caller-owned.
- Sanctioned agent-guidance section and commit `3a452f7`: kept as is.
