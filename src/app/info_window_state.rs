//! Egui-free session state for the per-timer info windows: which timers
//! have a window open, each window's read-only `Timer` presentation
//! snapshot, its raw name/comment drafts, and its optional save-error text.
//! Owns open/close, snapshot synchronization, dirty comparison and save
//! success/failure reconciliation, the filtered pause/resume event view and
//! the pure counted-cost derivation. No egui, clock, SQL or repository
//! access (spec R12).

use std::collections::BTreeMap;

use crate::domain::{elapsed_seconds, DomainError, EventKind, Timer, TimerEvent, UnixSeconds};
use crate::persistence::StoredTimer;
use crate::time::SECONDS_PER_HOUR;

/// Several timers may have info windows open at once, at most one window
/// per timer (R12) — the map key enforces both structurally.
#[derive(Default)]
pub struct InfoWindows {
    sessions: BTreeMap<i64, InfoWindowSession>,
}

/// One open window's session state. The snapshot is never edited locally
/// and never written directly — `AppState` stays authoritative; snapshots
/// are replaced only at open/action synchronization boundaries (R12).
pub struct InfoWindowSession {
    open: bool,
    timer: Timer,
    name_draft: String,
    comment_draft: String,
    save_error: Option<String>,
}

impl InfoWindows {
    /// Public-to-app opening method: receives a `&StoredTimer`, extracts its
    /// id, and clones its `Timer` (R12).
    pub fn open(&mut self, stored_timer: &StoredTimer) {
        self.open_timer(stored_timer.id(), stored_timer.timer().clone());
    }

    /// Private two-argument constructor also used directly by the egui-free
    /// tests, so tests need no repository or `StoredTimer` constructor (R12).
    /// Idempotent (V66): an already-open id keeps its drafts, error and
    /// snapshot. Drafts initialize from `name()/comment().unwrap_or("")`,
    /// NOT from `display_name()` — an unnamed timer starts with a blank
    /// editor while its title/card keep the ISO fallback name (R12).
    fn open_timer(&mut self, timer_id: i64, timer: Timer) {
        let name_draft = timer.name().unwrap_or("").to_string();
        let comment_draft = timer.comment().unwrap_or("").to_string();
        self.sessions
            .entry(timer_id)
            .or_insert_with(|| InfoWindowSession {
                open: true,
                timer,
                name_draft,
                comment_draft,
                save_error: None,
            });
    }

    /// Closing discards uncommitted drafts and the inline save error; no
    /// confirmation dialog, implicit save or session restoration (R13).
    pub fn close(&mut self, timer_id: i64) {
        self.sessions.remove(&timer_id);
    }

    /// Sync primitive: replaces one open session's presentation snapshot.
    /// Dirty drafts and the save error are NEVER overwritten here (R13).
    /// Unknown ids are ignored (never opens).
    pub fn refresh_snapshot(&mut self, timer_id: i64, timer: Timer) {
        if let Some(session) = self.sessions.get_mut(&timer_id) {
            session.timer = timer;
        }
    }

    /// Sync primitive: closes and discards every session whose id is absent
    /// from the reloaded lists (R13: genuine absence only — Running→History
    /// movement is not absence because the stopped list is included upstream).
    pub fn close_absent(&mut self, present_ids: &[i64]) {
        self.sessions
            .retain(|timer_id, _| present_ids.contains(timer_id));
    }

    /// Post-success reconciliation (R15/V64): the saved session adopts the
    /// canonical reloaded name/comment values and clears its error. Call only
    /// AFTER the snapshots were synchronized. Unknown ids are ignored.
    pub fn reconcile_saved_drafts(&mut self, timer_id: i64) {
        if let Some(session) = self.sessions.get_mut(&timer_id) {
            session.name_draft = session.timer.name().unwrap_or("").to_string();
            session.comment_draft = session.timer.comment().unwrap_or("").to_string();
            session.save_error = None;
        }
    }

    /// Failure surface (R15/V65): stores the full `TimerUpdateError` display
    /// string for an open session; unknown ids are ignored silently.
    pub fn record_save_error(&mut self, timer_id: i64, error_text: String) {
        if let Some(session) = self.sessions.get_mut(&timer_id) {
            session.save_error = Some(error_text);
        }
    }

    #[allow(dead_code)]
    pub fn is_open(&self, timer_id: i64) -> bool {
        self.sessions.contains_key(&timer_id)
    }

    pub fn session_mut(&mut self, timer_id: i64) -> Option<&mut InfoWindowSession> {
        self.sessions.get_mut(&timer_id)
    }

    /// Ids of all open sessions, ascending (BTreeMap iteration order).
    pub fn open_session_ids(&self) -> Vec<i64> {
        self.sessions.keys().copied().collect()
    }
}

impl InfoWindowSession {
    pub fn is_open(&self) -> bool {
        self.open
    }

    /// Read-only presentation snapshot (title, readonly details, dirty base).
    pub fn timer(&self) -> &Timer {
        &self.timer
    }

    pub fn name_draft(&self) -> &str {
        &self.name_draft
    }

    pub fn comment_draft(&self) -> &str {
        &self.comment_draft
    }

    /// Mutable access for the text editors only.
    pub fn name_draft_mut(&mut self) -> &mut String {
        &mut self.name_draft
    }

    pub fn comment_draft_mut(&mut self) -> &mut String {
        &mut self.comment_draft
    }

    /// `true` when at least one raw draft differs from the snapshot's stored
    /// value (empty string when unset). Compound predicate split behind named
    /// helpers per the single-section boolean rule (R15).
    pub fn is_dirty(&self) -> bool {
        self.name_draft_is_dirty() || self.comment_draft_is_dirty()
    }

    fn name_draft_is_dirty(&self) -> bool {
        self.name_draft != self.timer.name().unwrap_or("")
    }

    fn comment_draft_is_dirty(&self) -> bool {
        self.comment_draft != self.timer.comment().unwrap_or("")
    }

    pub fn save_error(&self) -> Option<&str> {
        self.save_error.as_deref()
    }

    /// Called only on an accepted Save click, BEFORE the update is attempted;
    /// a later failure re-records the error (R15).
    pub fn clear_save_error(&mut self) {
        self.save_error = None;
    }

    /// All and only Paused/Resumed events in original source order (R16/V60):
    /// Started/Stopped are filtered out (they have dedicated rows); no
    /// truncation, paging, grouping, reversal or latest-only behavior.
    pub fn pause_resume_events(&self) -> impl Iterator<Item = &TimerEvent> {
        self.timer
            .events()
            .iter()
            .filter(|event| matches!(event.kind(), EventKind::Paused | EventKind::Resumed))
    }
}

/// Derived optional cost (R16): `Ok(None)` when no rate — never invent a
/// zero row; otherwise compute `elapsed_seconds(timer, now)?` and return
/// `rate × counted-seconds/3600`. No persisted rounding; the renderer maps
/// an `Err` to the `Cost: unavailable` row.
pub fn counted_cost(timer: &Timer, now: UnixSeconds) -> Result<Option<f64>, DomainError> {
    let Some(rate) = timer.hourly_rate() else {
        return Ok(None);
    };
    let counted_seconds = elapsed_seconds(timer, now)?;
    Ok(Some(
        rate.amount() * (counted_seconds as f64 / SECONDS_PER_HOUR as f64),
    ))
}

#[cfg(test)]
#[path = "info_window_state_tests.rs"]
mod state_tests;

#[cfg(test)]
#[path = "info_window_derived_tests.rs"]
mod derived_tests;
