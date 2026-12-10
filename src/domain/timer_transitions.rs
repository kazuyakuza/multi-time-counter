use crate::domain::{DomainError, Timer, TimerAction, UnixSeconds};

impl Timer {
    pub fn pause(&mut self, at: UnixSeconds) -> Result<(), DomainError> {
        self.apply_transition(TimerAction::Pause, at)
    }

    pub fn resume(&mut self, at: UnixSeconds) -> Result<(), DomainError> {
        self.apply_transition(TimerAction::Resume, at)
    }

    pub fn stop(&mut self, at: UnixSeconds) -> Result<(), DomainError> {
        self.apply_transition(TimerAction::Stop, at)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::TimerAction::{Pause, Resume, Stop};
    use crate::domain::TimerState::{Paused, Running, Stopped};
    use crate::domain::{
        EventKind, HourlyRate, InitialOffset, OffsetSegments, TimerEvent, TimerStartRequest,
        TimerState,
    };
    fn at(seconds: i64) -> UnixSeconds {
        UnixSeconds::new(seconds)
    }

    fn request_with(offset: InitialOffset, rate: Option<f64>) -> TimerStartRequest {
        TimerStartRequest {
            name: None,
            comment: None,
            timezone: "UTC".to_string(),
            hourly_rate: rate,
            initial_offset: offset,
        }
    }

    fn offset(minutes: u32) -> InitialOffset {
        InitialOffset::from_segments(OffsetSegments {
            hours: 0,
            minutes,
            seconds: 0,
        })
        .unwrap()
    }

    fn reject(from: TimerState, action: TimerAction) -> DomainError {
        DomainError::InvalidTransition { from, action }
    }

    fn out_of_order(previous: i64, next: i64) -> DomainError {
        DomainError::EventOutOfOrder {
            previous: at(previous),
            next: at(next),
        }
    }

    #[test]
    fn start_validates_inputs_and_backdates() {
        let mut request = request_with(InitialOffset::zero(), None);
        request.timezone = "   ".to_string();
        assert_eq!(
            Timer::start(request, at(0)),
            Err(DomainError::EmptyTimezone)
        );
        let request = request_with(InitialOffset::zero(), Some(-1.0));
        assert_eq!(
            Timer::start(request, at(0)),
            Err(DomainError::InvalidHourlyRate)
        );
        let mut request = request_with(InitialOffset::zero(), None);
        request.name = Some("   ".to_string());
        let timer = Timer::start(request, at(0)).unwrap();
        assert_eq!(timer.name(), None);
        assert_eq!(timer.display_name(), "1970-01-01T00:00:00Z");
        let timer = Timer::start(request_with(offset(5), None), at(1000)).unwrap();
        assert_eq!((timer.state(), timer.stopped_at()), (Running, None));
        assert_eq!(
            (timer.created_at(), timer.started_at()),
            (at(1000), at(700))
        );
        assert_eq!(
            timer.events()[0],
            TimerEvent::new(EventKind::Started, at(700))
        );
    }

    #[test]
    fn lifecycle_enforces_transitions_and_records_events() {
        let request = request_with(InitialOffset::zero(), Some(25.5));
        let mut timer = Timer::start(request, at(1000)).unwrap();
        assert_eq!(timer.resume(at(1100)), Err(reject(Running, Resume)));
        assert_eq!(timer.state(), Running);
        assert_eq!(timer.pause(at(1200)), Ok(()));
        assert_eq!(timer.state(), Paused);
        assert_eq!(timer.pause(at(1300)), Err(reject(Paused, Pause)));
        assert_eq!(timer.resume(at(1400)), Ok(()));
        assert_eq!(timer.pause(at(1250)), Err(out_of_order(1400, 1250)));
        assert_eq!(timer.state(), Running);
        timer.rename(Some(" running ".to_string()));
        timer.set_comment(Some(" running ".to_string()));
        assert_eq!(
            (timer.name(), timer.comment()),
            (Some("running"), Some("running"))
        );
        assert_eq!(timer.pause(at(3000)), Ok(()));
        timer.rename(Some("paused".to_string()));
        timer.set_comment(None);
        assert_eq!((timer.name(), timer.comment()), (Some("paused"), None));
        assert_eq!(timer.stop(at(3600)), Ok(()));
        assert_eq!(
            (timer.state(), timer.stopped_at()),
            (Stopped, Some(at(3600)))
        );
        timer.rename(Some("stopped".to_string()));
        timer.set_comment(Some("last".to_string()));
        assert_eq!(
            (timer.name(), timer.comment()),
            (Some("stopped"), Some("last"))
        );
        assert_eq!(timer.events()[1].kind(), EventKind::Paused);
        assert_eq!(timer.events()[2].kind(), EventKind::Resumed);
        assert_eq!(timer.events()[3].kind(), EventKind::Paused);
        assert_eq!(timer.events()[4].kind(), EventKind::Stopped);
        assert_eq!(timer.pause(at(3700)), Err(reject(Stopped, Pause)));
        assert_eq!(timer.resume(at(3700)), Err(reject(Stopped, Resume)));
        assert_eq!(timer.stop(at(3700)), Err(reject(Stopped, Stop)));
        assert_eq!(timer.hourly_rate(), HourlyRate::new(25.5).ok());
    }

    #[test]
    fn pause_resume_cycles_record_exact_event_timestamps() {
        let request = request_with(InitialOffset::zero(), None);
        let mut timer = Timer::start(request, at(1000)).unwrap();
        assert_eq!(timer.pause(at(1100)), Ok(()));
        assert_eq!(timer.resume(at(1150)), Ok(()));
        assert_eq!(timer.pause(at(1300)), Ok(()));
        assert_eq!(timer.resume(at(1350)), Ok(()));
        assert_eq!(timer.stop(at(1400)), Ok(()));
        let expected = [
            TimerEvent::new(EventKind::Started, at(1000)),
            TimerEvent::new(EventKind::Paused, at(1100)),
            TimerEvent::new(EventKind::Resumed, at(1150)),
            TimerEvent::new(EventKind::Paused, at(1300)),
            TimerEvent::new(EventKind::Resumed, at(1350)),
            TimerEvent::new(EventKind::Stopped, at(1400)),
        ];
        assert_eq!(timer.events(), expected.as_slice());
    }
}
