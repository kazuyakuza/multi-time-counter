//! Pure close-directive matrix for the shell. The canonical `ExitBehavior`
//! value and strict codec now live in `settings/`; this module re-exports the
//! type so existing shell import paths keep working. No store, no codec here.

/// Re-export so `super::exit_behavior::ExitBehavior` paths keep resolving.
pub(crate) use crate::settings::ExitBehavior;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ExitDirective {
    CloseDirectly,
    ShowConfirmation,
    PauseRunningAndClose,
    StopRunningAndClose,
}

impl ExitBehavior {
    /// The only option/running decision table used by the shell (R4).
    pub(crate) fn close_directive(self, has_running_timers: bool) -> ExitDirective {
        if !has_running_timers {
            return ExitDirective::CloseDirectly;
        }
        match self {
            Self::Close => ExitDirective::CloseDirectly,
            Self::Notify => ExitDirective::ShowConfirmation,
            Self::PauseAll => ExitDirective::PauseRunningAndClose,
            Self::StopAll => ExitDirective::StopRunningAndClose,
        }
    }
}

#[cfg(test)]
#[path = "exit_behavior_tests.rs"]
mod tests;
