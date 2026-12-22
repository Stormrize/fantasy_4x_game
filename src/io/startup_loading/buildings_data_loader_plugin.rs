use bevy::app::{App, Plugin, Update};
use bevy::asset::{AssetServer, Assets, Handle};
use bevy::platform::collections::HashMap;
use bevy::prelude::{
    AppExtStates, Commands, IntoScheduleConfigs, NextState, OnEnter, Res, ResMut, Resource, States,
    in_state,
};
use bevy_common_assets::ron::RonAssetPlugin;

use crate::io::loading_utils::all_data_loaded;
use crate::io::startup_loading::ui_assets_loader_plugin::{RaceLoadingState, RacesUiData};
use crate::world::components::PlayerRace;
use crate::world::game_resources::data::building::BuildingsData;

#[derive(Resource, Debug, Default)]
pub struct RawRacesBuildingsData(pub Vec<(PlayerRace, Handle<BuildingsData>)>);

/// Building data for every race, collected during startup and later folded into
/// [`UiConfig`](crate::world::game_configs::UiConfig).
#[derive(Resource, Debug, Default)]
pub struct RacesBuildingsData(pub HashMap<PlayerRace, BuildingsData>);

/// Race manifests are parsed on entering [`RaceLoadingState::Ready`], so the
/// building assets can only be queued once that registry exists.
fn queue_buildings_data_loading(mut next_state: ResMut<NextState<BuildingsDataLoadingState>>) {
    next_state.set(BuildingsDataLoadingState::Loading);
}

fn start_loading_buildings_data(
    mut commands: Commands,
    races_ui_registry: Res<RacesUiData>,
    asset_server: Res<AssetServer>,
) {
    let mut vec = Vec::with_capacity(races_ui_registry.races_data.len());

    for (race, race_data) in &races_ui_registry.races_data {
        let buildings_data: Handle<BuildingsData> =
            asset_server.load(&race_data.building_data_path);
        vec.push((race.clone(), buildings_data));
    }

    commands.insert_resource(RawRacesBuildingsData(vec));
}

fn all_buildings_data_loaded(
    raw_races_buildings_data: &RawRacesBuildingsData,
    asset_server: &AssetServer,
) -> bool {
    all_data_loaded(&raw_races_buildings_data.0, asset_server)
}

fn buildings_data_ready(
    mut raw_races_buildings_data: ResMut<RawRacesBuildingsData>,
    mut raw_buildings_assets: ResMut<Assets<BuildingsData>>,
    asset_server: Res<AssetServer>,
    mut next_state: ResMut<NextState<BuildingsDataLoadingState>>,
    mut commands: Commands,
) {
    if all_buildings_data_loaded(&raw_races_buildings_data, &asset_server) {
        let mut hashmap = HashMap::with_capacity(raw_races_buildings_data.0.len());
        let vec = std::mem::take(&mut raw_races_buildings_data.0);

        for (player, handle) in vec {
            let Some(handle) = raw_buildings_assets.remove(&handle) else {
                return;
            };
            hashmap.insert(player, handle);
        }
        commands.insert_resource(RacesBuildingsData(hashmap));
        commands.remove_resource::<RawRacesBuildingsData>();
        next_state.set(BuildingsDataLoadingState::Ready);
    }
}

#[derive(States, Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum BuildingsDataLoadingState {
    #[default]
    Disabled,
    Loading,
    Ready,
}

pub struct BuildingsDataLoader;

impl Plugin for BuildingsDataLoader {
    fn build(&self, app: &mut App) {
        app.init_state::<BuildingsDataLoadingState>()
            .init_resource::<RawRacesBuildingsData>()
            .init_resource::<RacesBuildingsData>()
            .add_plugins(RonAssetPlugin::<BuildingsData>::new(&["ron"]))
            .add_systems(
                OnEnter(RaceLoadingState::Ready),
                queue_buildings_data_loading,
            )
            .add_systems(
                OnEnter(BuildingsDataLoadingState::Loading),
                start_loading_buildings_data,
            )
            .add_systems(
                Update,
                buildings_data_ready.run_if(in_state(BuildingsDataLoadingState::Loading)),
            );
    }
}
