//! Internal carrier for one event row insertion.

use crate::domain::TimerEvent;

#[derive(Debug, Clone, Copy)]
pub(super) struct EventInsert {
    pub timer_id: i64,
    pub sequence_number: i64,
    pub event: TimerEvent,
}
