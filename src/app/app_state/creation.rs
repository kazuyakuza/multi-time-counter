//! `AppState` creation methods (moved from `app_state.rs` for the file cap,
//! Task 3 R15). The per-timer rate decision is validated by `Timer::start`
//! at the domain boundary; nothing auto-fills from settings (R12).

use crate::domain::{InitialOffset, OffsetSegments, Timer, TimerStartRequest, UnixSeconds};
use crate::persistence::TimerUpdateError;

use super::super::timer_creation::TimerCreation;
use super::AppState;

impl AppState {
    /// Existing creation path, unchanged for callers (R12): delegates with no rate.
    pub fn create_timer(
        &mut self,
        now: UnixSeconds,
        initial_segments: OffsetSegments,
    ) -> Result<(), TimerUpdateError> {
        self.create_rated_timer(now, TimerCreation::without_rate(initial_segments))
    }

    /// Rated creation path (R12): identical to the legacy path except the
    /// `hourly_rate` field taken from the caller's decision.
    pub fn create_rated_timer(
        &mut self,
        now: UnixSeconds,
        creation: TimerCreation,
    ) -> Result<(), TimerUpdateError> {
        let initial_offset = InitialOffset::from_segments(creation.initial_segments)?;
        let request = TimerStartRequest {
            name: None,
            comment: None,
            timezone: self.machine_timezone.clone(),
            hourly_rate: creation.hourly_rate,
            initial_offset,
        };
        let timer = Timer::start(request, now)?;
        self.repository.save(&timer)?;
        self.reload_from_db()?;
        Ok(())
    }
}
