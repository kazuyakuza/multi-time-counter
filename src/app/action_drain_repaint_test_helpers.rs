//! Local in-memory fixtures for the accepted-change repaint drain tests
//! (compiled via nested `#[path]` from `action_drain_repaint_tests.rs`).
//! All shared fixtures come from `pause_all_test_helpers`; only the
//! repaint-specific details-update fixture lives here.

use crate::persistence::TimerDetailsUpdate;

pub(super) use super::super::pause_all_test_helpers::{
    active_ids, create_running, create_stopped, event_kinds, local_state, pause_in_place,
    paused_event_count, running_ids, visible_stopped_ids,
};

pub(super) fn local_details_update(timer_id: i64, name: &str) -> TimerDetailsUpdate {
    TimerDetailsUpdate {
        timer_id,
        name: name.to_string(),
        comment: String::new(),
    }
}
