# Context

## Current Work Focus

Wave 3 (full timer lifecycle UI) Tasks 1–5 are **implemented and gate-validated**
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
211 tests). All five tasks are complete and the consolidated 4.5a report now exists at
`.kilo/plans/20261213-wave3-consolidated-frontend-verification.md` (31 PASS / 0 FAIL,
35 pending-operator). Remaining for the wave: operator validation (consolidated spec
section 4, OP-1..OP-11, all PENDING), then wave completion (TODO rename/merge/push).

## Recent Changes

- Wave 3 (branch `feat/wave3-timer-lifecycle-ui`; Tasks 1–4 `[DONE]` in
  `20261209-todo-5`): backdating creation input; per-timer info window with
  name/comment editing in every state (save via `update_details`, blank normalizes to
  ISO `display_name()` fallback); extracted `ActionDrain`; generalized
  `DebounceAction` keys; combined creation gate; `BUTTON_DEBOUNCE_MS` made private
  (300 ms value unchanged, `61af13c`). Spec/verification/adherence artifacts:
  `.kilo/plans/20261213-wave3-task1-*`, `-tasks23-*`, `-task4-debounce-wiring-*`,
  and the wave-level `20261213-wave3-consolidated-frontend-spec.md`.
- Wave 2 (branch `feat/wave2-egui-app-shell-tabs`) and Wave 2 UI polish
  (branch `feat/wave2-ui-polish`) both merged to `main`, pushed to `origin
  main`, branches deleted. TODO files renamed `...-DONE.md`
  (20261209-todo-4, 20261210-todo-1). Version stays 0.1.0.
- UI-polish key changes (20261210-todo-1, 6 tasks, all `[DONE]`):
  - `#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]`
    in `src/main.rs` (release GUI-only; debug keeps console).
  - New `src/app/style.rs`: frozen visual constants (Body 18, Heading 24,
    Button 16, Small 14, Mono 18, Elapsed 32, section gap 8, card gap 12,
    window-sizing constants) + one-shot `apply(ctx)` in `TempusDeckApp::with_state`.
  - Card hierarchy: name = heading+strong+separator; elapsed = 32px monospace
    (primary); Started line ALWAYS shown, Stopped line only on stopped cards
    (history shows both dates); buttons tertiary.
  - `AppState::active_timers_newest_first()` (id-descending, rebuilt only in
    `reload_from_db` — pause/resume never moves a card); Running tab renders
    ONE list; ordering tests in `app_state_ordering_tests.rs`.
  - Boot restructure: `main.rs::boot_app_state` before `run_native`;
    `TempusDeckApp::with_state` sole constructor; failure = stderr + non-zero
    exit, no window (release failure silent — accepted).
  - New `src/app/window_sizing.rs` + tests: `content_size(active, stopped,
    screen)`; window opens fit-to-content, floor 480×320, monitor cap LAST
    (wins over floor), one-shot `fit_window_to_content` clamp via
    `ViewportCommand::InnerSize` (Wave 5 hook; no retry on missing monitor
    data — recorded risk).
- Docs current: `docs/egui-ui-conventions.md` (incl. window sizing rule §10,
  style policy §11), `.agent/project-structure.md`,
  `.agent/project-info/architecture.md`; spec
  `.kilo/plans/20261209-wave2-app-shell-tabs-frontend-spec.md` carries the
  Follow-up Revision (R1–R5, V20–V35; R2.1/V21 amended to private
  `mod style;`). Consolidated reports:
  `20261209-wave2-consolidated-frontend-verification.md` and
  `20261210-wave2-ui-polish-consolidated-frontend-verification.md`.
- Operator validation (Wave 2, by user): create/pause/resume/stop verified,
  incl. close+reopen; DB at `C:\Users\<user>\AppData\Roaming\TempusDeck\tempusdeck.sqlite3`.
- Known open items: Q1 stale-frame hypothesis (paused-only session → click
  Stop once → idle → card disappearance must not need another interaction;
  OPEN/ESCALATED — do NOT fix silently; correct fix needs a planner amendment
  to the update() arrangement), sizing estimate-drift + monitor-None accepted
  risks with escalation rules (never local-constant tuning), README.md stale
  notes at ~lines 141/178 (Wave 6 pass), `scripts/dev-checks.sh` clippy runs
  WITHOUT `--all-targets` (test code not linted — recorded, conventions §9),
  Q2 APPDATA-fallback policy deferred. Checkpoint scheduling/restore is Wave 4;
  settings UI/defaults Wave 5 (incl. possible size-retention setting +
   vertical↔horizontal switch which must call `fit_window_to_content`).

## Immediate Next Steps

1. Operator: run the consolidated Wave 3 Windows checklist (section 4 of
   `.kilo/plans/20261213-wave3-consolidated-frontend-spec.md`, OP-1..OP-11, all
   currently PENDING) on a cross-built release exe copied to `dist/`.
2. Complete Wave 3: operator validation (OP-1..OP-11 in section 4 of the
   consolidated spec, all PENDING), then rename the TODO to `...-DONE.md`, merge
   `feat/wave3-timer-lifecycle-ui` to `main` and push to `origin main`.
3. Process waves strictly in order (each wave depends on the previous ones).
4. Do NOT add changelog entries until the working MVP (v1.0.0) exists (Wave 6).
5. Each wave runs on its own `feat/<name>` branch.
6. Wave 3 must read `docs/egui-ui-conventions.md` and
   `.agent/project-info/architecture.md` "Working Notes for AI Agents"
   (repaint cadence, debounce, stable ordering, window sizing, style policy, gate).

## Environment Facts

- Host: Windows; NO Rust/Cargo on host. All Rust/Cargo work happens in a Docker
  container on the Alpine VM via the `alpine-vm` MCP (`vm_status` first).
- VM share path: `/multi-time-counter`. Container pin: `rust:1.99.1-bookworm`
  + rustfmt + clippy + MinGW-w64 x86_64 + `x86_64-pc-windows-gnu` target.
- VM share is a VirtualBox vboxsf mount owned `root:vboxsf` (gid 103), mode 770:
  Docker containers must run as root (compose service sets no `user:`); a
  non-root `-u uid:gid` pair cannot read the share.
- MCP caveat: cargo stderr may be missing from captured VM output — the command
  exit code is authoritative; logs under `logs/checks/` (gitignored).
- Operator exes: cross-built release binary copied from the Docker target
  volume `/cargo-target` to `dist/` (gitignored) — pattern:
  `docker compose run --rm rust sh -c "cp /cargo-target/x86_64-pc-windows-gnu/release/tempusdeck.exe /multi-time-counter/dist/"`.
- Reference projects: `C:\repo\img-scroller\` (egui + same container harness)
  and [rust-youtube-streamer](https://github.com/kazuyakuza/rust-youtube-streamer).
- Windows GUI validation is manual (operator): checklists in the consolidated
  verification reports.
