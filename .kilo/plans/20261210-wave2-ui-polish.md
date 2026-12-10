# Global Plan — Wave 2 Follow-up: UI Polish & Fixes

> Source TODO: `.agent/todos/20261210/20261210-todo-1-wave2-ui-polish.md`
> Format: Pattern C — 6 tasks. Date: 2026-12-10. Baseline: `main` @ `34aa34a` (Wave 2 merged, clean tree).
> **FRONT-END RELATED**: tasks use the 4.1a spec-update / 4.5a verification sub-steps.
> User clarifications locked in:
> - Task 3 order: ONE list, newest first (last created at top); pause/resume never moves a card.
> - Task 5 sizing: fit width AND height to content; max height = screen resolution; fit on every app open; future Wave 5 setting may keep user size (note only, not implemented).

## Environment Constraints (all steps)

- Host has NO Rust/Cargo. All cargo via Alpine VM Docker (`alpine-vm` MCP, `vm_status` first):
  `docker compose -f /multi-time-counter/docker-compose.yml run --rm rust sh scripts/dev-checks.sh`
  (exit code authoritative; logs under gitignored `logs/checks/`). Gate must be green before every code commit.
- Final operator deliverable: fresh release exe copied to `dist/` (planner, step 6).

## Global Pre-Analysis

### Current facts (from Wave 2 HEAD)

- `main.rs`: thin bootstrap, 23 lines, no `windows_subsystem` attribute → console window appears.
- `tabs.rs`: `render_running_tab` renders TWO groups (running list then paused list), each via `render_cards`; `render_history_tab` shows name + "Stopped: <iso>" only; `provisional` helpers gone; ScrollArea wraps list content only.
- `timer_card.rs`: `TimerCard::show` renders name (plain label), elapsed via `format_hhmmss`, "Started:"/"Stopped:" ISO lines, `render_buttons` with `DebounceClock`; `CARD_SPACING = 8.0`.
- `app_state.rs`: `running_timers` / `paused_timers` / `stopped_timers` Vecs reloaded via `list_by_state` (persistence `ORDER BY id` ascending); `has_running_timers()` exists; `create_timer`/`apply` + `TimerTransition` drain queue in `tempus_deck_app::update`.
- `tempus_deck_app.rs`: `TICK_INTERVAL_MS=250`; repaint gated by `has_running_timers`; boot in `TempusDeckApp::new(cc)` (`boot_data_dir` → `Connection::open` → repos → tz → `AppState`).
- egui 0.31.1 / eframe 0.31.1 pinned; conventions doc `docs/egui-ui-conventions.md`; spec `.kilo/plans/20261209-wave2-app-shell-tabs-frontend-spec.md` (V1–V19 checklist).
- Known Wave 2 open item Q1 (paused-only stale frame after Stop) remains OPEN/escalated — do NOT fix silently in this wave; if Task 3's reordering touches the repaint arrangement, flag it to the planner instead of changing semantics.

### Key Technical & Architecture Decisions (fixed; planners/implementers follow, never re-decide)

1. **D-A Console-free release (Task 1)**: add to `src/main.rs` top:
   `#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]`.
   Policy: GUI-only subsystem in release builds; debug builds keep the console
   (useful for `cargo run` diagnostics). No other change; verify release
   cross-build still links (MinGW ok).
2. **D-B Style module (Task 2)**: new `src/app/style.rs` owning all visual constants
   and one `apply(ctx)` function: egui `ctx.style_mut` raising `TextStyle` sizes
   (Body ≥ 16px, Heading ≥ 22px range — exact values pinned by 4.1a update),
   keep default Proportional font family (no custom font files). `mod.rs`
   re-exports `style`. Applied once in `TempusDeckApp::new` (idempotent per app
   lifetime).
3. **D-C Card hierarchy (Task 2)**: inside `TimerCard::show`:
   name line uses `ui.add(egui::Label::new(egui::RichText::new(name).heading().strong()))`
   (or `ui.heading(RichText::strong(...))` — exact call pinned in 4.1a) followed by
   `ui.separator()`; elapsed readout rendered LARGE (monospaced `FontId::monospace(size)`
   via `RichText::monospace().size(...)`, exact px pinned in 4.1a — target clearly
   dominant vs body text); start/stopped ISO lines stay body size; buttons unchanged.
   Named constants for the sizes live in `style.rs` (no magic numbers in card code).
4. **D-D Stable running order (Task 3)**: single list = running ∪ paused, sorted by
   timer id DESCENDING (newest first). Implement as a new egui-free `AppState`
   method `active_timers_newest_first() -> &[StoredTimer]`-shaped output (owned
   merged Vec refreshed in `reload_from_db`; NOT a per-frame merge). Pause/resume
   never changes membership/order of this list (state stays within the card) —
   structural guarantee: the list is rebuilt only on `reload_from_db` (create/stop/
   error-recovery), so a pause/resume (which reloads) must preserve order because
   order derives solely from id sort, not from state. `tabs.rs` Running tab renders
   this one list; the two-group rendering is deleted. History/Settings untouched.
   Unit tests: merged list order (mixed running/paused ids), order stable after
   pause and after resume, empty state.
5. **D-E History both dates (Task 4)**: history card adds the "Started: <iso>" line
   above "Stopped: <iso>" (reuses `time::format_iso_utc` of start timestamp; `-`
   fallback rule as today). No state-model change.
