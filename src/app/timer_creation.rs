//! egui-free DTO for one rated creation (Task 3 R12); the per-timer rate
//! decision is copied at click time. Public fields per the DTO exception.

use crate::domain::OffsetSegments;

#[derive(Debug, Clone, PartialEq)]
pub struct TimerCreation {
    pub initial_segments: OffsetSegments,
    pub hourly_rate: Option<f64>,
}

impl TimerCreation {
    /// The legacy unrated creation payload.
    pub fn without_rate(initial_segments: OffsetSegments) -> Self {
        Self {
            initial_segments,
            hourly_rate: None,
        }
    }
}
