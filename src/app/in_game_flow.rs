use bevy::ecs::{
    observer::On,
    system::{Commands, Query},
};
use bevy::prelude::{Event, NextState, Res, ResMut, State};
use bevy_persistent::Persistent;

use crate::app::AppState;
use crate::generation::MapGenerationLoadingState;
use crate::io::in_game_loading::boss_assets_loader_plugin::BossAssets;
use crate::io::in_game_loading::building_assets_loader_plugin::BuildingAssets;
use crate::io::in_game_loading::game_assets_loader_plugin::{
    GameAssetsLoadingState, RacesAssetsRegistry,
};
use crate::io::in_game_loading::resource_assets_loader_plugin::ResourceAssets;
use crate::world::{
    components::Id,
    game_configs::{
        CameraConfig, ConfigType, GameLogicConfig, GameModeConfig, PlayerConfig, PlayerData,
        Players, RenderConfig, UiConfig,
    },
    game_resources::{building_map::BuildingMap, data::building::BuildingType},
    settings::SettingsConfig,
};

#[derive(Event)]
pub(super) struct BuildConfigs;

pub(super) fn try_enter_game(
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

#[allow(clippy::too_many_arguments)]
pub(super) fn build_game_configs(
    _event: On<BuildConfigs>,
    settings: Res<Persistent<SettingsConfig>>,
    config: Res<ConfigType>,
    buildings: Res<BuildingMap>,
    buildings_q: Query<(&Id, &BuildingType)>,
    mut ui_config: ResMut<UiConfig>,
    mut races_assets_data: ResMut<RacesAssetsRegistry>,
    mut building_assets: ResMut<BuildingAssets>,
    mut boss_assets: ResMut<BossAssets>,
    mut resource_assets: ResMut<ResourceAssets>,
    mut commands: Commands,
) {
    let player_config = &config.player_config;
    build_camera_config(
        player_config,
        &settings,
        &buildings,
        buildings_q,
        &mut commands,
    );
    build_render_config(
        player_config,
        &settings,
        &mut races_assets_data,
        &mut building_assets,
        &mut boss_assets,
        &mut resource_assets,
        &mut commands,
    );
    build_game_logic_config(&ui_config, player_config, &config.game_mode, &mut commands);
    update_ui(player_config, &mut ui_config);
}

fn build_camera_config(
    player_config: &PlayerConfig,
    settings: &Persistent<SettingsConfig>,
    buildings: &BuildingMap,
    buildings_q: Query<(&Id, &BuildingType)>,
    commands: &mut Commands,
) {
    let mut x = player_config.map_size as i32 / 2;
    let mut y = player_config.map_size as i32 / 2;
    for (idx, building) in buildings.map.iter().enumerate() {
        let Some(building) = building else {
            continue;
        };
        let Ok((id, b_type)) = buildings_q.get(*building) else {
            continue;
        };

        if !matches!(b_type, BuildingType::Capital) {
            continue;
        }

        if *id == player_config.id {
            x = (idx / buildings.size) as i32;
            y = (idx % buildings.size) as i32;
            break;
        }
    }

    let camera_config = CameraConfig::new(settings, player_config, x, y);
    commands.insert_resource(camera_config);
}

fn build_game_logic_config(
    ui_config: &UiConfig,
    player_config: &PlayerConfig,
    game_mode: &GameModeConfig,
    commands: &mut Commands,
) {
    match game_mode {
        GameModeConfig::Local(config) => {
            // `UiConfig` already holds the startup-loaded data for every race,
            // so the game logic just clones the relevant stats out of it.
            let game_logic_config =
                GameLogicConfig::new(ui_config.units_data.clone(), player_config, config);
            commands.insert_resource(game_logic_config);

            let players = config
                .races
                .iter()
                .map(|(id, race)| PlayerData::new(*id, race.clone()))
                .collect();

            commands.insert_resource(Players(players));
        }
        GameModeConfig::Multiplayer(_) => {
            // await config
        }
    }
}

fn build_render_config(
    player_config: &PlayerConfig,
    settings_config: &SettingsConfig,
    races_assets_data: &mut RacesAssetsRegistry,
    building_assets: &mut BuildingAssets,
    boss_assets: &mut BossAssets,
    resource_assets: &mut ResourceAssets,
    commands: &mut Commands,
) {
    let races_assets_registry = std::mem::take(races_assets_data);
    let building_assets = std::mem::take(building_assets).into_models();
    let boss_assets = std::mem::take(boss_assets).into_models();
    let resource_assets = std::mem::take(resource_assets).into_models();
    let render_config = RenderConfig::new(
        player_config,
        settings_config,
        races_assets_registry.0,
        building_assets,
        boss_assets,
        resource_assets,
    );
    commands.insert_resource(render_config);
    commands.remove_resource::<RacesAssetsRegistry>();
    commands.remove_resource::<BuildingAssets>();
    commands.remove_resource::<BossAssets>();
    commands.remove_resource::<ResourceAssets>();
}

fn update_ui(player_config: &PlayerConfig, ui_config: &mut UiConfig) {
    ui_config.player_race = Some(player_config.race.clone());
}
