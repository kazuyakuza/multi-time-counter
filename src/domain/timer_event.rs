use crate::domain::unix_seconds::UnixSeconds;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EventKind {
    Started,
    Paused,
    Resumed,
    Stopped,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TimerEvent {
    kind: EventKind,
    at: UnixSeconds,
}

impl TimerEvent {
    pub fn new(kind: EventKind, at: UnixSeconds) -> Self {
        Self { kind, at }
    }

    pub fn kind(&self) -> EventKind {
        self.kind
    }

    pub fn at(&self) -> UnixSeconds {
        self.at
    }
}
