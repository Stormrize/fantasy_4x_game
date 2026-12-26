use bevy::platform::collections::HashMap;
use bevy::prelude::{
    App, AppExtStates, Asset, AssetServer, Assets, Color, Commands, Handle, IntoScheduleConfigs,
    NextState, OnEnter, Plugin, Res, ResMut, Resource, StandardMaterial, States, TypePath, Update,
    default, in_state,
};
use bevy_common_assets::ron::RonAssetPlugin;
use serde::Deserialize;

use crate::io::in_game_loading::boss_assets_loader_plugin::BossAssets;
use crate::io::in_game_loading::building_assets_loader_plugin::BuildingAssets;
use crate::io::loading_utils::{all_data_loaded, all_handles_loaded};
use crate::world::game_configs::{ConfigType, UiConfig};
use crate::world::game_resources::data::visual_race_data::RaceAssets;
use crate::world::{
    components::{Id, PlayerRace},
    game_configs::GameModeConfig,
};

// raw race assets
#[derive(Asset, TypePath, Deserialize, Debug, Clone)]
pub struct RawRaceAssets {
    //biome
    pub small_biome: String,
    pub medium_biome: String,
    pub large_biome: String,

    //resource
    pub small_resource: String,
    pub medium_resource: String,
    pub large_resource: String,

    //race-specific buildings
    pub capital: String,
    pub captured_city: String,

    //units
    pub damage_dealer: String,
    pub support: String,
    pub skill: String,
    pub helper: String,
}
#[derive(Resource, Default, Debug)]
struct RawRacesAssetsData(pub Vec<(PlayerRace, Handle<RawRaceAssets>)>);

// registry
#[derive(Resource, Default, Debug)]
pub struct RacesAssetsRegistry(pub HashMap<PlayerRace, RaceAssets>);

fn load_raw_game_assets(
    races: &[(Id, PlayerRace)],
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

// loading systems
fn start_loading_game_assets(
    mut commands: Commands,
    config: Res<ConfigType>,
    races_ui_registry: Res<UiConfig>,
    asset_server: Res<AssetServer>,
) {
    let mut vec;

    match &config.game_mode {
        GameModeConfig::Local(config) => {
            let races = &config.races;
            vec = Vec::with_capacity(races.len());
            load_raw_game_assets(races, &races_ui_registry, &asset_server, &mut vec);
        }
        GameModeConfig::Multiplayer(config) => {
            let allowed_races = &config.races;
            vec = Vec::with_capacity(allowed_races.len());
            load_raw_game_assets(allowed_races, &races_ui_registry, &asset_server, &mut vec);
        }
    }
    commands.insert_resource(BuildingAssets::load(&asset_server));
    commands.insert_resource(BossAssets::load(&asset_server));

    println!("started loading game assets");
    commands.insert_resource(RawRacesAssetsData(vec));
}

//---------------------------------------------------------------------------------------------------------------------------//

fn all_raw_assets_loaded(raw_handles: &RawRacesAssetsData, asset_server: &AssetServer) -> bool {
    all_data_loaded(&raw_handles.0, asset_server)
}

fn load_assets(
    raw_handles: &RawRacesAssetsData,
    raw_race_assets: &mut Assets<RawRaceAssets>,
    assets_registry: &mut RacesAssetsRegistry,
    asset_server: &AssetServer,
    materials: &mut Assets<StandardMaterial>,
) {
    for handle in raw_handles.0.iter() {
        let race_asset = raw_race_assets.remove(&handle.1).unwrap();
        let fallback_visual_race_data = RaceAssets {
            biomes: [
                materials.add(StandardMaterial {
                    base_color: parse_color(parse_string(&race_asset.small_biome)),
                    ..default()
                }),
                materials.add(StandardMaterial {
                    base_color: parse_color(parse_string(&race_asset.medium_biome)),
                    ..default()
                }),
                materials.add(StandardMaterial {
                    base_color: parse_color(parse_string(&race_asset.large_biome)),
                    ..default()
                }),
            ],

            resources: [
                materials.add(StandardMaterial {
                    base_color: parse_color(parse_string(&race_asset.small_resource)),
                    ..default()
                }),
                materials.add(StandardMaterial {
                    base_color: parse_color(parse_string(&race_asset.medium_resource)),
                    ..default()
                }),
                materials.add(StandardMaterial {
                    base_color: parse_color(parse_string(&race_asset.large_resource)),
                    ..default()
                }),
                // todo
                materials.add(StandardMaterial {
                    base_color: Color::srgb(0.5, 0.4, 0.0),
                    ..default()
                }),
                materials.add(StandardMaterial {
                    base_color: Color::srgb(0.0, 0.4, 0.4),
                    ..default()
                }),
                materials.add(StandardMaterial {
                    base_color: Color::srgb(0.5, 0.0, 0.4),
                    ..default()
                }),
                materials.add(StandardMaterial {
                    base_color: Color::srgb(0.3, 0.35, 0.7),
                    ..default()
                }),
            ],

            buildings: [
                asset_server.load(&race_asset.capital),
                asset_server.load(&race_asset.captured_city),
            ],

            units: [
                asset_server.load(&race_asset.damage_dealer),
                asset_server.load(&race_asset.support),
                asset_server.load(&race_asset.skill),
                asset_server.load(&race_asset.helper),
            ],
        };
        assets_registry
            .0
            .insert(handle.0.clone(), fallback_visual_race_data);
    }
}

fn raw_assets_ready(
    raw_handles: Res<RawRacesAssetsData>,
    mut raw_race_assets: ResMut<Assets<RawRaceAssets>>,
    mut assets_registry: ResMut<RacesAssetsRegistry>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    asset_server: Res<AssetServer>,
    mut next_state: ResMut<NextState<GameAssetsLoadingState>>,
    mut commands: Commands,
) {
    if all_raw_assets_loaded(&raw_handles, &asset_server) {
        load_assets(
            &raw_handles,
            &mut raw_race_assets,
            &mut assets_registry,
            &asset_server,
            &mut materials,
        );
        commands.remove_resource::<RawRacesAssetsData>();
        next_state.set(GameAssetsLoadingState::AssetsLoading);
    }
}

//---------------------------------------------------------------------------------------------------------------------------//
fn parse_string(color: &str) -> Option<Color> {
    let mut color = color.split(", ");

    let r = color.next()?.trim().parse::<f32>().ok()?;
    let g = color.next()?.trim().parse::<f32>().ok()?;
    let b = color.next()?.trim().parse::<f32>().ok()?;

    Some(Color::srgb(r, g, b))
}

fn parse_color(color: Option<Color>) -> Color {
    if let Some(color) = color {
        color
    } else {
        Color::srgb(0.0, 0.0, 0.0)
    }
}
//---------------------------------------------------------------------------------------------------------------------------//

fn all_game_assets_loaded(
    races_assets_registry: &RacesAssetsRegistry,
    building_assets: &BuildingAssets,
    boss_assets: &BossAssets,
    asset_server: &AssetServer,
) -> bool {
    all_handles_loaded(
        races_assets_registry
            .0
            .values()
            .flat_map(|race_assets| race_assets.handles())
            .chain(building_assets.handles())
            .chain(boss_assets.handles()),
        asset_server,
    )
}

fn game_assets_ready(
    assets_registry: Res<RacesAssetsRegistry>,
    building_assets: Res<BuildingAssets>,
    boss_assets: Res<BossAssets>,
    asset_server: Res<AssetServer>,
    mut next_state: ResMut<NextState<GameAssetsLoadingState>>,
) {
    if all_game_assets_loaded(
        &assets_registry,
        &building_assets,
        &boss_assets,
        &asset_server,
    ) {
        println!("Game assets loaded");
        next_state.set(GameAssetsLoadingState::Ready);
    }
}

// states
#[derive(States, Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum GameAssetsLoadingState {
    #[default]
    Disabled,
    Loading,
    AssetsLoading,
    Ready,
}

