//! App-wide visual policy (D-B): single source of all text-size, card-spacing
//! and window-sizing constants plus the one-shot app-wide egui text-style
//! application (`apply`, run once at boot). Rendering files import these
//! constants instead of hard-coding sizes; the values are pinned by the
//! "Wave 2 Follow-up Revision — UI Polish & Fixes" section of the frontend
//! spec 20261209-wave2-app-shell-tabs-frontend-spec.md and the conventions
//! live in docs/egui-ui-conventions.md. The window-sizing constants consumed
//! by `window_sizing` derive from card metrics (e.g. `CARD_HEIGHT_ESTIMATE`
//! already includes the History Stopped line) and are frozen by R5.2. It also
//! holds the two creation-input metrics (`INITIAL_TIME_ACTION_SPACING`,
//! `INITIAL_TIME_INPUT_HEIGHT_ESTIMATE`, pinned by spec R7). It also holds the
//! four info-window metrics (`INFO_WINDOW_DEFAULT_WIDTH`,
//! `INFO_WINDOW_DEFAULT_HEIGHT`, `INFO_WINDOW_SECTION_SPACING`,
//! `INFO_COMMENT_ROWS`) and the amended `CARD_HEIGHT_ESTIMATE` (208), all
//! pinned by spec R19. Default egui font families and theme/colors are kept;
//! no custom font files. The four derived window-sizing constants added for the
//! Task 1 operator feedback are pinned by R15 of
//! `.kilo/plans/20261214-feedback-task1-window-sizing-frontend-spec.md`.
//! The five Task 2 card-local RichText/button metrics are pinned by R2 of
//! `.kilo/plans/20261214-feedback-task2-card-restyle-frontend-spec.md`; they are
//! not new global text styles and `CARD_HEIGHT_ESTIMATE` stays 208. The single
//! crash-recovery modal spacing token is pinned by Wave 4 Task 2 spec R9.

use eframe::egui;

/// Human-readable timestamp rows, empty states and ordinary labels.
pub const BODY_TEXT_SIZE: f32 = 18.0;
/// Tab headings (card names use their own 20-point strong text instead).
pub const HEADING_TEXT_SIZE: f32 = 24.0;
/// Tertiary action and tab buttons.
pub const BUTTON_TEXT_SIZE: f32 = 16.0;
/// egui small-text consumers.
pub const SMALL_TEXT_SIZE: f32 = 14.0;
/// App-wide built-in monospace text style.
pub const MONOSPACE_TEXT_SIZE: f32 = 18.0;
/// Card timer name: proportional bold text, smaller than Heading (24) — pinned
/// by R2 of `.kilo/plans/20261214-feedback-task2-card-restyle-frontend-spec.md`.
pub const TIMER_NAME_TEXT_SIZE: f32 = 20.0;
/// Card From/To timestamps: smaller than the 20-point card name.
pub const TIMER_TIMESTAMP_TEXT_SIZE: f32 = 16.0;
/// Lifecycle glyph RichText size inside the icon buttons.
pub const ACTION_ICON_TEXT_SIZE: f32 = 28.0;
/// Square logical-point minimum width and height of each lifecycle icon button.
pub const ACTION_ICON_BUTTON_SIZE: f32 = 44.0;
/// Horizontal gap between lifecycle icon buttons.
pub const ACTION_ICON_SPACING: f32 = 8.0;
/// Per-card dominant elapsed readout override (32 px, monospaced).
pub const ELAPSED_TEXT_SIZE: f32 = 32.0;
/// Gap inside a card between its sections.
pub const CARD_SECTION_SPACING: f32 = 8.0;
/// Gap between consecutive cards.
pub const CARD_SPACING: f32 = 12.0;
/// Vertical gap after the History Restore action row and between the modal
/// prompt and its Yes/No row (R16, Task 4 operator-feedback spec).
pub const HISTORY_ACTION_SPACING: f32 = 8.0;
/// Vertical gap between the crash-recovery modal's question and its
/// Restore/Pause-all row (Wave 4 Task 2 spec R9).
pub const CRASH_RECOVERY_DIALOG_SPACING: f32 = 8.0;
/// Vertical gap between the exit-confirmation modal's question and its
/// Close/Cancel row (Wave 4 Task 3 spec R6).
pub const EXIT_CONFIRM_DIALOG_SPACING: f32 = 8.0;
/// Fixed content/card width target for the launch window fit estimate.
pub const CARD_WIDTH_TARGET: f32 = 520.0;
/// Panel/frame horizontal allowance added to the card width target.
pub const WINDOW_HORIZONTAL_CHROME: f32 = 40.0;
/// Conservative per-card height estimate, including the History Stopped line
/// and the Stopped card's Info button row (amended by spec R19).
pub const CARD_HEIGHT_ESTIMATE: f32 = 208.0;
/// Selector, heading/action, panel and padding vertical allowance.
pub const WINDOW_FIXED_HEIGHT: f32 = 144.0;
/// Vertical gap between the Settings tab's fixed sections (error and About
/// blocks included). Pinned by R7 of the 20261217 Task 1 frontend spec.
pub const SETTINGS_SECTION_SPACING: f32 = 12.0;
/// Vertical gap between the initial-time input row and the `New timer` button.
pub const INITIAL_TIME_ACTION_SPACING: f32 = 8.0;
/// Conservative single-row allowance for the initial-time input row in the
/// launch window height estimate.
pub const INITIAL_TIME_INPUT_HEIGHT_ESTIMATE: f32 = 32.0;
/// Empty-state list height allowance for the fit estimate.
pub const EMPTY_LIST_HEIGHT: f32 = 48.0;
/// Launch window width floor.
pub const MIN_WINDOW_WIDTH: f32 = 480.0;
/// Launch window height floor.
pub const MIN_WINDOW_HEIGHT: f32 = 320.0;
/// Shared fixed non-list vertical allowance for the fit estimates
/// (refactors the existing vertical sum; the value is unchanged).
pub const WINDOW_VERTICAL_CHROME: f32 =
    WINDOW_FIXED_HEIGHT + INITIAL_TIME_INPUT_HEIGHT_ESTIMATE + INITIAL_TIME_ACTION_SPACING;
