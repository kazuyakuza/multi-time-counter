#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TimerState {
    Running,
    Paused,
    Stopped,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TimerAction {
    Pause,
    Resume,
    Stop,
}

impl TimerState {
    /// Single source of truth for transitions: (state, action) pairs absent from this table are invalid.
    pub fn after_action(self, action: TimerAction) -> Option<TimerState> {
        match (self, action) {
            (TimerState::Running, TimerAction::Pause) => Some(TimerState::Paused),
            (TimerState::Running, TimerAction::Stop) => Some(TimerState::Stopped),
            (TimerState::Paused, TimerAction::Resume) => Some(TimerState::Running),
            (TimerState::Paused, TimerAction::Stop) => Some(TimerState::Stopped),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn running_can_pause() {
        assert_eq!(
            TimerState::Running.after_action(TimerAction::Pause),
            Some(TimerState::Paused)
        );
    }

    #[test]
    fn running_can_stop() {
        assert_eq!(
            TimerState::Running.after_action(TimerAction::Stop),
            Some(TimerState::Stopped)
        );
    }

    #[test]
    fn paused_can_resume() {
        assert_eq!(
            TimerState::Paused.after_action(TimerAction::Resume),
            Some(TimerState::Running)
        );
    }

    #[test]
    fn paused_can_stop() {
        assert_eq!(
            TimerState::Paused.after_action(TimerAction::Stop),
            Some(TimerState::Stopped)
        );
    }

    #[test]
    fn stopped_rejects_pause() {
        assert_eq!(TimerState::Stopped.after_action(TimerAction::Pause), None);
    }

    #[test]
    fn stopped_rejects_resume() {
        assert_eq!(TimerState::Stopped.after_action(TimerAction::Resume), None);
    }

    #[test]
    fn stopped_rejects_stop() {
        assert_eq!(TimerState::Stopped.after_action(TimerAction::Stop), None);
    }

    #[test]
    fn running_rejects_resume_and_paused_rejects_pause() {
        assert_eq!(TimerState::Running.after_action(TimerAction::Resume), None);
        assert_eq!(TimerState::Paused.after_action(TimerAction::Pause), None);
    }
}
