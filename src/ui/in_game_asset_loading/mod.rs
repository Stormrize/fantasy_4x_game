use bevy::app::{App, Plugin, Update};
use bevy::prelude::{
    Commands, Event, IntoScheduleConfigs, NextState, Res, ResMut, State, in_state,
};

use crate::app_state::AppState;
use crate::core_rust::generation::map_generation_plugin::MapGenerationLoadingState;
use crate::io::in_game_loading::game_assets_loader_plugin::GameAssetsLoadingState;

use crate::ui::in_game_asset_loading::build_game_configs::build_game_configs;

mod build_game_configs;

pub(super) struct InGameAssetLoader;

#[derive(Event)]
pub struct BuildConfigs;

impl Plugin for InGameAssetLoader {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            try_enter_game.run_if(in_state(AppState::InGameAssetLoading)),
        )
        .add_observer(build_game_configs);
    }
}

fn try_enter_game(
    map_loading_state: Res<State<MapGenerationLoadingState>>,
    assets_loading_state: Res<State<GameAssetsLoadingState>>,
    mut next_state: ResMut<NextState<AppState>>,
    mut commands: Commands,
) {
    let map_ready = *map_loading_state == MapGenerationLoadingState::Ready;
    let assets_ready = *assets_loading_state == GameAssetsLoadingState::Ready;

    if map_ready && assets_ready {
        commands.trigger(BuildConfigs);
        next_state.set(AppState::InGameRenderer);
        println!("Set In game renderer");
    }
}
