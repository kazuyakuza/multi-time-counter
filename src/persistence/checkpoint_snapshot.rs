//! Single-row checkpoint snapshot DTO.

use crate::domain::{TimerState, UnixSeconds};

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CheckpointSnapshot {
    pub active_timer_id: Option<i64>,
    pub snapshot_state: TimerState,
    pub saved_at: UnixSeconds,
}
