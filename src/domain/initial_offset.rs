use crate::domain::domain_error::DomainError;

const MINUTES_LIMIT: u32 = 60;
const SECONDS_LIMIT: u32 = 60;
const SECONDS_PER_HOUR: i64 = 3_600;
const SECONDS_PER_MINUTE: i64 = 60;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OffsetSegment {
    Minutes,
    Seconds,
}

/// DTO exception to the private-members rule: input carrier required by the max-args rule.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OffsetSegments {
    pub hours: u32,
    pub minutes: u32,
    pub seconds: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct InitialOffset {
    total_seconds: i64,
}

impl InitialOffset {
    pub fn from_segments(segments: OffsetSegments) -> Result<InitialOffset, DomainError> {
        validate_minutes(segments.minutes)?;
        validate_seconds(segments.seconds)?;
        let hours = i64::from(segments.hours)
            .checked_mul(SECONDS_PER_HOUR)
            .ok_or(DomainError::OffsetOverflow)?;
        let minutes = i64::from(segments.minutes)
            .checked_mul(SECONDS_PER_MINUTE)
            .ok_or(DomainError::OffsetOverflow)?;
        let total_seconds = hours
            .checked_add(minutes)
            .and_then(|subtotal| subtotal.checked_add(i64::from(segments.seconds)))
            .ok_or(DomainError::OffsetOverflow)?;
        Ok(InitialOffset { total_seconds })
    }

    pub fn zero() -> InitialOffset {
        InitialOffset { total_seconds: 0 }
    }

    pub fn total_seconds(self) -> i64 {
        self.total_seconds
    }
}

fn validate_minutes(value: u32) -> Result<(), DomainError> {
    let segment = OffsetSegment::Minutes;
    if value >= MINUTES_LIMIT {
        Err(DomainError::InvalidOffsetSegment { segment })
    } else {
        Ok(())
    }
}

fn validate_seconds(value: u32) -> Result<(), DomainError> {
    let segment = OffsetSegment::Seconds;
    if value >= SECONDS_LIMIT {
        Err(DomainError::InvalidOffsetSegment { segment })
    } else {
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zero_segments_produce_zero_offset() {
        let segments = OffsetSegments {
            hours: 0,
            minutes: 0,
            seconds: 0,
        };
        assert_eq!(
            InitialOffset::from_segments(segments)
                .unwrap()
                .total_seconds(),
            0
        );
    }

    #[test]
    fn mixed_segments_are_summed() {
        let segments = OffsetSegments {
            hours: 1,
            minutes: 30,
            seconds: 15,
        };
        assert_eq!(
            InitialOffset::from_segments(segments)
                .unwrap()
                .total_seconds(),
            5_415
        );
    }

    #[test]
    fn minutes_at_limit_are_rejected() {
        let segments = OffsetSegments {
            hours: 0,
            minutes: 60,
            seconds: 0,
        };
        assert_eq!(
            InitialOffset::from_segments(segments),
            Err(DomainError::InvalidOffsetSegment {
                segment: OffsetSegment::Minutes
            })
        );
    }

    #[test]
    fn seconds_at_limit_are_rejected() {
        let segments = OffsetSegments {
            hours: 0,
            minutes: 0,
            seconds: 60,
        };
        assert_eq!(
            InitialOffset::from_segments(segments),
            Err(DomainError::InvalidOffsetSegment {
                segment: OffsetSegment::Seconds
            })
        );
    }

    #[test]
    fn hours_have_no_upper_bound() {
        let segments = OffsetSegments {
            hours: 25,
            minutes: 0,
            seconds: 0,
        };
        assert_eq!(
            InitialOffset::from_segments(segments)
                .unwrap()
                .total_seconds(),
            90_000
        );
    }
}
