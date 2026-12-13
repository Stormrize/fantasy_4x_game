//! Grey codex palette with golden borders and a yellow selection highlight.
//!
//! The gold accents intentionally reuse the shared in-game theme so the panel
//! keeps the same border language as the rest of the HUD.

use bevy::prelude::Color;

use crate::ui::in_game_ui::theme;

/// Main panel background.
pub const PANEL_BG: Color = Color::srgba(0.125, 0.125, 0.133, 0.97);
/// Slightly lighter background for nested cards and the detail pane.
pub const PANEL_SOFT: Color = Color::srgba(0.165, 0.165, 0.176, 0.96);
/// Resting background of a tree row or a list row.
pub const ROW_BG: Color = Color::srgba(0.196, 0.196, 0.208, 0.92);
/// Background while the pointer is over a row.
pub const ROW_HOVER: Color = Color::srgba(0.278, 0.278, 0.298, 0.96);
/// Yellow highlight of the selected row.
pub const ROW_SELECTED: Color = Color::srgba(0.820, 0.660, 0.180, 0.52);
/// Background behind icon placeholders.
pub const ICON_BG: Color = Color::srgba(0.090, 0.090, 0.098, 0.92);
/// Background of a clickable link chip.
pub const CHIP_BG: Color = Color::srgba(0.220, 0.190, 0.120, 0.55);
/// Hover background of a link chip.
pub const CHIP_HOVER: Color = Color::srgba(0.360, 0.300, 0.150, 0.75);

pub const BORDER: Color = theme::BORDER;
pub const BORDER_SOFT: Color = theme::BORDER_SOFT;
pub const DIVIDER: Color = theme::BORDER_SOFT;

pub const TEXT: Color = theme::TEXT;
pub const MUTED: Color = theme::MUTED;
pub const GOLD: Color = theme::GOLD_TEXT;

/// Row background matching the selected state.
pub fn row_bg(selected: bool) -> Color {
    if selected { ROW_SELECTED } else { ROW_BG }
}
