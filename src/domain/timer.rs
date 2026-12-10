use crate::domain::timer_record::validate_record;
use crate::domain::{
    DomainError, EventKind, HourlyRate, TimerAction, TimerEvent, TimerRecord, TimerStartRequest,
    TimerState, UnixSeconds,
};
use crate::time::format_iso_utc;
#[derive(Debug, Clone, PartialEq)]
pub struct Timer {
    name: Option<String>,
    comment: Option<String>,
    timezone: String,
    hourly_rate: Option<HourlyRate>,
    created_at: UnixSeconds,
    /// Backdated: `created_at` minus the request's initial offset; the `Started` event carries this timestamp.
    started_at: UnixSeconds,
    stopped_at: Option<UnixSeconds>,
    state: TimerState,
    events: Vec<TimerEvent>,
}

impl Timer {
    /// A timer is created directly in `Running` state; there is no pre-start state.
    pub fn start(request: TimerStartRequest, now: UnixSeconds) -> Result<Timer, DomainError> {
        let timezone = normalize_timezone(&request.timezone)?;
        let hourly_rate = request.hourly_rate.map(HourlyRate::new).transpose()?;
        let offset_seconds = request.initial_offset.total_seconds();
        let started_at = now
            .checked_minus_seconds(offset_seconds)
            .ok_or(DomainError::OffsetOverflow)?;
        Ok(Timer {
            name: normalize_optional_text(request.name),
            comment: normalize_optional_text(request.comment),
            timezone,
            hourly_rate,
            created_at: now,
            started_at,
            stopped_at: None,
            state: TimerState::Running,
            events: vec![TimerEvent::new(EventKind::Started, started_at)],
        })
    }

    pub fn from_record(record: TimerRecord) -> Result<Timer, DomainError> {
        validate_record(&record)?;
        let timezone = normalize_timezone(&record.timezone)?;
        let hourly_rate = record.hourly_rate.map(HourlyRate::new).transpose()?;
        Ok(Timer {
            name: record.name,
            comment: record.comment,
            timezone,
            hourly_rate,
            created_at: record.created_at,
            started_at: record.started_at,
            stopped_at: record.stopped_at,
            state: record.state,
            events: record.events,
        })
    }

    pub fn state(&self) -> TimerState {
        self.state
    }

    pub fn name(&self) -> Option<&str> {
        self.name.as_deref()
    }

    pub fn display_name(&self) -> String {
        match &self.name {
            Some(name) => name.clone(),
            None => format_iso_utc(self.created_at),
        }
    }

    pub fn comment(&self) -> Option<&str> {
        self.comment.as_deref()
    }

    pub fn timezone(&self) -> &str {
        &self.timezone
    }

    pub fn hourly_rate(&self) -> Option<HourlyRate> {
        self.hourly_rate
    }

    pub fn created_at(&self) -> UnixSeconds {
        self.created_at
    }

    pub fn started_at(&self) -> UnixSeconds {
        self.started_at
    }

    pub fn stopped_at(&self) -> Option<UnixSeconds> {
        self.stopped_at
    }

    pub fn events(&self) -> &[TimerEvent] {
        &self.events
    }

    pub fn rename(&mut self, name: Option<String>) {
        self.name = normalize_optional_text(name);
    }

    pub fn set_comment(&mut self, comment: Option<String>) {
        self.comment = normalize_optional_text(comment);
    }

    pub(super) fn apply_transition(
        &mut self,
        action: TimerAction,
        at: UnixSeconds,
    ) -> Result<(), DomainError> {
        let next_state = self
            .state
            .after_action(action)
            .ok_or(DomainError::InvalidTransition {
                from: self.state,
                action,
            })?;
        self.ensure_not_before_last_event(at)?;
        self.events
            .push(TimerEvent::new(event_kind_for(action), at));
        self.state = next_state;
        self.record_stop_time(action, at);
        Ok(())
    }

    fn ensure_not_before_last_event(&self, at: UnixSeconds) -> Result<(), DomainError> {
        match self.events.last().map(|event| event.at()) {
            Some(previous) if at < previous => {
                Err(DomainError::EventOutOfOrder { previous, next: at })
            }
            _ => Ok(()),
        }
    }

    fn record_stop_time(&mut self, action: TimerAction, at: UnixSeconds) {
        if let TimerAction::Stop = action {
            self.stopped_at = Some(at);
        }
    }
}

fn normalize_timezone(raw: &str) -> Result<String, DomainError> {
    let timezone = raw.trim().to_string();
    if timezone.is_empty() {
        Err(DomainError::EmptyTimezone)
    } else {
        Ok(timezone)
    }
}

fn normalize_optional_text(text: Option<String>) -> Option<String> {
    text.map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty())
}

fn event_kind_for(action: TimerAction) -> EventKind {
    match action {
        TimerAction::Pause => EventKind::Paused,
        TimerAction::Resume => EventKind::Resumed,
        TimerAction::Stop => EventKind::Stopped,
    }
}

#[cfg(test)]
#[path = "timer_editability_tests.rs"]
mod editability_tests;
