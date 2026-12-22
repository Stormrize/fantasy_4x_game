//! `Esc` closes the topmost overlay or opens the pause menu.

use bevy::prelude::*;

use crate::world::ui_and_graphic_resources::in_game_ui::hud_ui_state::HudUiState;
use crate::world::ui_and_graphic_resources::in_game_ui::overhead_state::OverheadUiState;

pub(crate) fn toggle_burger_on_escape(
    keyboard: Res<ButtonInput<KeyCode>>,
    mut hud: ResMut<HudUiState>,
    mut overhead: ResMut<OverheadUiState>,
) {
    if !keyboard.just_pressed(KeyCode::Escape) {
        return;
    }

    if overhead.popup.is_some() {
        overhead.close();
    } else if hud.relations_open {
        hud.relations_open = false;
    } else if hud.combat_help_open {
        hud.combat_help_open = false;
    } else {
        hud.burger_open = !hud.burger_open;
    }
}
