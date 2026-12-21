//! Deferred user actions queued by tab content or info windows and applied by
//! the shell's post-render drain. Extracted from `tabs.rs` for the file cap.

use crate::domain::{OffsetSegments, TimerAction};
use crate::persistence::TimerDetailsUpdate;
use crate::settings::SettingsUpdate;

/// One user-initiated action applied by the shell's action drain after rendering.
pub enum TabAction {
    /// New timer with a copy of the initial HH/MM/SS draft offset and the
    /// per-timer rate decision copy; `None` = unchecked/unrated.
    CreateTimer {
        initial_segments: OffsetSegments,
        hourly_rate: Option<f64>,
    },
    Apply {
        timer_id: i64,
        action: TimerAction,
    },
    /// Open (or keep open, idempotently) the per-timer info window.
    OpenInfo {
        timer_id: i64,
    },
    /// Commit one info window's name and comment drafts together.
    SaveTimerDetails {
        update: TimerDetailsUpdate,
    },
    /// Hide one visible stopped History card in the session temp table.
    RemoveHistoryTimer {
        timer_id: i64,
    },
    /// Open the Restore confirmation prompt (a zero count never opens it).
    OpenHistoryRestoreDialog,
    /// Confirmed bulk restore of every removed timer.
    RestoreRemovedHistoryTimers,
    /// One granular settings change captured at click time; persisted by the
    /// drain through `AppState`, never inline in a renderer.
    UpdateSettings {
        update: SettingsUpdate,
    },
}
