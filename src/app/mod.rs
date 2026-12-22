mod flow;
mod game_setup;
mod in_game_flow;
mod startup_flow;
mod state;

pub use state::AppState;

use bevy::app::{App, Plugin};
use bevy::prelude::{AppExtStates, IntoScheduleConfigs, OnEnter, Update, in_state};

use crate::world::events::AppMessageExt;

/// Owns `AppState` and app-level orchestration: screen navigation, loading
/// flow, and game config assembly.
pub struct AppPlugin;

impl Plugin for AppPlugin {
    fn build(&self, app: &mut App) {
        app.init_state::<AppState>()
            .register_all_messages()
            .add_observer(startup_flow::build_ui_config)
            .add_observer(in_game_flow::build_game_configs)
            .add_systems(Update, flow::route_navigation)
            .add_systems(
                Update,
                game_setup::start_local_game.run_if(in_state(AppState::OfflineGameSetupMenu)),
            )
            .add_systems(
                Update,
                startup_flow::try_enter_main_menu.run_if(in_state(AppState::InitialAssetLoading)),
            )
            .add_systems(
                Update,
                in_game_flow::try_enter_game.run_if(in_state(AppState::InGameAssetLoading)),
            )
            .add_systems(
                OnEnter(AppState::OnlineGameSetupMenu),
                game_setup::start_online_game,
            );
    }
}