/// Horizontal empty-state row allowance (reuses the card width target).
pub const EMPTY_LIST_WIDTH: f32 = CARD_WIDTH_TARGET;
/// Vertical-mode resize guard: inner width is never below one card width.
pub const VERTICAL_MIN_WINDOW_WIDTH: f32 = CARD_WIDTH_TARGET;
/// Horizontal-mode resize guard: inner height is never below one card height.
pub const HORIZONTAL_MIN_WINDOW_HEIGHT: f32 = CARD_HEIGHT_ESTIMATE;
/// Initial logical-point width of each floating info window.
pub const INFO_WINDOW_DEFAULT_WIDTH: f32 = 420.0;
/// Initial logical-point height; long content uses vertical scrolling.
pub const INFO_WINDOW_DEFAULT_HEIGHT: f32 = 300.0;
/// Vertical gap between editor, save/error, detail, and event sections.
pub const INFO_WINDOW_SECTION_SPACING: f32 = 8.0;
/// Visible rows for the multiline comment editor.
pub const INFO_COMMENT_ROWS: usize = 4;

/// Applies the app-wide text sizes once per app lifetime (called from the
/// `TempusDeckApp` constructor; never per frame). Mutates only `text_styles`
/// through the existing style — default families, colors and theme are kept.
pub fn apply(ctx: &egui::Context) {
    ctx.style_mut(|style| {
        style.text_styles.insert(
            egui::TextStyle::Body,
            egui::FontId::proportional(BODY_TEXT_SIZE),
        );
        style.text_styles.insert(
            egui::TextStyle::Heading,
            egui::FontId::proportional(HEADING_TEXT_SIZE),
        );
        style.text_styles.insert(
            egui::TextStyle::Button,
            egui::FontId::proportional(BUTTON_TEXT_SIZE),
        );
        style.text_styles.insert(
            egui::TextStyle::Small,
            egui::FontId::proportional(SMALL_TEXT_SIZE),
        );
        style.text_styles.insert(
            egui::TextStyle::Monospace,
            egui::FontId::monospace(MONOSPACE_TEXT_SIZE),
        );
    });
}
