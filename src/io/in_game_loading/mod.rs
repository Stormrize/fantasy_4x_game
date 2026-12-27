use bevy::{
    app::{App, Plugin},
    ecs::system::ResMut,
    state::state::{NextState, OnEnter},
};

use crate::{
    app::AppState,
    generation::{GameMapGeneration, MapGenerationLoadingState},
    io::in_game_loading::game_assets_loader_plugin::{GameAssetsLoader, GameAssetsLoadingState},
};

pub mod boss_assets_loader_plugin;
pub mod building_assets_loader_plugin;
pub mod game_assets_loader_plugin;
pub mod resource_assets_loader_plugin;

pub(super) struct InGameAssetLoader;

impl Plugin for InGameAssetLoader {
    fn build(&self, app: &mut App) {
        app.add_plugins(GameAssetsLoader)
            .add_plugins(GameMapGeneration)
            .add_systems(OnEnter(AppState::InGameAssetLoading), load_generate);
    }
}

fn load_generate(
    mut assets_loading_state: ResMut<NextState<GameAssetsLoadingState>>,
    mut map_generation_loading_state: ResMut<NextState<MapGenerationLoadingState>>,
) {
    assets_loading_state.set(GameAssetsLoadingState::Loading);
    map_generation_loading_state.set(MapGenerationLoadingState::Loading);
}
