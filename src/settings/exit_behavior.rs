//! Canonical exit-behavior value and strict codec, moved unchanged from `app/`.
//! The close-directive matrix stays in `app/exit_behavior.rs`.

/// Persisted exit-behavior option. `Copy` so the shell caches it by value.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum ExitBehavior {
    Close,
    #[default]
    Notify,
    PauseAll,
    StopAll,
}

impl ExitBehavior {
    /// Strict canonical parser: no trimming, no case folding.
    pub(crate) fn parse(text: &str) -> Option<Self> {
        match text {
            "close" => Some(Self::Close),
            "notify" => Some(Self::Notify),
            "pause_all" => Some(Self::PauseAll),
            "stop_all" => Some(Self::StopAll),
            _ => None,
        }
    }

    pub(crate) fn as_str(self) -> &'static str {
        match self {
            Self::Close => "close",
            Self::Notify => "notify",
            Self::PauseAll => "pause_all",
            Self::StopAll => "stop_all",
        }
    }
}

#[cfg(test)]
#[path = "exit_behavior_tests.rs"]
mod tests;
