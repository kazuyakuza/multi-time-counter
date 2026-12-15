# Project Brief

## Overview

**TempusDeck** (technical/repository name: `multi-time-counter`) is a native Windows desktop application written in **Rust** for running **multiple counting timers simultaneously**.

- **GUI framework**: [egui](https://github.com/emilk/egui) (pure Rust, immediate mode) — single native executable, no web stack.
- **Target platform**: Windows desktop only (v1).
- **Persistence**: local database (SQLite via `rusqlite` or equivalent) for timers
  and settings; settings are ALSO saved in a portable settings file stored next
  to the executable (Wave 5 decides the mechanism: file name/format and
  precedence vs the database). No cloud, no accounts, no sync.

## Problem Statement

Users who bill by the hour (freelancers, consultants, etc.) need to track several parallel activities (per client, per task), see exactly when each activity started/stopped/paused, keep a permanent history, and optionally compute money per timer from an hourly rate. Existing tools are web-based, subscription SaaS, or lack per-timer rates and full event history. TempusDeck is a local, private, offline-first desktop tool for this.

## Core Requirements

### Timer Model

- A timer is always displayed as **HH:MM:SS** (hours, minutes, seconds).
- Timer states and allowed transitions:
  - **Started** (running): can only be **paused** or **stopped**.
  - **Paused**: can only be **resumed** or **stopped**.
  - **Stopped**: final state; everything readonly **except name and comment**, which remain editable.
- Every **pause and resume** registers its ISO date/time. A timer may have **multiple pause/resume cycles**; all events are recorded and shown in the timer details.
- To prevent accidental double-clicks, action buttons are **disabled for a few milliseconds** after being used.
- Each timer shows **only the buttons valid for its current state** (start, pause, resume, stop).

### Timer Properties

- **Name** (string): optional; when not set, a default ISO date/time string is used. Editable anytime (running, paused, or stopped).
- **Comment** (string): optional. Editable anytime (running, paused, or stopped).
- **Start date**: full ISO date/time, always visible on running timers. If the user modified the initial time before starting, the stored start date is **backdated** (shifted back by the offset), so the timer behaves as if it had been started earlier.
- **Stop date**: full ISO date/time, shown on stopped timers.
- **Timezone**: the machine's local timezone at start is registered as a **timer property** and shown in the timer details. If the computer's timezone changes, only **new timers** use the new timezone; **running timers keep their initial timezone**.
- **Hourly rate** (see Hourly Rate Mode below): set at start time, immutable afterwards.

### Tabs

Three main tabs:

1. **Running timers list** — timers not yet stopped (running and paused states).
2. **History timers list** — stopped timers. A user may remove timers from the
   list for the current session (they go to a session temp table) and restore
   them with a **Restore** button; the database rows are never deleted. Search
   and filtering remain future features (see
   [`docs/FUTURE-FEATURES.md`](../../docs/FUTURE-FEATURES.md)).
3. **Settings**.

### Time Display Setting

- In settings, the user may **hide or show HH (hours) and SS (seconds) segments** of the time display, but **never both at once** — at least one segment must always be visible.
- MM (minutes) is always shown.

### Info Window

- For each running timer: name and start ISO date are always visible.
- For each stopped timer: end ISO date is also always visible.
- An **"info" button** on each timer opens a **second window** with full details: name, comment, start/stop ISO dates, all pause/resume events with dates, timezone, hourly rate/cost (if applicable).
- In the info window, the user may modify the timer's **name and comment** (all other data readonly, especially once stopped).

### Initial Time (Before Start)

- Before starting a new timer, the user can modify the initial time (usually 00:00:00), setting any of HH/MM/SS.
- Behavior: **backdated start time** — the timer's stored start date is shifted back by the initial offset; elapsed time therefore starts at the set value and the timer behaves as if it had been started earlier.

### Hourly Rate Mode

- An app setting (off by default) enables **hourly rate mode**.
- Currency is a **generic money symbol** (not a specific currency); a **default symbol and default hourly rate** are configured in settings when the mode is enabled.
- When the mode is active and the user starts a timer, the user can **uncheck the use of the hourly rate** and/or **modify the hourly rate** for that timer (default value pre-filled). The hourly rate **cannot be modified later**.
- If unchecked, the timer has **no hourly rate** and displays no rate/cost at all, even while the mode is enabled.
- When a timer has a rate, it is shown **next to the start ISO date**, together with the **live total = rate × current counted time**.
- Enabling/disabling the mode **never removes** the rate properties or totals from running or historical timers where they were set.

### App Close & Crash Recovery

- Running timers **keep counting while the app is closed**: start/pause/resume timestamps are persisted and elapsed time is recomputed from timestamps on reopen.
- Exit behavior setting (enabled by default): when the user tries to close the app **while timers are running**, a pop-up confirms exit. The setting offers the options:
  1. Do nothing (close directly)
  2. **Notify before close** (confirm dialog) — default
  3. Pause all running timers
  4. Stop all running timers
- Crash/system-crash safety (mechanism to be refined during implementation):
  - The app periodically saves a checkpoint timestamp (**every 5 minutes**).
  - The checkpoint is removed on clean exit.
  - On startup, if a checkpoint exists and its diff time exceeds 5 minutes, a pop-up offers to **restore running timers**.

### Visual Layout

- Two selectable orientations in settings: **vertical list (default)** or **horizontal list**.
- The layout option applies to the **entire app**, including the Settings tab (the user repositions/resizes the app window to best fit his workspace).

## Future Features (Deferred — to define later)

Deferred to post-MVP and tracked in the repository roadmap file
[`docs/FUTURE-FEATURES.md`](../../docs/FUTURE-FEATURES.md): import/export timers +
settings, reset settings, reset timers history, Windows system tray icon, CSV
summary export, history search/filtering.

## Non-Goals

- No cloud sync, user accounts, or online services.
- No cross-platform support (macOS/Linux) in v1.
- No currencies (generic money symbol only).
- No multi-language support in v1.

## Goals

- Fast, reliable, offline-first local desktop app.
- Full, auditable event history per timer (start, pause/resume cycles, stop, timezone).
- Accurate time accounting based on persisted timestamps (immune to app closure/crash).
- Simple, clean single-window UI (plus info window) with adaptive vertical/horizontal layout.

<!-- DO NOT DELETE NEXT SECTION -->

## Important Note for AI Agents

All agents working on this project MUST adhere to the workflows and rules outlined in [AI Agent Onboarding document](../../AGENTS.md).

Before starting any task:

1. **Review `AGENTS.md`**: is the primary source of instructions for agents.
2. **Follow Workflows**: follow the procedures defined in `.agent/WORKFLOWS.md`, especially the `.kilo/commands/critical-workflow.md`.

<!-- END DO NOT DELETE -->
