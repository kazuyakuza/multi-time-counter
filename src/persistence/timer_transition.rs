//! Request to apply one action to a stored timer at a given time.

use crate::domain::{TimerAction, UnixSeconds};

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TimerTransition {
    pub timer_id: i64,
    pub action: TimerAction,
    pub at: UnixSeconds,
}
