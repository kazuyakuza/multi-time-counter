# Review & Fix Plan — Wave 0, Task 1 (step 4.3)

> Workflow step 4.3 (code review) for Task 1 of
> `.agent/todos/20261209/20261209-todo-2-wave0-foundation-build-harness.md`
> Reviewed inputs: 4.1a spec `.kilo/plans/20261209-wave0-foundation-build-harness-task1-frontend-spec.md`,
> 4.1b plan `.kilo/plans/20261209-wave0-foundation-build-harness-task1-implementation.md`.
> Reviewed commits: `d537ca9` (plan artifacts), `7216735` (code), branch `feat/wave0-foundation-build-harness`.
> Verdict: **1 required fix (F1)**. All other checks pass.
> Implementer restriction: JUNIOR (50%) — apply only §2 exactly, then §3. No scope expansion.

## 1. Findings

| ID | Severity | Location | Finding | Action |
|---|---|---|---|---|
| F1 | Blocker (Task 4 gate) | `src/main.rs:8` | `Self::default()` in `TempusDeckApp::new` triggers `clippy::default_constructed_unit_structs` (group `complexity`, warn-by-default since Rust 1.71). The Task 3 harness runs `cargo clippy --locked -- -D warnings`, so this becomes a hard error and Task 4 cannot reach `ALL CHECKS PASSED`. | Apply §2 |
| N1 | Note (no 4.3 action) | `Cargo.lock` | Lock was produced by Cargo 1.82 (lockfile `version = 3`). The transitive MSRV / edition-2024 resolution risk is exactly the one documented in 4.1b §0 and §15; it can only be confirmed/fixed by the Task 4 compile (`cargo update -p <crate> --precise <older>` + re-lock inside the container). | none |
| N2 | Note (no 4.3 action) | `.agent/project-structure.md` | Still lists `Cargo.toml` / `Cargo.lock` / `src/main.rs` under "Planned (Wave 0)" and `src/` as empty. Moving them to the real structure is step 4.4 (docs-specialist) per 4.1b §9, not a code-review fix. | none |

Trait/3rd-party signatures are not rule violations: `eframe::App::update` (3 params) and
`eframe::run_native` (3 params) are fixed external APIs; `max-arguments-per-method` targets
our own callable surface.

## 2. Required fix F1

File (only file to change): `C:\repo\multi-time-counter\src\main.rs` — only line 8.

```diff
 impl TempusDeckApp {
     fn new(_cc: &eframe::CreationContext<'_>) -> Self {
-        Self::default()
+        Self
     }
 }
```

Rationale (verified):

- Clippy lint `default_constructed_unit_structs` (https://clippy.rust-lang.org/stable/) is
  `complexity` / **warn** by default since 1.71; clippy's own UI test
  (`tests/ui/default_constructed_unit_structs.rs`, upstream) marks `Self::default()` inside
  `fn new()` of a `#[derive(Default)] struct UnitStruct;` as "should lint".
- `TempusDeckApp` is exactly that shape, so the committed code errors under `-D warnings`.
- Behaviour is identical (both evaluate to the unit value); the rest of the file is untouched.
- Spec conflict is intentional and resolved here: 4.1a §5.3 wrote the body literally as
  `Self::default()`, but 4.1a §10.5 requires the Wave 0 clippy gate to pass; this fix supersedes
  that literal body. Do **not** edit the 4.1a spec or the 4.1b plan (no markdown scope in 4.3).

## 3. Apply and commit (implementer)

1. Apply the §2 diff to `src/main.rs`; touch nothing else.
2. `git -C C:\repo\multi-time-counter status --short` → must show only `M src/main.rs`.
3. `git -C C:\repo\multi-time-counter add src/main.rs`
4. `git -C C:\repo\multi-time-counter commit -m "fix: construct TempusDeckApp unit value without Default::default()"`
5. Do not push, do not amend, do not create tags, do not edit any other file. The fix commit sits
   between `7216735` and the step 4.4 docs commit (4.1b §13).

## 4. Verification after F1

- The host has no Rust/Cargo. Do **not** run cargo in Task 1/4.3/4.4.
- The authoritative gate is Task 4:
  `docker compose -f /multi-time-counter/docker-compose.yml run --rm rust sh scripts/dev-checks.sh`
  → `ALL CHECKS PASSED`, exit 0 (`cargo fmt --check`, `check`, `test`, `clippy -D warnings`, all `--locked`).
- The replacement line is rustfmt-stable, so `cargo fmt --check` remains unaffected.

## 5. Review evidence (checks that passed)

- Commit scope: `d537ca9` = the two plan files only; `7216735` = `Cargo.toml`, `Cargo.lock`,
  `src/main.rs` only (4154 insertions, no stray files). No overstep.
- `Cargo.toml` = 4.1b §3.1 exactly: `tempusdeck` / `0.1.0` / edition `2021`; `eframe = "0.31.1"`,
  `egui = "0.31.1"`, `rusqlite = { version = "0.37.0", features = ["bundled"] }`; no extra tables
  or features.
- `src/main.rs` (33 lines) = 4.1a §5–§6 / 4.1b §3.2 exactly: single `use eframe::egui;`, private
  unit struct `TempusDeckApp` (`#[derive(Default)]`), private `new(_cc)`, `update` variant A with one
  `CentralPanel` (heading "TempusDeck" + ASCII-hyphen label), `main` with viewport title
  "TempusDeck" / inner size `600.0 × 400.0`, tail-expression `run_native`.
- Rules: no comments / no commented code, self-documenting names, no `pub` members, no
  conditionals, depth ≤ 2, file/method line limits satisfied, no `unwrap`/`println!`, `rusqlite`
  referenced nowhere in `src/`.
- Lockfile key entries: `eframe 0.31.1`, `egui 0.31.1`, `rusqlite 0.37.0`, `libsqlite3-sys 0.35.0`,
  `tempusdeck 0.1.0` (deps `eframe`, `egui`, `rusqlite`); lockfile `version = 3` (Cargo 1.82 era).
- Hygiene: `git check-ignore` reports none of the three files ignored; all three are `i/lf`, `w/lf`;
  `git diff --check` clean (no trailing whitespace); `src/main.rs` ends with a newline; working tree
  clean; no `target/`, `logs/` or `dist/` in the repository root.

## 6. Out of scope for this fix plan

- Task 2–5 artifacts (Dockerfile, compose, `scripts/dev-checks.sh`, `.gitattributes`, `.gitignore`
  tweaks, `docs/build.md`, README).
- `.agent/project-structure.md` (step 4.4), TODO `[DONE]` marker and
  `.agent/project-info/context.md` update (step 4.6).
- Any Task 4 lockfile re-resolution (N1).
