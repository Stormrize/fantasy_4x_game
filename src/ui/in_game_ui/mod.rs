mod burger_menu;
mod combat_phase;
mod hud;
mod overhead;
mod relations;
mod right_panel;
mod sidebar;
mod spawn;
mod state;
mod theme;
mod top_bar;

use bevy::app::{App, Plugin, Update};
use bevy::prelude::{IntoScheduleConfigs, OnEnter, in_state};

use crate::app::AppState;
use crate::ui::in_game_ui::state::CombatUiState;
use crate::world::ui_and_graphic_resources::in_game_ui::glossary_state::GlossaryState;
use crate::world::ui_and_graphic_resources::in_game_ui::hud_ui_state::HudUiState;
use crate::world::ui_and_graphic_resources::in_game_ui::overhead_state::OverheadUiState;

pub(super) struct InGameMenu;

impl Plugin for InGameMenu {
    fn build(&self, app: &mut App) {
        app.init_resource::<HudUiState>()
            .init_resource::<CombatUiState>()
            .init_resource::<GlossaryState>()
            .init_resource::<OverheadUiState>()
            .add_systems(OnEnter(AppState::InGameRenderer), spawn::spawn_in_game_hud)
            .add_systems(
                Update,
                (
                    top_bar::update_resource_texts,
                    top_bar::update_income_texts,
                    top_bar::update_mana_bar,
                    top_bar::update_turn_status,
                )
                    .run_if(in_state(AppState::InGameRenderer)),
            )
            .add_systems(
                Update,
                relations::rebuild_relations.run_if(in_state(AppState::InGameRenderer)),
            )
            // hud
            .add_systems(
                Update,
                (hud::sync_hud_visibility, hud::toggle_burger_on_escape)
                    .chain()
                    .run_if(in_state(AppState::InGameRenderer)),
            )
            // sidebar
            .add_systems(
                Update,
                (
                    sidebar::sync_sidebar_mode,
                    sidebar::sync_tree,
                    sidebar::sync_detail,
                    sidebar::animate_sidebar_visibility,
                )
                    .chain()
                    .run_if(in_state(AppState::InGameRenderer)),
            )
            // right panel
            .add_systems(
                Update,
                (
                    (
                        right_panel::update_command_layout,
                        right_panel::sync_command_buttons,
                        right_panel::animate_skills_panel,
                    )
                        .chain(),
                    right_panel::sync_end_turn_caption,
                )
                    .run_if(in_state(AppState::InGameRenderer)),
            )
            // overhead
            .add_systems(
                Update,
                (
                    overhead::sync_overhead_menu,
                    overhead::animate_overhead_buttons,
                    overhead::position_overhead_menu,
                    overhead::sync_popup,
                )
                    .chain()
                    .run_if(in_state(AppState::InGameRenderer)),
            );
    }
}
