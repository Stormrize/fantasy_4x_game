mod burger_menu;
mod combat_phase;
mod hud;
mod mini_interactive_ui;
mod relations;
mod right_panel;
mod sidebar;
mod spawn;
mod state;
mod theme;
mod top_bar;

use bevy::app::{App, Plugin, Update};
use bevy::prelude::{IntoScheduleConfigs, OnEnter, in_state};

use crate::app_state::AppState;
use crate::ui::in_game_ui::state::CombatUiState;
use crate::world::ui_and_graphic_resources::in_game_ui::glossary_state::GlossaryState;
use crate::world::ui_and_graphic_resources::in_game_ui::hud_ui_state::HudUiState;

pub(super) struct InGameMenu;

impl Plugin for InGameMenu {
    fn build(&self, app: &mut App) {
        app.init_resource::<HudUiState>()
            .init_resource::<CombatUiState>()
            .init_resource::<GlossaryState>()
            .add_systems(OnEnter(AppState::InGameRenderer), spawn::spawn_in_game_hud)
            .add_systems(
                Update,
                (
                    top_bar::update_resource_texts,
                    top_bar::update_income_texts,
                    top_bar::update_mana_bar,
                    top_bar::update_turn_status,
                    hud::sync_hud_visibility,
                    hud::toggle_burger_on_escape,
                    sidebar::animate_sidebar_visibility,
                    sidebar::sync_sidebar_mode,
                    sidebar::sync_tree,
                    sidebar::sync_detail,
                    relations::rebuild_relations,
                    (
                        right_panel::update_command_layout,
                        right_panel::sync_command_buttons,
                        right_panel::animate_skills_panel,
                    )
                        .chain(),
                    right_panel::sync_end_turn_caption,
                )
                    .run_if(in_state(AppState::InGameRenderer)),
            );
    }
}
