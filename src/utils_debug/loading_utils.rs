use crate::io::in_game_loading::game_assets_loader_plugin::RawRaceAssets;
use crate::world::components::{Id, PlayerRace};
use crate::world::game_configs::UiConfig;
use bevy::asset::{AssetServer, Handle, LoadState};
use bevy::platform::collections::HashMap;

pub fn load_raw_game_assets(
    races: &Vec<(Id, PlayerRace)>,
    races_ui_registry: &UiConfig,
    asset_server: &AssetServer,
    vec: &mut Vec<(PlayerRace, Handle<RawRaceAssets>)>,
) {
    for race in races {
        // The same race can appear several times (e.g. many barbarian players
        // share `PlayerRace("Barbarian")`), but each race asset must only be
        // loaded and later removed from `Assets` once.
        if vec.iter().any(|(existing, _)| existing == &race.1) {
            continue;
        }
        let visual_path = &races_ui_registry.ui_race_data_of(&race.1).visual_path;
        let raw_visual_data: Handle<RawRaceAssets> = asset_server.load(visual_path);
        vec.push((race.1.clone(), raw_visual_data));
    }
}

pub fn all_data_loaded<T: bevy::asset::Asset>(
    data: &[(PlayerRace, Handle<T>)],
    asset_server: &AssetServer,
) -> bool {
    data.iter().all(
        |(_, handle)| match asset_server.get_load_state(handle.id()) {
            Some(LoadState::Loaded) => true,

            Some(LoadState::Failed(err)) => {
                eprintln!("Failed to load asset {:?}: {:?}", handle.id(), err);
                false
            }

            Some(state) => {
                eprintln!("Asset {:?} is not loaded yet: {:?}", handle.id(), state);
                false
            }

            None => {
                eprintln!("Asset {:?} has no load state", handle.id());
                false
            }
        },
    )
}

pub fn all_values_loaded<K, T: bevy::asset::Asset>(
    handles: &HashMap<K, Handle<T>>,
    asset_server: &AssetServer,
) -> bool {
    handles
        .values()
        .all(|handle| match asset_server.get_load_state(handle.id()) {
            Some(LoadState::Loaded) => true,

            Some(LoadState::Failed(err)) => {
                eprintln!("Failed to load asset {:?}: {:?}", handle.id(), err);
                false
            }

            Some(state) => {
                eprintln!("Asset {:?} is not loaded yet: {:?}", handle.id(), state);
                false
            }

            None => {
                eprintln!("Asset {:?} has no load state", handle.id());
                false
            }
        })
}
