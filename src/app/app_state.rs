//! egui-free application state: timers loaded by state plus the operations the
//! UI may invoke — `create_timer` (creation IS start), `apply` (transition) and
//! `update_details` (a name/comment-only persisted edit). Persistence goes
//! through `TimerRepository` and window geometry through `WindowGeometryStore`;
//! the UI layer never writes to the database directly. `active_timers_newest_first`
//! is a merged running ∪ paused view ordered by creation id descending, rebuilt
//! only in `reload_from_db`. `stopped_timers` is the visible History list;
//! session-only removals live in `history_removals` and never persist. An
//! in-memory by-id lookup spans the active and visible stopped lists.
//! Crash-checkpoint persistence goes through the owned `CheckpointStore`
//! (child `checkpointing`); the geometry accessors live in `geometry`.

use std::path::{Path, PathBuf};

use crate::domain::{
    InitialOffset, OffsetSegments, Timer, TimerStartRequest, TimerState, UnixSeconds,
};
use crate::persistence::{
    StorageError, StoredTimer, TimerDetailsUpdate, TimerRepository, TimerTransition,
    TimerUpdateError,
};

use super::app_state_sources::AppStateSources;
use super::checkpoint_store::CheckpointStore;
use super::exit_behavior::ExitBehaviorStore;
use super::window_geometry::WindowGeometryStore;

mod checkpointing;
mod exit_behavior;
mod geometry;
mod history_removals;
use history_removals::HistoryRemovals;

pub struct AppState {
    repository: TimerRepository,
    window_geometry_store: WindowGeometryStore,
    checkpoint_store: CheckpointStore,
    exit_behavior_store: ExitBehaviorStore,
    machine_timezone: String,
    database_path: PathBuf,
    running_timers: Vec<StoredTimer>,
    paused_timers: Vec<StoredTimer>,
    stopped_timers: Vec<StoredTimer>,
    active_timers_newest_first: Vec<StoredTimer>,
    history_removals: HistoryRemovals,
}

impl AppState {
    pub fn new(sources: AppStateSources) -> Result<Self, StorageError> {
        let mut state = Self {
            repository: sources.repository,
            window_geometry_store: sources.window_geometry_store,
            checkpoint_store: sources.checkpoint_store,
            exit_behavior_store: sources.exit_behavior_store,
            machine_timezone: sources.machine_timezone,
            database_path: sources.database_path,
            running_timers: Vec::new(),
            paused_timers: Vec::new(),
            stopped_timers: Vec::new(),
            active_timers_newest_first: Vec::new(),
            history_removals: HistoryRemovals::default(),
        };
        state.reload_from_db()?;
        Ok(state)
    }

    pub(crate) fn reload_from_db(&mut self) -> Result<(), StorageError> {
        self.running_timers = self.repository.list_by_state(TimerState::Running)?;
        self.paused_timers = self.repository.list_by_state(TimerState::Paused)?;
        let loaded_stopped = self.repository.list_by_state(TimerState::Stopped)?;
        self.stopped_timers = self.history_removals.partition_stopped_rows(loaded_stopped);
        self.active_timers_newest_first = self.running_timers.clone();
        self.active_timers_newest_first
            .extend(self.paused_timers.iter().cloned());
        self.active_timers_newest_first
            .sort_by_key(|stored_timer| std::cmp::Reverse(stored_timer.id()));
        Ok(())
    }

    pub fn running_timers(&self) -> &[StoredTimer] {
        &self.running_timers
    }

    pub fn paused_timers(&self) -> &[StoredTimer] {
        &self.paused_timers
    }

    /// Merged running ∪ paused view, creation id descending (newest first).
    /// Rebuilt only in `reload_from_db`; order depends solely on the persisted
    /// creation id, so pause/resume keeps every card in place, a new timer
    /// appears first and a stopped timer disappears.
    pub fn active_timers_newest_first(&self) -> &[StoredTimer] {
        &self.active_timers_newest_first
    }

    pub fn stopped_timers(&self) -> &[StoredTimer] {
        &self.stopped_timers
    }

    pub fn machine_timezone(&self) -> &str {
        &self.machine_timezone
    }

    pub fn database_path(&self) -> &Path {
        &self.database_path
    }

    /// `true` while at least one loaded timer is in `Running` state; drives the
    /// shell's repaint-on-tick decision (T4-D1: in-memory read, never a DB query).
    pub(crate) fn has_running_timers(&self) -> bool {
        !self.running_timers.is_empty()
    }

    /// Creation IS start (Wave 1 lifecycle): the timer is persisted directly in
    /// `Running`. The segments are validated by the domain (`InitialOffset::from_segments`),
    /// which backdates `started_at` and the `Started` event; the timezone is the
    /// machine timezone captured at boot; name/comment/rate stay unset.
    pub fn create_timer(
        &mut self,
        now: UnixSeconds,
        initial_segments: OffsetSegments,
    ) -> Result<(), TimerUpdateError> {
        let initial_offset = InitialOffset::from_segments(initial_segments)?;
        let request = TimerStartRequest {
            name: None,
            comment: None,
            timezone: self.machine_timezone.clone(),
            hourly_rate: None,
            initial_offset,
        };
        let timer = Timer::start(request, now)?;
        self.repository.save(&timer)?;
        self.reload_from_db()?;
        Ok(())
    }

    /// Applies one state-valid action through the persistence layer and
    /// reloads the lists. Errors return early WITHOUT reloading; the UI layer
    /// reloads defensively (T3-D5).
    pub fn apply(&mut self, transition: TimerTransition) -> Result<(), TimerUpdateError> {
        self.repository.apply_transition(transition)?;
        self.reload_from_db()?;
        Ok(())
    }

    /// In-memory lookup across the active and stopped lists; `None` when the
    /// id is absent. Opening an unknown id stays a silent no-op — this lookup
    /// never reads the database (R13/V66).
    pub fn stored_timer_by_id(&self, timer_id: i64) -> Option<&StoredTimer> {
        self.active_timers_newest_first()
            .iter()
            .find(|stored_timer| stored_timer.id() == timer_id)
            .or_else(|| {
                self.stopped_timers()
                    .iter()
                    .find(|stored_timer| stored_timer.id() == timer_id)
            })
    }

    /// Applies a name/comment-only details update through the repository and
    /// reloads the lists once on success. On error it returns early WITHOUT
    /// reloading — the drain records the inline error and reloads defensively
    /// (R15/V64/V65).
    pub fn update_details(&mut self, update: TimerDetailsUpdate) -> Result<(), TimerUpdateError> {
        self.repository.update_details(update)?;
        self.reload_from_db()?;
        Ok(())
    }
}

#[cfg(test)]
#[path = "app_state_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "app_state_ticking_tests.rs"]
mod ticking_tests;

#[cfg(test)]
#[path = "app_state_ordering_tests.rs"]
mod ordering_tests;

#[cfg(test)]
#[path = "app_state_backdating_tests.rs"]
mod backdating_tests;

#[cfg(test)]
#[path = "app_state_test_helpers.rs"]
pub(super) mod test_helpers;

#[cfg(test)]
#[path = "app_state_details_tests.rs"]
mod details_tests;

#[cfg(test)]
#[path = "app_state_history_tests.rs"]
mod history_tests;
