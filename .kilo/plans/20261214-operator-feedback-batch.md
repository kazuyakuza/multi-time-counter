# Global Plan — 20261214 Operator Feedback Batch (TODO `20261214-todo-1.md`)

Source: user chat request (2026-12-14). TODO file:
`.agent/todos/20261214/20261214-todo-1.md` (6 tasks, Pattern C).
Branch name: `feat/operator-feedback-batch`. Version: 0.1.0 → **0.2.0** (step 3;
policy "bump between waves" recorded in Task 6).

## Global pre-analysis

Environment constraints (unchanged from context.md):

- All Rust/Cargo commands run in the Docker container on the Alpine VM via the
  `alpine-vm` MCP (`vm_status` first). Host has no Rust/Cargo.
- Gate: `scripts/dev-checks.sh` (fmt-check, check, test, clippy) must pass after
  every `src/` change; exit code is authoritative.
- No per-frame DB reads; actions drain via `ActionDrain` post-render; debounce
  gates every click; style constants only in `app/style.rs`; repaint cadence
  rule preserved (one `request_repaint_after` site, running-only).
- Current state: Wave 3 merged (`25ec50c`), version 0.1.0, tabs render inner
  headings (`tabs.rs` 93/145/156), `main.rs` launch-fits content + one-shot
  `fit_window_to_content` on first frame (no persistence of user resize — the
  Task 1 bug), `stopped_timers()` ordering unverified (Task 3 verifies/orders),
  History is read-only today (Task 4 adds Remove/Restore — brief says
  "deletion … future features"; user now overrides).

Technical & architecture decisions taken (encoded for the per-task plans):

1. **Window geometry persistence**: store last user window inner size
   (and position) in the SQLite `settings` table (existing `SettingsRepository`
   key/value) — written on close/exit only, read once at boot. The launch
   fit-to-content sizing is REPLACED by: restore persisted size if present,
   else current content estimate; one-shot monitor clamp stays (never larger
   than screen — fixes the oversized-height bug). `fit_window_to_content`
   remains but is invoked ONLY on an orientation switch (Wave 5 calls it);
   Task 1 implements the two mode-specific sizing functions and the min-size
   guards (vertical: width >= card width; horizontal: height >= card height)
   as egui-free helpers in `window_sizing.rs` with tests.
2. **Human-readable dates**: new pure formatter in `time/` (e.g.
   `format_human` — "YYYY-MM-DD HH:MM" or localized-ish "14 Dec 2026 17:05";
   plan picks a fixed human format, std-only, reusing `iso_fields`/`civil_date`
   decomposition). Card + info window use it; ISO remains the storage format.
3. **Card restyle**: all sizes as new `style.rs` constants (name small-bold,
   timestamps smaller); "From:"/"To:" labels; pause/stop/resume become
   large icon buttons (`egui::Button::new(RichText::new("⏸").size(...))`-style
   glyphs) laid out on the same horizontal row as the elapsed counter,
   right-aligned. Debounce + state-validity preserved (running: pause+stop;
   paused: resume+stop).
4. **History Remove/Restore**: temp table is an in-memory `AppState` member
   (Vec of removed `StoredTimer`), session-scoped; NO DB schema change and NO
   DB deletion — history rows are only hidden. Cleanup policy chosen: **on app
   open** (in-memory state is empty at boot by construction; documented).
   "Restore" confirm pop-up is a modal `egui::Window`-style dialog or
   `egui::Modal`-like overlay; Yes restores (reinserts into the in-memory
   stopped list + `reload_from_db`) and empties the temp table. Remove/restore
   actions go through the `TabAction` queue + debounce like all actions.
5. **History ordering**: stopped timers sorted by stop event/id descending
   (newest first), rebuilt in `reload_from_db` only (mirrors the active-list
   rule; pause/resume-like edits never reorder).
6. **Pause all**: one `TabAction::PauseAll` (or N queued `Apply(Pause)` — plan
   picks queuing one `Apply` per running timer id at click time, reusing the
   existing drain path; button disabled when `running_count == 0`, debounced
   under the creation-style independent gate key).
7. **Double titles**: delete the three `ui.heading(...)` lines inside tab
   renderers (selector row already names the tab).
8. **Roadmap file**: `docs/FUTURE-FEATURES.md` (repo-level roadmap, not app
   code); brief/product "Future Features" sections point to it.
9. **Settings-file-beside-exe**: recorded as a Wave 5 requirement + brief
   update; final mechanism (plain file path resolution relative to exe, format,
   precedence vs DB `settings` table) is decided in the Wave 5 plan, not here.
10. **About section**: added to the Wave 5 TODO (Settings tab end, version
    from the version constant); not implemented in this batch.

Non-task answer (user item 9): the "things to confirm working" list already
exists — operator checklists OP-1..OP-11 in
`.kilo/plans/20261213-wave3-consolidated-frontend-verification.md` (section 4,
all PENDING) and the Wave 2 consolidated verification report. Planner will
point the user to them at the end; this batch will extend the checklist with
the new behaviors (resize persistence, From/To, Remove/Restore, Pause all).

## Front-end related per task (for 4.1a / 4.5a)

- Task 1: front-end YES (window sizing/shell).
- Task 2: front-end YES (card rendering).
- Task 3: front-end YES (tabs rendering + ordering shown in UI).
- Task 4: front-end YES (History tab UI + pop-up).
- Task 5: front-end YES (Running tab button).
- Task 6: front-end NO (docs/TODO/roadmap/brief edits only).

## Step list (each entry = separate `task` tool invocation)

- Step 2: Git Feature Branch Setup (`feat/operator-feedback-batch`) => implementer
- Step 3: Version Update 0.1.0 → 0.2.0 (`chore: bump version to 0.2.0`) => implementer
- Task 1: 4.1a Front-end Spec => frontend-specialist
- Task 1: 4.1b Implementation Plan => architector
- Task 1: 4.2 Implementation => implementer
- Task 1: 4.3 Review (code-reviewer ∥ code-simplifier) → 4.3-fix => implementer
- Task 1: 4.4 Documentation => docs-specialist
- Task 1: 4.5a Front-end Verification => frontend-specialist
- Task 1: 4.5b Plan Adherence => architector
- Task 1: 4.6 Completion ([DONE] + commit) => implementer
- Task 2: 4.1a … 4.6 (same cycle) => frontend-specialist / architector / implementer / reviewers / docs-specialist / frontend-specialist / architector / implementer
- Task 3: 4.1a … 4.6 (same cycle)
- Task 4: 4.1a … 4.6 (same cycle)
- Task 5: 4.1a … 4.6 (same cycle)
- Task 6: 4.1b … 4.6 (no 4.1a — not front-end; docs/TODO edits, container gate only if touched)
- Step 5: TODO File Completion (rename `-DONE`, tmp cleanup, merge to `main`, push `origin` ONLY) => implementer

## Risk notes

- Q1 stale-frame (paused-only session → stop) remains OPEN/ESCALATED — do not
  fix silently in this batch; if Task 5 (Pause all) interacts with it, flag.
- Monitor-size `None` risk at boot (recorded) — Task 1 keeps the accepted
  escalation rule: never local-constant tuning.
- History Remove/Restore must NOT touch the DB (no deletion); restoring a
  timer already reloaded elsewhere must be idempotent.
- Per-workflow: creation/switch branch restricted to step 2; version bump
  restricted to step 3; push restricted to step 5 (origin only).
