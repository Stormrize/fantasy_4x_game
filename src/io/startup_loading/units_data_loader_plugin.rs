use bevy::app::{App, Plugin, Update};
use bevy::asset::{AssetServer, Assets, Handle};
use bevy::platform::collections::HashMap;
use bevy::prelude::{
    AppExtStates, Commands, IntoScheduleConfigs, NextState, OnEnter, Res, ResMut, Resource, States,
    in_state,
};
use bevy_common_assets::ron::RonAssetPlugin;

use crate::io::startup_loading::ui_assets_loader_plugin::{RaceLoadingState, RacesUiData};
use crate::utils_debug::loading_utils::all_data_loaded;
use crate::world::components::PlayerRace;
use crate::world::game_resources::data::unit::UnitsData;

#[derive(Resource, Debug, Default)]
pub struct RawRacesUnitsData(pub Vec<(PlayerRace, Handle<UnitsData>)>);

/// Unit data for every race, collected during startup and later folded into
/// [`UiConfig`](crate::world::game_configs::UiConfig).
#[derive(Resource, Debug, Default)]
pub struct RacesUnitsData(pub HashMap<PlayerRace, UnitsData>);

/// Race manifests are parsed on entering [`RaceLoadingState::Ready`], so the
/// unit assets can only be queued once that registry exists.
fn queue_units_data_loading(mut next_state: ResMut<NextState<UnitsDataLoadingState>>) {
    next_state.set(UnitsDataLoadingState::Loading);
}

fn start_loading_units_data(
    mut commands: Commands,
    races_ui_registry: Res<RacesUiData>,
    asset_server: Res<AssetServer>,
) {
    let mut vec = Vec::with_capacity(races_ui_registry.races_data.len());

    for (race, race_data) in &races_ui_registry.races_data {
        let units_data: Handle<UnitsData> = asset_server.load(&race_data.unit_data_path);
        vec.push((race.clone(), units_data));
    }

    commands.insert_resource(RawRacesUnitsData(vec));
}

fn all_units_data_loaded(
    raw_races_units_data: &RawRacesUnitsData,
    asset_server: &AssetServer,
) -> bool {
    all_data_loaded(&raw_races_units_data.0, asset_server)
}

fn units_data_ready(
    mut raw_races_units_data: ResMut<RawRacesUnitsData>,
    mut raw_units_assets: ResMut<Assets<UnitsData>>,
    asset_server: Res<AssetServer>,
    mut next_state: ResMut<NextState<UnitsDataLoadingState>>,
    mut commands: Commands,
) {
    if all_units_data_loaded(&raw_races_units_data, &asset_server) {
        let mut hashmap = HashMap::with_capacity(raw_races_units_data.0.len());
        let vec = std::mem::take(&mut raw_races_units_data.0);

        for (player, handle) in vec {
            let Some(handle) = raw_units_assets.remove(&handle) else {
                return;
            };
            hashmap.insert(player, handle);
        }
        commands.insert_resource(RacesUnitsData(hashmap));
        commands.remove_resource::<RawRacesUnitsData>();
        next_state.set(UnitsDataLoadingState::Ready);
    }
}

#[derive(States, Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum UnitsDataLoadingState {
    #[default]
    Disabled,
    Loading,
    Ready,
}

pub struct UnitsDataLoader;

impl Plugin for UnitsDataLoader {
    fn build(&self, app: &mut App) {
        app.init_state::<UnitsDataLoadingState>()
            .init_resource::<RawRacesUnitsData>()
            .init_resource::<RacesUnitsData>()
            .add_plugins(RonAssetPlugin::<UnitsData>::new(&["ron"]))
            .add_systems(OnEnter(RaceLoadingState::Ready), queue_units_data_loading)
            .add_systems(
                OnEnter(UnitsDataLoadingState::Loading),
                start_loading_units_data,
            )
            .add_systems(
                Update,
                units_data_ready.run_if(in_state(UnitsDataLoadingState::Loading)),
            );
    }
}