6. **D-F Fit-to-content window (Task 5)**:
   - Restructure boot: `main.rs` performs the boot chain itself (data dir →
     Connection → repos → tz → `AppState`) BEFORE `run_native`, passes the
     preloaded `AppState` into `TempusDeckApp::with_state` (new constructor;
     `new(cc)` boot path removed or kept as `#[cfg(test)]`-only — pin one).
   - Content-size estimation: new egui-free `app/window_sizing.rs`:
     `content_size(timer_count, stopped_count, screen: Option<(f32,f32)>) -> (f32,f32)`
     using named constants (card width target, per-card height from Task 2's
     hierarchy, paddings, min window floor, tab-bar/heading allowance).
     Clamp: `min(content, screen)` when screen known; floor at min size.
     Unit tests: zero timers → min size; many timers → capped at screen height;
     width independent of count.
   - Screen resolution: obtained at first frame from egui viewport info
     (`ctx.input(|i| i.viewport()....)` — exact 0.31 API pinned in 4.1a update via
     Context7) and applied with
     `ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(w, h))` ONCE
     (guard flag `size_applied: bool` in `TempusDeckApp`), because the monitor size
     is not reliably available before the window exists. Initial
     `NativeOptions.viewport` inner size = `content_size(count, stopped, None)` so
     even the very first frame is close to final.
   - Every launch fits (no persistence of size in this wave). Wave 5 layout
     switch hook: expose `style`/sizing entry point documented in conventions
     (recompute on switch) — no switch implementation now.
   - NOTE: this touches the repaint/boot arrangement — implementer must NOT alter
     T3-D3 drain order or the repaint gating semantics (Q1 stays open).
7. **D-G Version**: stays `0.1.0` (no bump until MVP, Wave 6).
8. **D-H Tests**: new logic is egui-free (style constants, window sizing fn, merged
   list in AppState) → inline/`#[path]` tests as established; rendering files stay
   thin/untested. Files ≤ 200 lines (watch `timer_card.rs` 99→ grows with hierarchy;
   sanctioned split `card_layout.rs` if needed).
9. **D-I Spec & docs (Task 6)**: UPDATE the existing 4.1a spec
   (`20261209-wave2-app-shell-tabs-frontend-spec.md`) — append a "Wave 2 follow-up
   revision" section (do not rewrite history) covering all 6 tasks; new 4.5a
   verification report file for this wave; update `docs/egui-ui-conventions.md`
   (style policy, hierarchy, stable ordering, window sizing rules),
   `.agent/project-structure.md` (style.rs, window_sizing.rs),
   `.agent/project-info/architecture.md`.

## Task → front-end flag

- Task 1: front-end ✅ (launch behavior) — Tasks 2,3,4,5: front-end ✅ — Task 6: front-end ✅ (spec/report/docs).
- 4.1a spec update runs FIRST (covers Tasks 1–5), per workflow; Task 6's own cycle delivers the 4.5a report + docs.

## Global Step Sequence (each = separate `task` invocation)

- Step 2: Git Feature Branch Setup => implementer (`feat/wave2-ui-polish`; commit TODO file + plan artifacts first)
- Step 3: Version Update => implementer (verify 0.1.0, no bump per D-G)
- Task 6(part A): 4.1a Spec Update => frontend-specialist → appended revision section in the existing spec file (path returned)
- Task 1: 4.1b plan (architector) → 4.2 impl (implementer) → 4.3 review+simplifier (parallel) → 4.3-fix → 4.4 docs → 4.5a verify → 4.5b adherence → 4.6 [DONE]
- Task 2: same cycle (4.1b reads updated spec)
- Task 3: same cycle
- Task 4: same cycle
- Task 5: same cycle
- Task 6: 4.1b plan → 4.2 impl (4.5a consolidated report + docs) → 4.3 (+fix) → 4.4 docs pass → 4.5a verification-of-verification → 4.5b adherence → 4.6 [DONE]
- Step 5: TODO File Completion => implementer (rename `-DONE`, merge → main, push origin main ONLY)
- Step 6: Planner: refresh `context.md`, commit+push, build release exe → copy to `dist/tempusdeck.exe`, hand operator checklist + next-TODO text

## Per-Task Pre-Analysis (short)

- **Task 1 (no console)**: D-A only; one-line change + build verification; release exe must open GUI-only. Verify debug build unaffected.
- **Task 2 (readability)**: D-B + D-C; touches style.rs (new), timer_card.rs, tempus_deck_app.rs (style apply); visual verification is operator-side — static checks = constants + structure per updated spec.
- **Task 3 (stable order)**: D-D; touches app_state.rs (+tests), tabs.rs; guarantees via id-sorted rebuild; must not regress ScrollArea/empty-state/ticking.
- **Task 4 (history dates)**: D-E; touches timer_card.rs (history variant) + tabs.rs history path if needed.
- **Task 5 (window fit)**: D-F; touches main.rs, tempus_deck_app.rs, new window_sizing.rs (+tests); the most invasive task — run AFTER Tasks 2–4 so card height constants are final.
- **Task 6 (spec+report+docs)**: D-I; docs-only implementation step; gate not required (no src/ change) unless deviations force one.

## Risk Notes

- Task ordering matters: 1 → 2 → 3 → 4 → 5 → 6 (Task 5 depends on final card metrics from Task 2; Task 3 changes the list Task 2 styles).
- egui 0.31 API for viewport/monitor size and `ViewportCommand::InnerSize` must be verified via Context7 during 4.1a/4.1b (no guessing).
- Do not regress: debounce, repaint gating, `TabAction` drain order, ScrollArea boundaries, empty-state texts (all fixed decisions from Wave 2).
- If any change would alter Q1 semantics, STOP and escalate (Q1 open by design).
