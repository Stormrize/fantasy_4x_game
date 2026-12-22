use bevy::app::App;
use bevy::prelude::{Component, Plugin};

use crate::ui::about_me::AboutMe;
use crate::ui::first_loading_screen::LoadingScreen;
use crate::ui::in_game_ui::InGameMenu;
use crate::ui::main_menu::MainMenu;
use crate::ui::offline_game_config::OfflineGameConfig;
use crate::ui::settings_menu::Settings;

mod about_me;
mod colors;
mod first_loading_screen;
mod in_game_ui;
mod main_menu;
mod offline_game_config;
mod settings_menu;

pub struct UiPlugin;

impl Plugin for UiPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(LoadingScreen)
            .add_plugins(MainMenu)
            .add_plugins(Settings)
            .add_plugins(OfflineGameConfig)
            .add_plugins(InGameMenu)
            .add_plugins(AboutMe);
    }
}

/// Marks a text entity so its content can be re-resolved from the localization
/// tables in [`UiConfig`] when the language changes
/// (`settings_menu::change_tracking`).
///
/// [`UiConfig`]: crate::world::game_configs::UiConfig
#[derive(Component, Clone, Copy)]
pub struct TranslationKey(pub &'static str);
