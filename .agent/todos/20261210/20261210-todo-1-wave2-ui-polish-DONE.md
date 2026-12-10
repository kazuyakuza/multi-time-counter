# Wave 2 Follow-up — UI Polish & Fixes

> **Context (applies to all tasks):** All Rust/Cargo commands execute inside a Linux
> container on the Alpine VM (host has no Rust/Cargo). Alpine VM running with the
> project at `/multi-time-counter`; Docker + Compose ONLY on the VM; agents use the
> `alpine-vm` MCP — `vm_status` first. Gate:
> `docker compose -f /multi-time-counter/docker-compose.yml run --rm rust sh scripts/dev-checks.sh`.
> Builds on Wave 2 (app shell, tabs, cards, ticking — all merged to `main`).
> Authority: `.agent/project-info/brief.md`; UI conventions: `docs/egui-ui-conventions.md`.
> **Front-end related wave**: the Critical Workflow applies the frontend-specialist
> steps (4.1a spec update, 4.5a verification) to its UI tasks.

> **Operator validation from Wave 2 (fact, not a task):** new timer / pause /
> resume / stop verified working, including app close+reopen; DB confirmed at
> `C:\Users\<user>\AppData\Roaming\TempusDeck\tempusdeck.sqlite3`.

## Tasks

### Task 1: No console window on Windows [DONE]

- Running `tempusdeck.exe` on Windows opens a console/cmd window alongside the
  GUI. Prevent it (Windows subsystem fix in the binary entry point, e.g.
  `windows_subsystem = "windows"` attribute in `main.rs` — console must stay
  available in debug/test builds where useful; decide and encode one policy).

### Task 2: Readability & visual hierarchy overhaul [DONE]

- Font is too thin and small, hard to see — make the UI font larger and more
  readable app-wide (egui `TextStyle` sizing).
- Timer name must be bold (or similar emphasis) and visually separated from
  the rest of the card content.
- Timer readout must be bigger/more prominent (it is the card's primary info).
- Overall spacing/hierarchy pass on the timer card: too many elements crowd
  the card today; establish clear primary (elapsed readout) / secondary
  (name, start date) / tertiary (buttons) levels. Keep the default egui font
  family (no custom font files in this wave unless trivially required).

### Task 3: Stable running-list order (newest first, no reordering on state change) [DONE]

- The Running tab shows ONE list containing running AND paused timers, ordered
  newest first (last created at top, creation id descending).
- Pausing/resuming a timer must NOT move its card: the card stays in its
  position in the list; only its state (readout frozen/active and buttons)
  changes. Stopping removes it from the list (to History) as today.
- Replace the current two-group (running group then paused group) rendering
  with this single stable list.

### Task 4: History shows both ISO dates [DONE]

- History cards must show BOTH the started ISO date/time AND the stopped
  ISO date/time (currently only the stop date is shown).

### Task 5: Window starts sized to fit the timer list [DONE]

- The app window must open sized to fit the timer list content (width and
  height), with max height capped by the screen resolution (never larger than
  the screen). Content smaller than a sensible minimum → use the minimum.
- Every time the app opens it performs this fit-to-content resize (same
  behavior on every launch).
- The future vertical ↔ horizontal layout switch (Wave 5) must apply the same
  fit-to-content resize on switch. (Structure hooks now; the switch itself
  arrives in Wave 5.)
- Future note (do NOT implement now): a Wave 5 setting may let the user keep
  a manually-set window size instead of auto-fit.

### Task 6: Front-end spec update + verification + docs [DONE]

- Update the Wave 2 front-end technical spec (4.1a) with these requirements
  (console-free launch, readability hierarchy, stable running order, both
  history dates, fit-to-content window sizing) before implementing Tasks 1–5,
  and produce the 4.5a verification report after implementation.
- Update `docs/egui-ui-conventions.md` (font sizing policy, card hierarchy,
  stable ordering rule, window sizing rule), `.agent/project-structure.md`,
  and `.agent/project-info/architecture.md` to the new reality.
