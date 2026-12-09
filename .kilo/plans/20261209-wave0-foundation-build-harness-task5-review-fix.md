# Review-Fix Plan - Wave 0 Task 5: Build documentation (step 4.3 Code Review)

> Workflow step: 4.3 (Code Review) for Task 5 of
> `.agent/todos/20261209/20261209-todo-2-wave0-foundation-build-harness.md`.
> Reviewed implementation plan: `.kilo/plans/20261209-wave0-foundation-build-harness-task5-implementation.md`.
> Branch: `feat/wave0-foundation-build-harness`, HEAD at review time: `2b509dd`.
> Reviewed commits: `dd9611c` (plan), `b0e1578` (docs/build.md), `9d63f79` (README),
> `a0505a5` (project-structure.md), `2b509dd` (tech.md).
> Date: 2026-12-09. Executor of this fix plan: Implementer (step 4.3-fix). Do NOT push.

## 1. Verdict

- Documentation content is factually accurate against the real harness, internally
  consistent, and free of forbidden content (FORCE_FAIL / i686 / NSIS / zip-copy).
- One scope violation found: the implementer modified the README "Status & Roadmap"
  section, which the Task 5 implementation plan explicitly puts OUT OF SCOPE
  (section 4.2 and open item O2). This is the only required fix.
- Overall: APPROVED WITH FIXES (F1 only).

> **PLANNER DECISION (2026-12-09): F1 is REJECTED — no fix executed.**
> The README Status & Roadmap change in `9d63f79` was explicitly authorized by the
> Planner in the 4.2 step prompt ("CALLER ADDITION (planner-approved)") — a decision
> made AFTER this implementation plan was written (the plan text predates it; the
> reviewer could not have seen it). Ratification, not revert: the new text is
> factually accurate (Wave 0 implemented and validated), keeps the TODO's stale
> "Implementation has NOT started" from misleading readers, and stays within the
> Planner's documentation authority per the markdown-generation rule.
> Fix plan item F1 (§3) is NOT to be executed; no 4.3-fix sub-task is spawned.

## 2. Findings

| ID | Severity | File / area | Summary | Required? |
|---|---|---|---|---|
| F1 | High (restriction compliance) | `README.md` `## Status & Roadmap` | Out-of-scope edit: plan section 4.2 says "Do not change any other section of README.md (Features, Critical Workflow, Agent Models, Status, License)" and O2 defaults this line to NOT changed in Task 5. Commit `9d63f79` changed it. | YES (revert or caller ratification) |
| I1 | Low (informational) | `.agent/project-info/tech.md` line 22 | MCP allowlist omits `apk` while `docs/build.md` lists it. Pre-existing; plan O6 defers. Not introduced here. | No |
| I2 | Low (informational) | `.agent/project-info/context.md` line 40 | Still reads `rust:1.82`. Assigned to closing steps by Task 4 plan section 13.2.2; plan O2 keeps it out of Task 5. | No |
| I3 | Low (informational) | `README.md` line 85 | Link `docs/build-windows.md` targets a file that does not exist yet. Intended forward reference, labelled "(planned, Wave 6)", allowed by plan. | No |

## 3. Required fix F1 - revert the out-of-scope README status change

The implementer is under a 50% restriction: blocked from scope expansion and
unrelated changes. Editing the Status section is an explicit scope expansion, even
though the new text is factually accurate. The compliant default is to revert so the
tree matches the plan. The caller may instead ratify the change (see section 6).

### 3.1 Exact edit (host, `README.md`)

Read `README.md` first, then apply this single `edit` block.

oldString:

```text
## Status & Roadmap

Wave 0 (foundation + container build harness) is **implemented and validated**; the app
implementation is not started. The path to MVP is defined as one TODO file per wave in
[`.agent/todos/20261209/`](.agent/todos/20261209/):
```

newString:

```text
## Status & Roadmap

Implementation is **not started**. The path to MVP is defined as one TODO file per
wave in [`.agent/todos/20261209/`](.agent/todos/20261209/):
```

Rules:
- Change only those lines. Do not touch any other README section.
- Keep the em dash and all other punctuation as they are in the rest of the file.

### 3.2 Post-edit check

- `git -C C:\repo\multi-time-counter diff -- README.md` shows exactly one hunk, and it
  restores the two original `## Status & Roadmap` lines.
- No other file changes.

### 3.3 Commit

```text
git -C C:\repo\multi-time-counter add README.md
git -C C:\repo\multi-time-counter commit -m "docs: revert out-of-scope README status change"
```

