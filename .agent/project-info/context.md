# Context

## Current Work Focus

Wave 5 (Settings tab, dual portable-file + SQLite persistence, whole-app layout
orientation and per-timer hourly rate) is CLOSED: all 4 tasks `[DONE]`, TODO
renamed `20261209-todo-7-wave5-settings-hourly-rate-DONE.md`, branch
`feat/wave5-settings-hourly-rate` merged fast-forward to `main` (`b83d9f7`),
pushed to `origin main`, branch deleted (2026-12-21). Version 0.4.0; final
container gate green twice — `ALL CHECKS PASSED`, exit 0, 388 tests. Remaining:
operator Windows GUI validation (OP-T1-1..10, OP-T2-1..6, OP-T3-1..5 — ALL
PENDING, container success is never GUI evidence) and then Wave 6.

## Recent Changes

- Wave 5 closeout (2026-12-21): step 5 of the Critical Workflow. TODO file
  renamed `-DONE` (`b83d9f7`), `feat/wave5-settings-hourly-rate` merged
  fast-forward to `main` (`f8085f9..b83d9f7`, no conflicts), feature branch
  deleted after merge verification, `main` pushed to `origin` ONLY
  (`8b4d258..b83d9f7`). Working tree clean; `base-project` untouched.
- Wave 5 Task 4 4.2 (2026-12-17): tests & docs closeout. The invariant audit
  found all three TODO-named invariants already tested (never-both-hidden —
  `segment_visibility.rs`, `settings_codec_tests.rs`,
  `settings_choice_controls_tests.rs`; rate immutability —
  `timer_editability_tests.rs`, `timer_transitions.rs`,
  `timer_details_update_tests.rs`, `app_state_creation_tests.rs`; mode-toggle
  rate preservation — `action_drain/settings_rate_tests.rs`); no new tests
  added. The twice-observed `target/settings-tests/` pid-reuse gate flake was
  fixed at the root: `unique_settings_directory` now clears any pre-existing
  directory at creation (`src/settings/test_helpers.rs`, test-only). Docs
  audit corrected the stale `orientation_switch_tests.rs` line count (137→145)
  and recorded the hygiene fix + invariant citations in
  `architecture.md`/`project-structure.md`/`egui-ui-conventions.md`; this
  focus paragraph and the next-steps list were refreshed. Container gate green
  (`ALL CHECKS PASSED`, exit 0, 388 tests). No push (step 5 pending).
- Wave 5 Task 1 4.1a (2026-12-17): created
  `.kilo/plans/20261217-wave5-task1-settings-tab-frontend-spec.md` with R1–R24,
  V1–V32 and OP-T1-1..10. It pins the Settings section/control order,
  never-both-hidden UI + `SegmentVisibility` enforcement, segment-driven
  Running/History elapsed formatting, value-only orientation (Task 2 hook
  reserved), effective exit-behavior selection, hourly mode/default drafts with
  explicit Save, About via `env!("CARGO_PKG_VERSION")`, one unified boot-cached
  `AppSettingsStore`, granular `UpdateSettings` drain actions, five independent
  settings gates, settings outcome repaint classification, egui-free/in-memory
  SQLite tests and cap-safe module extractions. Portable filename/format, exe
  path/fallback, file-vs-DB precedence and dual-write failure recovery are
  explicitly reserved as D1–D4 for Task 1 4.1b; no implementer choice or new
  dependency is allowed. Specification-only: no `src/` changes, container gate,
  TODO edit or commit; next is Task 1 4.1b planning. OP checks remain PENDING.
