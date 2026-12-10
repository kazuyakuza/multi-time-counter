# Context

## Current Work Focus

Wave 2 (egui App Shell & Tabs) is **implemented, validated and merged**
(2026-12-10, Critical Workflow session): real eframe app shell in `src/app/`
(boot wiring, SQLite open at boot, machine timezone), three-tab skeleton
(Running / History / Settings placeholder), timer cards with live HH:MM:SS
readout + state-valid buttons + 300 ms debounce, creation-as-start wired
through the Wave 1 domain/persistence layer, and live ticking (250 ms
repaint cadence, running-only). Container gate green (`ALL CHECKS PASSED`,
exit 0, 144 tests); Windows cross-build exit 0. Next: Wave 3.

## Recent Changes

- Wave 2 executed on branch `feat/wave2-egui-app-shell-tabs` (merged to
  `main` fast-forward, pushed to `origin main`; feature branch deleted).
  All 5 TODO tasks marked `[DONE]`; TODO file renamed
  `20261209-todo-4-wave2-app-shell-tabs-DONE.md`.
- New dependency: `iana-time-zone = "0.1"` (machine timezone at boot;
  `Cargo.lock` regenerated in-container; version stays 0.1.0).
- `src/app/` (11 files): `tempus_deck_app.rs` (eframe::App, single
  `now_unix()` read per frame, post-drain `request_repaint_after(250ms)`
  gated by `has_running_timers`), `app_state.rs` + `app_state_tests.rs` +
  `app_state_ticking_tests.rs` (egui-free state over repositories,
  in-memory SQLite tests; `create_timer` = creation IS start;
  `apply(TimerTransition)`), `boot_error.rs`, `tabs.rs` (TabView +
  Running/History/Settings), `timer_card.rs` (card widget, ISO default
  name, state-valid buttons, `TabAction` queue drained after render),
  `debounce.rs` (`DebounceClock`, 300 ms, keyed (id, action) + creation
  gate, injected `Instant` test seam), `clock.rs` (`now_unix`, sole
  `SystemTime::now()` site), `data_dir.rs` (`%APPDATA%\TempusDeck`
  resolution with fallback), `mod.rs`.
- `src/domain/timer_state.rs`: only additive change — `Hash` derive on
  `TimerAction` (needed as debounce key).
- Docs: `docs/egui-ui-conventions.md` (new; tabs, card composition,
  debounce, repaint rule, data flow, test placement, known gaps),
  consolidated verification report
  `.kilo/plans/20261209-wave2-consolidated-frontend-verification.md`,
  `.agent/project-structure.md` and `.agent/project-info/architecture.md`
  updated to Wave 2 reality (incl. Working Notes: repaint cadence, debounce,
  no per-frame DB reads, clock discipline).
- Version stays 0.1.0 (no bump until MVP v1.0.0, Wave 6).
- Known open items: Q1 stale-frame hypothesis (paused-only session → click
  Stop once → idle → card disappearance must not need another interaction;
  OPEN/ESCALATED in the consolidated report — do NOT fix silently; correct
  fix needs a planner amendment to the update() arrangement), README.md
  stale notes at lines ~141/178 ("planning-stage draft" + similar) deferred
  to Wave 6, `scripts/dev-checks.sh` runs clippy WITHOUT `--all-targets`
  (test code not linted — known gap, recorded in conventions §9), Q2
  APPDATA-fallback policy deferred. Data-dir resolution + app boot now done;
  checkpoint scheduling/restore is Wave 4; settings UI/defaults Wave 5;
  info window + name/comment editing + backdating input Wave 3.

## Immediate Next Steps

1. Start a NEW chat session and run the Critical Workflow on the next undone
   wave TODO file (Wave 3; check `.agent/todos/20261209/` for the next
   non-DONE file — todo-4 is now `-DONE`).
2. Process waves strictly in order (each wave depends on the previous ones).
3. Do NOT add changelog entries until the working MVP (v1.0.0) exists (Wave 6).
4. Each wave runs on its own `feat/<name>` branch.
5. Wave 3 must read `docs/egui-ui-conventions.md` and
   `.agent/project-info/architecture.md` "Working Notes for AI Agents"
   (repaint cadence, debounce pattern, immediate-mode data flow, gate).

## Environment Facts

- Host: Windows; NO Rust/Cargo on host. All Rust/Cargo work happens in a Docker
  container on the Alpine VM via the `alpine-vm` MCP (`vm_status` first).
- VM share path: `/multi-time-counter`. Container pin: `rust:1.99.1-bookworm`
  (modern base; img-scroller-style) + rustfmt + clippy + MinGW-w64 x86_64 +
  `x86_64-pc-windows-gnu` target.
- VM share is a VirtualBox vboxsf mount owned `root:vboxsf` (gid 103), mode 770:
  Docker containers must run as root (compose service sets no `user:`); a
  non-root `-u uid:gid` pair cannot read the share.
- MCP caveat: cargo stderr may be missing from captured VM output — the command
  exit code is authoritative; logs under `logs/checks/` (gitignored).
- Reference projects: `C:\repo\img-scroller\` (egui + same container harness,
  including `scripts/dev-checks.sh` patterns) and
  [rust-youtube-streamer](https://github.com/kazuyakuza/rust-youtube-streamer) README
  build sections.
- Windows GUI smoke validation is manual (operator): see the operator
  checklist in the consolidated verification report (long-list scroll,
  live readout advancing, debounce re-enable, restart persistence, Q1 checks).
