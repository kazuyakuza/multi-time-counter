//! Input for the transactional name/comment-only timer details update.

/// Raw editor contents; blank/whitespace normalization belongs to
/// `Timer::rename`/`set_comment`, not the renderer.
pub struct TimerDetailsUpdate {
    pub timer_id: i64,
    pub name: String,
    pub comment: String,
}