pub struct GameAssetsLoader;

impl Plugin for GameAssetsLoader {
    fn build(&self, app: &mut App) {
        app.init_state::<GameAssetsLoadingState>()
            .init_resource::<RawRacesAssetsData>()
            .init_resource::<RacesAssetsRegistry>()
            .init_resource::<BuildingAssets>()
            .init_resource::<BossAssets>()
            .add_plugins(RonAssetPlugin::<RawRaceAssets>::new(&["ron"]))
            .add_systems(
                OnEnter(GameAssetsLoadingState::Loading),
                start_loading_game_assets,
            )
            .add_systems(
                Update,
                (
                    raw_assets_ready.run_if(in_state(GameAssetsLoadingState::Loading)),
                    game_assets_ready.run_if(in_state(GameAssetsLoadingState::AssetsLoading)),
                ),
            );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    fn assert_asset(path: &str) {
        let file = path.split('#').next().unwrap_or(path);
        let full = Path::new("assets").join(file);
        assert!(full.exists(), "missing asset: {}", full.display());
    }

    #[test]
    fn race_visual_assets_parse_and_exist() {
        let races = ["barbarian", "fire_mages", "stone_mages", "water_mages"];

        for race in races {
            let path = format!("assets/core/races/{race}/visual.ron");
            let content = std::fs::read_to_string(&path).unwrap();
            let data = ron::from_str::<RawRaceAssets>(&content).unwrap();

            for asset in [&data.small_biome, &data.medium_biome, &data.large_biome] {
                assert!(asset.split(',').count() == 3, "invalid color {asset}");
            }
            for asset in [
                &data.small_resource,
                &data.medium_resource,
                &data.large_resource,
            ] {
                assert!(asset.split(',').count() == 3, "invalid color {asset}");
            }
            for asset in [
                &data.capital,
                &data.captured_city,
                &data.damage_dealer,
                &data.support,
                &data.skill,
                &data.helper,
            ] {
                assert_asset(asset);
            }
        }
    }
}
