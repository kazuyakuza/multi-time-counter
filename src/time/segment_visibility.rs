use crate::time::TimeError;

/// Chooses which optional segments (HH and SS) appear when a time is rendered.
/// Minutes are always shown, and hiding both HH and SS is forbidden, so this
/// type makes the invalid all-hidden state unrepresentable.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SegmentVisibility {
    show_hours: bool,
    show_seconds: bool,
}

impl SegmentVisibility {
    /// Builds a visibility from the two flags, rejecting
    /// `TimeError::BothSegmentsHidden` when `show_hours` and `show_seconds`
    /// are both `false`.
    pub fn new(show_hours: bool, show_seconds: bool) -> Result<SegmentVisibility, TimeError> {
        if both_segments_hidden(show_hours, show_seconds) {
            Err(TimeError::BothSegmentsHidden)
        } else {
            Ok(SegmentVisibility {
                show_hours,
                show_seconds,
            })
        }
    }

    pub fn all_visible() -> SegmentVisibility {
        SegmentVisibility {
            show_hours: true,
            show_seconds: true,
        }
    }

    pub fn shows_hours(self) -> bool {
        self.show_hours
    }

    pub fn shows_seconds(self) -> bool {
        self.show_seconds
    }
}

fn both_segments_hidden(show_hours: bool, show_seconds: bool) -> bool {
    !show_hours && !show_seconds
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_visible_shows_hours_and_seconds() {
        let visibility = SegmentVisibility::all_visible();
        assert!(visibility.shows_hours());
        assert!(visibility.shows_seconds());
    }

    #[test]
    fn hours_hidden_is_accepted() {
        let visibility = SegmentVisibility::new(false, true).unwrap();
        assert!(!visibility.shows_hours());
        assert!(visibility.shows_seconds());
    }

    #[test]
    fn seconds_hidden_is_accepted() {
        let visibility = SegmentVisibility::new(true, false).unwrap();
        assert!(visibility.shows_hours());
        assert!(!visibility.shows_seconds());
    }

    #[test]
    fn both_hidden_is_rejected() {
        assert_eq!(
            SegmentVisibility::new(false, false),
            Err(TimeError::BothSegmentsHidden)
        );
    }

    #[test]
    fn all_visible_equals_new_true_true() {
        assert_eq!(
            SegmentVisibility::all_visible(),
            SegmentVisibility::new(true, true).unwrap()
        );
    }

    #[test]
    fn both_hidden_is_unrepresentable_for_every_flag_pair() {
        let cases = [
            (true, true, true),
            (true, false, true),
            (false, true, true),
            (false, false, false),
        ];
        for (show_hours, show_seconds, expected_valid) in cases {
            let result = SegmentVisibility::new(show_hours, show_seconds);
            assert_eq!(
                result.is_ok(),
                expected_valid,
                "hours={show_hours} seconds={show_seconds}"
            );
            if let Ok(visibility) = result {
                assert!(visibility.shows_hours() || visibility.shows_seconds());
            }
        }
    }
}