- Wave 4 Task 4 4.2–4.6 (2026-12-16): tests & docs closeout. The audit confirmed
  the TODO's test bullets were already satisfied by Task 1 (6 reopen-recompute
  tests, `app_state_reopen_recompute_tests.rs`) and Task 2 (9 injected-time
  checkpoint-store tests, `checkpoint_store_tests.rs`, plus dialog/gate tests);
  the one gap — no `AppState`-level crash-then-reboot boot-decision test
  (`stale_crash_checkpoint_exists()`, the shell's modal trigger, was untested) —
  was filled with 2 tests in `app_state_checkpoint_boot_tests.rs`.
  `architecture.md` gained the consolidated end-to-end recovery data-flow item
  (Data Flow #8) tying recompute + checkpoint + exit close into one timeline;
  `project-structure.md` fixed the stale `0.2.0` Cargo.toml line to `0.3.0` and
  listed the new test module; focus/next-steps refreshed below. Container gate
  green (`ALL CHECKS PASSED`, exit 0, 304 tests). No push (step 5 pending).
- Wave 4 Task 2 4.2–4.4 (2026-12-16): crash checkpoint implemented per
  `20261215-wave4-task2-crash-checkpoint` and its normative front-end spec
  (R1–R22/V1–V27, decision D2 = `now - saved_at >= 300`; equality stale, missing
  or negative diff not). Commit A `1249e8c` added the egui-free `CheckpointStore`
  (privately `AppState`-owned, the sole production boot `load`, immutable cached
  stale decision, timestamp-only `None`/Running/`saved_at` marker, immediate first
  RUNNING save + exact 299/300 s in-memory cadence with two baselines seeded from
  the boot row (a success advances both `last_saved_at`/`last_save_attempt_at`, a
  failure advances only the attempt/retry baseline — 300 s write-failure throttle),
  and the sole clean-exit clear), its nine real
  in-memory SQLite tests, the private `app_state/checkpointing.rs` + verbatim
  `app_state/geometry.rs` children, `AppStateSources.checkpoint_store`, the boot
  chain and the `CheckpointStore` re-export; Commit B `ecb60ec` added the
  shell-owned one-shot `CrashRecoveryDialogState` + real `egui::Modal`
  (`crash_recovery_restore`, exact two Body labels, Restore-keep with no action,
  per-id existing `Apply(Pause)` fallback, one-shot Pause-all focus,
  `should_close()` Escape/backdrop dismissal), two independent 300 ms crash gates
  in `debounce.rs`, the `CRASH_RECOVERY_DIALOG_SPACING` token, the
  `tempus_deck_app/recovery.rs` child (post-drain scheduling skipped while the
  prompt is open; `on_exit` clears before the geometry save) and eight new
  egui-free tests. Container gate green (`ALL CHECKS PASSED`, exit 0, 285 tests —
  268 baseline + 17 new); one `cargo fmt` fallback was used for the fmt-only
  failure. Caller-approved plan amendment: clippy `-D warnings` (lib target, no
  `--all-targets`) flags the not-yet-wired Step A API as dead code, so Step B
  wiring was written before the single gate; commit semantics A-then-B preserved.
  Docs refreshed (architecture.md mechanism, conventions §14 + §§2/5/7/8,
  project-structure, this file). OP-T2-1..9 remain PENDING for the real Windows
  operator pass — container success is never GUI/crash-process evidence; the
  4.5a report carries V1–V27 evidence. Task 2 is NOT yet marked `[DONE]` (4.6);
  no push.
- 20261214 operator feedback batch CLOSED on `feat/operator-feedback-batch` (all 6
  tasks `[DONE]`, version 0.2.0, 262 container tests green). Key commits: `fbfa229`
  version bump to 0.2.0; Task 1 `5dee2f0` + `261b063` (geometry persistence,
  orientation sizing formulas, guard/fallback) with `ec691ce` docs; Task 2
  `d1e8852` (card restyle, From/To human dates, icon buttons); Task 3 `f24e734`
  (no double titles + History newest-first); Task 4 `403ab19` (History
  Remove/Restore session temp table + confirm dialog); Task 5 `6428ed0` +
  `c8b19bd` (`Pause all` + FULL Q1 repaint fix and event-test hardening); Task 6
  `d698712` + `3747302` (version policy / Wave 5 TODO / roadmap file / brief,
  product and README updates). Consolidated pending-operator checklists and Q1
  OP-T5-9 evidence still gate Windows validation; the `dist/` exe is still the
  pre-batch build and must be rebuilt from this branch.
- Operator feedback Task 5 4.2–4.4 (2026-12-14): `Pause all` + the approved FULL Q1
  fix implemented per `20261214-feedback-task5-pause-all-q1` (thin private
  `pause_all_button.rs` in the new wrapping Running action row beside `New timer` —
  always rendered, disabled without RUNNING timers via the named `pause_all_enabled`
  predicate, click-time `running_timers()` ids queued as one existing `Apply(Pause)`
  each in ascending-creation slice order, no new `TabAction`/`DebounceAction`/style
  token, `app_state.rs`/`style.rs` untouched; independent global 300 ms
  `allow_pause_all`/`mark_pause_all_used` gate; `ActionDrain::drain` now returns the
  R18 `repaint_required` accepted-change flag and the shell has exactly TWO post-drain
  repaint sites — one immediate `ctx.request_repaint()` iff an accepted change
  drained, then the unchanged RUNNING-only 250 ms cadence, so no idle busy-loop;
  OpenInfo/SaveDetails/dialog-open stay excluded and are NOT same-frame guaranteed
  per R20); 12 new egui-free tests across `debounce_tests` (2) /
  `action_drain_pause_all_tests` (3) / `action_drain_repaint_tests` (7, with its
  nested helper module) declared from `action_drain.rs`; docs refreshed (conventions
  §6 REPLACED with the two-site rule + §§3/5/7/8/9 amended, project-structure,
  architecture); gate green (`ALL CHECKS PASSED`, exit 0, 262 tests). Q1 status:
  full fix implemented; OP-T5-1..9 stay PENDING for the operator Windows GUI pass
  (container success is never GUI evidence; the 4.5a verification report carries the
  V1–V36 evidence, Q1 closes only on OP-T5-9). Next is 4.5a verification and 4.5b
  adherence, plan/spec/review artifacts commit at 4.6. The uncommitted 4.1a spec
  entries below stay in this file and land with this task's code+docs commit.
- Operator feedback Task 5 4.1a amendment (2026-12-14): the user approved the full
  Q1 fix, superseding Q1-A1. Amended
  `.kilo/plans/20261214-feedback-task5-pause-all-frontend-spec.md` with R17–R24,
  V27–V36 and OP-T5-9: the existing post-render drain now must return an
  accepted-change flag, the shell requests one immediate follow-up only for accepted
  Create/Apply/History-list mutations, and the RUNNING-only 250 ms cadence stays
  independent. Empty/no-op/excluded drains cannot self-schedule; OpenInfo,
  SaveDetails and OpenHistoryRestoreDialog exclusions are documented precisely.
  Pause-all R1–R16/V1–V26/OP-T5-1..8 remain unchanged apart from the stated Q1
  precedence. Q1 remains OPEN pending Windows OP-T5-9. Specification-only: no
  `src/` changes or gate run; next is Task 5 4.1b planning.
- Operator feedback Task 5 4.1a (2026-12-14): created
  `.kilo/plans/20261214-feedback-task5-pause-all-frontend-spec.md` with R1–R16,
  V1–V26 and OP-T5-1..8. It pins a thin private `pause_all_button.rs` beside
  `New timer`, the existing RUNNING-only `running_timers()` slice (no AppState
  change), ascending-id `Apply(Pause)` actions, stale-transition drain behavior,
  an independent global 300 ms gate, cap-safe drain/debounce tests and operator
  checks. Static Q1 analysis confirms Pause-all reaches the same
  last-running→no-running post-drain risk; Q1 remains unreproduced/open, and the
  proposed Q1-A1 immediate post-Apply repaint requires explicit planner approval
  in 4.1b. This was specification-only: no `src/` changes or gate run; next is
  Task 5 4.1b planning.
- Operator feedback Task 4 4.2–4.4 (2026-12-14): History Remove/Restore implemented
  per `20261214-feedback-task4-history-remove-restore` (session-only in-memory temp
  vector in the new private child `app_state/history_removals.rs` — DB rows never
  deleted, temp EMPTY at every app open by construction; `reload_from_db` partitions
  stopped rows so removals survive reloads; confirmed Restore drains → dedups → sorts
  stop-timestamp/id descending → ONE reconciliation reload; per-card `Remove` on
  Stopped cards and a conditional `Restore` row above the History scroll; real
  `egui::Modal` confirm `Restore <X> removed timers?` with Yes→No→backdrop/Escape
  `should_close()` precedence and one-shot No focus; three payload-light `TabAction`s
  drained clock-free through the dialog-extended `ActionDrain`; timer-keyed
  `RemoveHistoryTimer` plus two independent global 300 ms Restore gates;
  `HISTORY_ACTION_SPACING` 8.0 the only new style token; 200-line caps met via the
  `app_state_sources.rs` DTO and `tempus_deck_app/window.rs` behavior-unchanged
  extractions; 16 new egui-free tests across `app_state_history_tests` /
  `action_drain_history_tests` / `history_restore_dialog_state_tests` /
  `app_state_ordering_tests` / `debounce_tests`); docs refreshed (conventions §§3–5/7/8/
  10/11 + new §13, project-structure, architecture); gate green (`ALL CHECKS PASSED`,
  exit 0, 250 tests). OP-T4-1..9 stay PENDING for the operator Windows GUI pass
  (container success is never GUI evidence); next is 4.5a verification and 4.5b
  adherence, plan/spec/review artifacts commit at 4.6. The uncommitted 4.1a spec
  entry below stays in this file and lands with this task's code+docs commit.
- Operator feedback Task 4 4.1a (2026-12-14): created
  `.kilo/plans/20261214-feedback-task4-history-remove-restore-frontend-spec.md`
  with R1–R22, V1–V29 and OP-T4-1..9 covering the session-only in-memory
  History temp vector, private child-module plus AppStateSources/shell extraction
  plans for the 200-line caps, deferred actions and independent debounce gates,
  the real egui 0.31.1 Modal confirm/cancel behavior, reload/restore ordering,
  info-window closing, egui-free tests and restart semantics. This was
  specification-only: no `src/` changes or gate run; next is Task 4 4.1b planning.
- Operator feedback Task 3 4.2–4.4 (2026-12-14): double titles removed and History
  newest-first implemented per `20261214-feedback-task3-titles-history-order` (three
  inner `ui.heading` calls deleted in `tabs.rs` — the selector row is the sole tab
  title; dedicated `SELECT_STOPPED_TIMER_IDS_BY_STATE_SQL`
  (`ORDER BY stopped_at DESC, id DESC`) selected only for `TimerState::Stopped` in
  `timer_reader.rs` so History rebuilds reload-only with no `app_state.rs`
  production edit; three new stop-timestamp/tie/reload-stability ordering tests in
  `app_state_ordering_tests.rs`); docs refreshed (conventions §3, project-structure,
  architecture); gate green (`ALL CHECKS PASSED`, exit 0, 234 tests). OP-T3-1..5
  stay PENDING for the operator Windows GUI pass (container success is never GUI
  evidence). The uncommitted 4.1a spec entry below stays in this file; both land
  with this task's commit, plan/spec artifacts are committed at the 4.6 step.
- Operator feedback Task 3 4.1a (2026-12-14): created
  `.kilo/plans/20261214-feedback-task3-titles-history-order-frontend-spec.md` with
  R1–R13, V1–V18 and OP-T3-1..5 covering removal of the three inner tab headings,
  dedicated stopped-query SQL ordering by `stopped_at DESC, id DESC`, reload-only
  History rebuilds, three out-of-order/tie/reload-stability tests and the 198-line
  `app_state.rs` no-production-edit budget. This was specification-only: no `src/`
  changes or gate run; next is Task 3 4.1b planning.
- Operator feedback Task 2 4.2–4.4 (2026-12-14): card restyle implemented per
  `20261214-feedback-task2-card-restyle` (human `format_human_utc` display formatter +
  shared UTC decomposition in `iso_fields`, From/To labels, five Task 2 `style.rs`
  metrics, right-aligned 28-point lifecycle glyphs in 44-point debounced icon buttons,
  info-window rows aligned); docs refreshed (conventions §§4/11/12, project-structure,
  architecture); gate green (`ALL CHECKS PASSED`, exit 0, 231 tests). OP-T2-1..8 are NOT
  created here: they are recorded as PENDING by the 4.5a frontend-specialist verification
  report (Task 1 pattern — consolidated report + pending-operator checklist); next is 4.5a.
- Operator feedback Task 1 4.1a (2026-12-14): created
  `.kilo/plans/20261214-feedback-task1-window-sizing-frontend-spec.md` with R1–R16 and
  V1–V25 covering SQLite geometry restore, monitor-last clamping, both orientation
  formulas, resize guards, clean-exit/crash cadence, tests and operator checks. This
  was specification-only: no `src/` changes or gate run; next is Task 1 4.1b planning.
- Operator feedback Task 2 4.1a (2026-12-14): created
  `.kilo/plans/20261214-feedback-task2-card-restyle-frontend-spec.md` with R1–R20 and
  V1–V24 covering the 20/16-point name/timestamp hierarchy, From/To human UTC dates,
  shared std-only time decomposition, right-aligned 28-point lifecycle glyphs in
  44-point debounced buttons, info-window consistency, tests and OP-T2-1..8 checks.
  This was specification-only: no `src/` changes or gate run; next is Task 2 4.1b planning.
- Wave 3 (merged to `main` as `25ec50c`, pushed to `origin main`, branch deleted
  2026-12-13; Tasks 1–5 `[DONE]` in `20261209-todo-5-DONE`): backdating creation
  input; per-timer info window with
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
  to the update() arrangement). Planner amendment approved 2026-12-14: full fix
  IMPLEMENTED in Task 5 — the accepted-change immediate repaint of spec R17–R24
  (two post-drain repaint sites, §6 of the conventions). Q1 stays OPEN pending
  Windows operator confirmation (OP-T5-9) — container tests are not runtime proof
  and nothing gets patched during validation; sizing estimate-drift + monitor-None accepted
  risks with escalation rules (never local-constant tuning), README.md stale
  notes at ~lines 141/178 (Wave 6 pass), `scripts/dev-checks.sh` clippy runs
  WITHOUT `--all-targets` (test code not linted — recorded, conventions §9),
  Q2 APPDATA-fallback policy deferred. Checkpoint scheduling/restore is Wave 4;
  settings UI/defaults Wave 5 (incl. possible size-retention setting +
   vertical↔horizontal switch which must call `fit_window_to_content`).

## Immediate Next Steps

1. Operator Windows validation of the 20261214 feedback batch AND Wave 5 (all
   PENDING; container success is never GUI evidence). Run the consolidated
   pending checklists: OP-T1-01..05 (`.kilo/plans/20261214-feedback-task1-frontend-verification.md`
   §8), OP-T2-1..8, OP-T3-1..5, OP-T4-1..9, OP-T5-1..9 (each in its task's
   frontend-verification report §), plus the Wave 5 checklists OP-T1-1..10,
   OP-T2-1..6 and OP-T3-1..5 (each in its `20261217-wave5-task<n>-frontend-verification.md` §).
2. Q1 closure hinges on dated OP-T5-9 evidence; nothing gets patched during
   validation.
3. The fresh operator exe must be rebuilt from `main` (v0.4.0, now includes
   Wave 5) before validation — the `dist/` exe is still a pre-Wave-5 build.
   Use the cross-build + copy pattern documented in Environment Facts below.
4. Wave 6 is the next wave (Windows packaging/changelog/etc. — process strictly
   in order after operator validation of Waves 4/feedback-batch/Wave 5; each
   wave runs on its own `feat/<name>` branch).
5. Process waves strictly in order (each wave depends on the previous ones).
6. Do NOT add changelog entries until the working MVP (v1.0.0) exists (Wave 6).
7. Each wave runs on its own `feat/<name>` branch.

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
