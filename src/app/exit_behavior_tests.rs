//! Egui-free close-directive matrix tests (compiled via `#[path]` from the
//! shell's `exit_behavior.rs`). Codec/store tests now live in `settings/`.

use crate::settings::ExitBehavior;

use super::*;

const BEHAVIORS: [ExitBehavior; 4] = [
    ExitBehavior::Close,
    ExitBehavior::Notify,
    ExitBehavior::PauseAll,
    ExitBehavior::StopAll,
];

#[test]
fn close_directive_covers_running_and_no_running_matrix() {
    for behavior in BEHAVIORS {
        let expected = match behavior {
            ExitBehavior::Close => ExitDirective::CloseDirectly,
            ExitBehavior::Notify => ExitDirective::ShowConfirmation,
            ExitBehavior::PauseAll => ExitDirective::PauseRunningAndClose,
            ExitBehavior::StopAll => ExitDirective::StopRunningAndClose,
        };
        assert_eq!(behavior.close_directive(true), expected);
        assert_eq!(
            behavior.close_directive(false),
            ExitDirective::CloseDirectly
        );
    }
}
