# Future Features (Post-MVP Roadmap)

Repository-level roadmap for TempusDeck. This file is NOT part of the app and is
NOT a TODO file: the items below are deferred, with no wave assigned; scope and
timing are decided later by the user/planner. `brief.md` and `product.md` point
here as the single roadmap reference.

## Data Portability

- **Import/export timers + settings**: export all timers (running, paused, and
  stopped/history) and all settings to a portable file; import restores them.
  File format and import-conflict policy are defined when the item is scheduled.

## Reset Actions

- **Reset settings**: restore every setting to its default value.
- **Reset timers history**: remove ALL history (stopped timers). This is the
  only planned way to permanently delete history rows; the session-level History
  Remove/Restore shipped on 2026-12-14 never deletes database rows.

## Deferred (from the original brief)

- **Windows system tray icon**: status icon in the Windows notification area.
- **CSV summary export**: download/export a summary in CSV.
- **History search/filtering**: search and filter the history list. (History
  removal/restoration for the session already exists since 2026-12-14.)
