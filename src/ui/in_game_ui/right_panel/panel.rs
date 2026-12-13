//! Layout of the persistent right-hand command panel.
//!
//! The root is a transparent row anchored to the bottom right. It holds the
//! skills panel (which has its own background and slides in only while
//! something is selected) and the end-turn button, which is always visible.

use bevy::picking::Pickable;
use bevy::prelude::*;

use crate::app_state::AppState;
use crate::io::startup_loading::localization_loader_plugin::Language;
use crate::world::game_configs::GameLogicConfig;
use crate::world::game_configs::UiConfig;

use super::end_turn::spawn_end_turn_button;
use super::skills::spawn_command_panel;

pub(crate) fn spawn_right_panel(
    commands: &mut Commands,
    ui: &UiConfig,
    language: Language,
    game_logic_config: &GameLogicConfig,
) {
    let panel = spawn_panel_root(commands);

    spawn_command_panel(commands, panel);

    spawn_end_turn_button(commands, panel, ui, language, game_logic_config);
}

fn spawn_panel_root(commands: &mut Commands) -> Entity {
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                right: Val::Percent(1.0),
                bottom: Val::Percent(1.2),
                width: Val::Percent(34.0),
                height: Val::Percent(16.0),
                flex_direction: FlexDirection::Row,
                align_items: AlignItems::Center,
                // The end-turn button stays at the right edge whether or not the
                // skills panel is shown.
                justify_content: JustifyContent::FlexEnd,
                column_gap: Val::Px(12.0),
                ..default()
            },
            // Transparent: empty space must not block clicks on the map.
            Pickable::IGNORE,
            GlobalZIndex(12),
            DespawnOnExit(AppState::InGameRenderer),
        ))
        .id()
}
