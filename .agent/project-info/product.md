# Product

## Problem

Users who bill by the hour (freelancers, consultants, etc.) need to track several
parallel activities (per client, per task), see exactly when each activity started,
stopped, or paused, keep a permanent history, and optionally compute money per timer
from an hourly rate. Existing tools are web-based, subscription SaaS, or lack
per-timer rates and full event history.

## Product Goals

- **TempusDeck** is a local, private, offline-first Windows desktop tool for running
  multiple counting timers simultaneously.
- Fast, reliable, auditable: every start, pause/resume cycle, and stop is recorded
  with ISO date/time and can be reviewed in a per-timer info window.
- Accurate time accounting based on persisted timestamps — immune to app closure
  or crashes.
- Simple, clean single-window UI (plus an info window) with adaptive
  vertical/horizontal layout.

## User Experience Summary

- Three main tabs: **Running** (running + paused timers), **History** (stopped;
  entries can be removed for the current session and restored via a Restore
  button — the underlying history data is never deleted), and **Settings**.
- Each timer is always displayed as HH:MM:SS; per-timer state-valid buttons only
  (start, pause, resume, stop), with a short debounce to prevent double-clicks.
- Per-timer info window: name, comment, start/stop ISO dates, all pause/resume
  events, timezone, and hourly rate/cost when applicable; name and comment remain
  editable.
- Hourly rate mode (off by default): generic money symbol, default rate, per-timer
  opt-out at start, rate immutable afterwards, live total shown next to the start
  date.
- Layout orientation (vertical default / horizontal) is a global setting that also
  applies to the Settings tab.
- Settings are persisted both in the local database and in a portable settings
  file stored next to the executable (mechanism finalized in Wave 5).

## Non-Goals

- No cloud sync, user accounts, or online services.
- No cross-platform support (macOS/Linux) in v1 — Windows desktop only.
- No real currencies (generic money symbol only).
- No multi-language support in v1.

## Deferred Features (post-MVP, to define later)

Tracked in the repository roadmap file
[`docs/FUTURE-FEATURES.md`](../../docs/FUTURE-FEATURES.md): import/export timers +
settings, reset settings, reset timers history, Windows system tray icon, CSV
summary export, history search/filtering.
