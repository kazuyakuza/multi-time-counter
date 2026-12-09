use std::error::Error;
use std::fmt::{Display, Formatter};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TimeError {
    BothSegmentsHidden,
    MalformedIsoTimestamp { input: String },
}

impl Display for TimeError {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            TimeError::BothSegmentsHidden => {
                write!(formatter, "hours and seconds cannot both be hidden")
            }
            TimeError::MalformedIsoTimestamp { input } => {
                write!(formatter, "malformed ISO UTC timestamp: {input}")
            }
        }
    }
}

impl Error for TimeError {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn both_hidden_message_mentions_hours() {
        assert!(TimeError::BothSegmentsHidden.to_string().contains("hours"));
    }

    #[test]
    fn malformed_message_contains_input() {
        let error = TimeError::MalformedIsoTimestamp {
            input: "bad".to_string(),
        };
        assert!(error.to_string().contains("bad"));
    }
}
