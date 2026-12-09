//! A persisted timer together with its row id.

use crate::domain::Timer;

#[derive(Debug, Clone, PartialEq)]
pub struct StoredTimer {
    id: i64,
    timer: Timer,
}

impl StoredTimer {
    pub(super) fn new(id: i64, timer: Timer) -> Self {
        Self { id, timer }
    }

    pub fn id(&self) -> i64 {
        self.id
    }

    pub fn timer(&self) -> &Timer {
        &self.timer
    }

    pub(super) fn into_timer(self) -> Timer {
        self.timer
    }
}