Before the commit run `git -C C:\repo\multi-time-counter status --short` and confirm only
`README.md` is staged. Do NOT push. Do NOT amend existing commits. Do NOT stage
`logs/`, `target/`, `.agent/todos/**`, or this plan file unless the caller decides (see
section 6).

## 4. Verified accurate (no action needed)

Checked against real harness files (`scripts/dev-checks.sh`, `Dockerfile`,
`docker-compose.yml`, `.gitattributes`, `Cargo.toml`, tracked `Cargo.lock`):

- `docs/build.md` commands match the harness verbatim: build command, run command,
  fallback commands, `cargo volume inspect` line.
- Image name `tempusdeck-rust:latest`, base `rust:1.99.1-bookworm`, components
  `rustfmt`/`clippy`, apt `gcc-mingw-w64-x86-64` (with `x86_64-w64-mingw32-gcc` /
  `x86_64-w64-mingw32-objdump`), target `x86_64-pc-windows-gnu` - all match.
- Check order and result names `fmt-check`, `check`, `test`, `clippy`; `PASS|FAIL
  <name> exit=<code> (<n> s)`; `ALL CHECKS PASSED` / `<N> CHECK(S) FAILED`; exit 0/1 -
  all match `scripts/dev-checks.sh`.
- Console/log semantics (cargo output only in log, `tee` PASS/FAIL, gitignored
  `logs/checks/`, UTC `YYYYMMDDTHHMMSSZ` filename) - match the script and `.gitignore`.
- Named volume `tempusdeck-target` at `/cargo-target`, `CARGO_TARGET_DIR=/cargo-target`
  - match `docker-compose.yml`.
- Root user / `root:vboxsf` mode 770 rationale - matches `docker-compose.yml` comment.
- alpine-vm MCP allowlist (`docker, sh, apk, ls, cat, ps, df, free, uname, pwd, whoami`)
  and exit-code-authoritative / missing-stderr notes - match the MCP tool description.
- Lockfile policy and LF policy (`*.sh text eol=lf`, `git ls-files --eol`) - match
  `.gitattributes` and tracked `Cargo.lock`.
- Table of Contents: every link anchor resolves to a real `##`/`###` heading
  (including `#alpine-vm-mcp-usage-notes`).
- Stale `1.82`: zero matches in `README.md`, `.agent/project-structure.md`, and
  `docs/build.md`; exactly one match in `.agent/project-info/tech.md` (line 12 decision
  note) - as intended.
- No `FORCE_FAIL`, `i686`, `NSIS`, `.zip`, or `img-scroller` content leaked into
  `docs/build.md`. `.exe` appears only in the two plan-sanctioned forward-reference
  sentences (Wave 6 cross-build / validation stance).
- `.agent/project-structure.md` matches the planned target content and reflects the
  real tree (root files and `scripts/` exist; `docs/` inventory correct).
- `.agent/project-info/tech.md` diff contains only the 4 planned edits (line 5,
  decision paragraph, "Planned harness" -> "Harness", line 23 image pin); no unrelated
  or mojibake line changed.
- README build-section links resolve: `docs/build.md` exists; heading anchor
  `#build-environment-docker-via-alpine-vm` matches.

## 5. Post-fix verification

1. `git -C C:\repo\multi-time-counter status --short` shows a clean tree after the F1
   commit (this plan file may remain untracked, see section 6).
2. `git -C C:\repo\multi-time-counter show --stat HEAD` shows only `README.md`.
3. `git -C C:\repo\multi-time-counter log --oneline -1` shows the revert commit.
4. Re-confirm `git -C C:\repo\multi-time-counter grep 1.82 -- README.md` returns nothing.

## 6. Open items for the caller

- O1 (F1 disposition): default is revert (section 3). Alternative: the caller
  explicitly ratifies the "Wave 0 implemented and validated" status text and records the
  exception; then no code change is made and F1 is closed as ratified. Rationale the
  caller may weigh: the new text is factually correct and the old line is stale, but the
  status refresh belongs to the closing step (4.6) per plan O2.
- O2 (this plan file): does the caller want this review-fix plan committed? If yes,
  stage only
  `.kilo/plans/20261209-wave0-foundation-build-harness-task5-review-fix.md` and commit
  separately, e.g. `docs: add Wave 0 Task 5 review-fix plan`. Follow the plan-file
  commit convention already used for `dd9611c`.
- O3 (I1 optional): add `apk` to `.agent/project-info/tech.md` line 22 for consistency
  with `docs/build.md` and the actual MCP allowlist. Optional, out of Task 5 scope
  (plan O6). Caller decision only.
- O4 (I2): `context.md` `rust:1.82` refresh stays deferred to the closing step.
