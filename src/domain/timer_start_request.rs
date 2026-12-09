use crate::domain::initial_offset::InitialOffset;

/// DTO exception to the private-members rule: keeps `Timer::start` within the max-args rule.
#[derive(Debug, Clone, PartialEq)]
pub struct TimerStartRequest {
    pub name: Option<String>,
    pub comment: Option<String>,
    pub timezone: String,
    pub hourly_rate: Option<f64>,
    pub initial_offset: InitialOffset,
}
