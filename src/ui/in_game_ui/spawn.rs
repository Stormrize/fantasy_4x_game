//! Entry point: spawns every HUD panel once when the game screen is entered.

use bevy::prelude::*;
use bevy_persistent::Persistent;

use crate::io::startup_loading::setting_loader_saver_plugin::SettingsConfig;
use crate::ui::in_game_ui::{burger_menu, combat_phase, relations, right_panel, sidebar};
use crate::world::game_configs::{GameLogicConfig, UiConfig};

use super::top_bar::spawn_top_bar;

pub(crate) fn spawn_in_game_hud(
    mut commands: Commands,
    ui: Res<UiConfig>,
    settings: Res<Persistent<SettingsConfig>>,
    game_logic_config: Res<GameLogicConfig>,
) {
    let language = settings.language;

    spawn_top_bar(&mut commands, &ui, language);
    sidebar::spawn_sidebar(&mut commands, &ui, language);

    right_panel::spawn_right_panel(&mut commands, &ui, language, &game_logic_config);
    burger_menu::spawn_burger_overlay(&mut commands, &ui, language);
    relations::spawn_relations_panel(&mut commands, &ui, language);
    combat_phase::spawn_combat_bar(&mut commands, &ui, language);
}
