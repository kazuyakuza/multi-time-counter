//! Portable, UI-free layout-orientation value shared by settings and sizing.

/// Chosen arrangement of timer lists. `Vertical` is the default; both values
/// are persisted through the strict `vertical`/`horizontal` codec.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum LayoutOrientation {
    #[default]
    Vertical,
    Horizontal,
}

impl LayoutOrientation {
    /// Strict canonical parser: no case folding and no value trimming.
    pub(crate) fn parse(text: &str) -> Option<Self> {
        match text {
            "vertical" => Some(Self::Vertical),
            "horizontal" => Some(Self::Horizontal),
            _ => None,
        }
    }

    pub(crate) fn as_str(self) -> &'static str {
        match self {
            Self::Vertical => "vertical",
            Self::Horizontal => "horizontal",
        }
    }
}

#[cfg(test)]
#[path = "layout_orientation_tests.rs"]
mod tests;
