use crate::world::components::PlayerRace;
use crate::world::game_resources::data::ui_race_data::UiRaceData;
use bevy::asset::LoadState;
use bevy::ecs::schedule::IntoScheduleConfigs;
use bevy::platform::collections::HashMap;
use bevy::prelude::{
    App, AppExtStates, AssetServer, NextState, OnEnter, Plugin, Res, ResMut, Resource, States,
    Update, in_state,
};
use serde::Deserialize;
use smol_str::SmolStr;

// race paths
macro_rules! define_manifests {
    ($($path:literal),* $(,)?) => {
        const RACE_MANIFEST_CONTENTS: [&str; count_exprs!($($path)*)] = [
            $(include_str!($path)),*
        ];
    };
}

macro_rules! count_exprs {
    () => { 0 };
    ($head:literal $($tail:literal)*) => { 1 + count_exprs!($($tail)*) };
}

define_manifests!(
    "../../../assets/core/manifests/fire_mages_identifier.ron",
    "../../../assets/core/manifests/water_mages_identifier.ron",
    "../../../assets/core/manifests/stone_mages_identifier.ron",
    "../../../assets/core/manifests/barbarian_identifier.ron"
);

// raw data
#[derive(Deserialize, Debug, Clone)]
pub struct RawRaceData {
    pub id: String,
    pub description: String,
    pub ui_icon_path: String,
    pub visual_path: String,
    pub unit_data: String,
    pub building_data: String,
    // city icons
    pub capital: String,
    pub captured_city: String,
    // skill icons
    pub damage_dealer_icons: Vec<String>,
    pub support_icons: Vec<String>,
    pub skill_icons: Vec<String>,
}

/// Loading registry for per-race UI data. It is folded into [`UiConfig`] once
/// all startup assets are ready (see `ui::fist_loading_screen`).
///
/// [`UiConfig`]: crate::world::game_configs::UiConfig
#[derive(Resource, Default, Debug)]
pub struct RacesUiData {
    pub races_data: HashMap<PlayerRace, UiRaceData>,
}

// loading systems
fn start_loading_races(
    asset_server: Res<AssetServer>,
    mut races_ui_registry: ResMut<RacesUiData>,
) {
    for content in RACE_MANIFEST_CONTENTS {
        let data = ron::from_str::<RawRaceData>(content).unwrap();

        let race_data = UiRaceData {
            id: SmolStr::from(data.id),
            description: data.description,
            ui_icon: asset_server.load(data.ui_icon_path),
            visual_path: data.visual_path,
            unit_data_path: data.unit_data,
            building_data_path: data.building_data,
            capital: asset_server.load(&data.capital),
            captured_city: asset_server.load(&data.captured_city),
            damage_dealer_icons: data
                .damage_dealer_icons
                .iter()
                .map(|icon_path| asset_server.load(icon_path))
                .collect::<Vec<_>>(),

            support_icons: data
                .support_icons
                .iter()
                .map(|icon_path| asset_server.load(icon_path))
                .collect::<Vec<_>>(),

            skill_icons: data
                .skill_icons
                .iter()
                .map(|icon_path| asset_server.load(icon_path))
                .collect::<Vec<_>>(),
        };

        races_ui_registry
            .races_data
            .insert(PlayerRace::new(race_data.id.clone()), race_data);
    }
}

fn all_races_loaded(handles: &RacesUiData, asset_server: &AssetServer) -> bool {
    handles.races_data.values().all(|handle| {
        match asset_server.get_load_state(handle.ui_icon.id()) {
            Some(LoadState::Loaded) => true,

            Some(LoadState::Failed(err)) => {
                eprintln!("Failed to load asset {:?}: {:?}", handle.ui_icon.id(), err);
                false
            }

            Some(state) => {
                eprintln!(
                    "Asset {:?} is not loaded yet: {:?}",
                    handle.ui_icon.id(),
                    state
                );
                false
            }

            None => {
                eprintln!("Asset {:?} has no load state", handle.ui_icon.id());
                false
            }
        }
    })
}

fn race_loading_ready(
    mut next_state: ResMut<NextState<RaceLoadingState>>,
    races_ui_registry: Res<RacesUiData>,
    asset_server: Res<AssetServer>,
) {
    if all_races_loaded(&races_ui_registry, &asset_server) {
        println!("race loaded");
        next_state.set(RaceLoadingState::Ready);
    }
}

// states
#[derive(States, Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum RaceLoadingState {
    #[default]
    Disabled,
    Loading,
    Ready,
}

// plugin
pub struct RaceManifestsLoader;

impl Plugin for RaceManifestsLoader {
    fn build(&self, app: &mut App) {
        app.init_state::<RaceLoadingState>()
            .init_resource::<RacesUiData>()
            .add_systems(OnEnter(RaceLoadingState::Loading), start_loading_races)
            .add_systems(
                Update,
                race_loading_ready
                    .chain()
                    .run_if(in_state(RaceLoadingState::Loading)),
            );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::game_resources::data::building::BuildingsData;
    use std::path::{Path, PathBuf};

    fn asset_path(path: &str) -> PathBuf {
        Path::new("assets").join(path.split('#').next().unwrap_or(path))
    }

    fn assert_asset(path: &str) {
        let full = asset_path(path);
        assert!(full.exists(), "missing asset: {}", full.display());
    }

    #[test]
    fn race_manifests_parse_and_assets_exist() {
        for content in RACE_MANIFEST_CONTENTS {
            let data = ron::from_str::<RawRaceData>(content).unwrap();

            for path in [
                &data.ui_icon_path,
                &data.visual_path,
                &data.unit_data,
                &data.building_data,
                &data.capital,
                &data.captured_city,
            ] {
                assert_asset(path);
            }
            for path in data
                .damage_dealer_icons
                .iter()
                .chain(data.support_icons.iter())
                .chain(data.skill_icons.iter())
            {
                assert_asset(path);
            }

            let building_data = std::fs::read_to_string(asset_path(&data.building_data)).unwrap();
            let parsed: BuildingsData = ron::from_str(&building_data).unwrap();
            assert!(parsed.0.is_empty(), "unexpected per-race buildings");
        }
    }
}
