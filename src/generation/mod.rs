mod boss_generation;
mod fog_generator;
mod races_generation;
mod resource_generator;
mod terrain_generator;
mod units_generator;
use std::fmt::Debug;

use crate::generation::boss_generation::generate_bosses::{BossMapNoBevy, validate_boss_placement};
use crate::generation::races_generation::capitals_generation::{CapitalsPos, PlayerInfluenceMap};
use crate::generation::races_generation::generate_cities::BuildingMapNoBevy;
use crate::generation::resource_generator::starter_park::{
    apply_starter_park, validate_starter_park,
};
use crate::generation::terrain_generator::PerlinPlaceholder;
use crate::generation::units_generator::generate_units::UnitsMapNoBevy;
use crate::world::components::{MapShape, MapSize};
use crate::world::events::app_messages::AppNavigation;
use crate::world::{
    game_configs::{ConfigType, GameModeConfig, GenerationConfig},
    game_resources::{
        boss_map::BossMap,
        building_map::BuildingMap,
        data::{
            boss::Boss,
            buffs_and_debuffs::{Buffs, Debuffs},
            building::{
                BARBARIAN_CITY, Building, BuildingLevel, BuildingType, CAPITAL, CAPTURED_CITY,
                HOUSE, LARGE_BUILDING, MEDIUM_BUILDING, RESEARCH_CENTER,
            },
            unit::{HELPER, Helper, MovementPointsMax, UnitType},
        },
        fog_map::FogMap,
        resource_map::ResourceMap,
        terrain_map::TerrainMap,
        unit_map::UnitsMap,
    },
};
use bevy::app::App;
use bevy::prelude::{
    AppExtStates, Commands, Entity, IntoScheduleConfigs, MessageWriter, NextState, OnEnter, Plugin,
    Res, ResMut, Resource, States, Update, in_state,
};
use bevy::tasks::futures_lite::future;
use bevy::tasks::{AsyncComputeTaskPool, Task};
use reqwest::Error;
use serde::{Deserialize, Serialize};

#[derive(Resource)]
struct MapGenerationTask {
    pub task: Task<Option<(GeneratedMapResources, u32)>>,
}

#[derive(Deserialize, Debug)]
struct GeneratedMapResources {
    pub terrain: TerrainMap,
    pub resources: ResourceMap,
    pub fog: FogMap,
    pub buildings: BuildingMapNoBevy,
    pub bosses: BossMapNoBevy,
    pub units: UnitsMapNoBevy,
}

#[derive(Resource)]
struct GetMapTask {
    pub task: Task<Result<GeneratedMapResources, Error>>,
}

const MAX_MAP_GENERATION_ATTEMPTS: u32 = 64;

fn next_seed(seed: u32) -> u32 {
    seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223)
}

fn try_generate_map_resources(config: &GenerationConfig) -> Option<GeneratedMapResources> {
    let perlin = PerlinPlaceholder::new(config);
    let mut terrain = TerrainMap::new_global_terrain_map(config, &perlin);
    let capitals_pos = CapitalsPos::calculate_player_positions_flood_fill(config, &terrain)?;
    let influence_map = PlayerInfluenceMap::flood_fill_balance(config, &terrain, &capitals_pos)?;
    terrain.final_terrain_map(config, &perlin, &influence_map);
    let mut resources = ResourceMap::new_empty(config.terrain_size);
    apply_starter_park(&mut terrain, &mut resources, &capitals_pos)?;
    let fog = FogMap::new(config, &capitals_pos);
    let buildings = BuildingMapNoBevy::new(config, &capitals_pos, &terrain);
    let bosses = BossMapNoBevy::new(config, &terrain, &buildings);
    if !validate_boss_placement(config, &bosses, &buildings) {
        return None;
    }
    resources.populate_common(config, &terrain, &buildings, &bosses);
    if !validate_starter_park(&terrain, &resources, &capitals_pos) {
        return None;
    }
    let units = UnitsMapNoBevy::new(config, &capitals_pos);

    Some(GeneratedMapResources {
        terrain,
        resources,
        fog,
        buildings,
        bosses,
        units,
    })
}

/// Retries with a derived seed until the map passes placement and balance checks.
fn generate_map_resources(config: &GenerationConfig) -> Option<(GeneratedMapResources, u32)> {
    let mut attempt_config = config.clone();
    for attempt in 1..=MAX_MAP_GENERATION_ATTEMPTS {
        if let Some(resources) = try_generate_map_resources(&attempt_config) {
            if attempt > 1 {
                println!(
                    "Map generated on attempt {} with seed {}",
                    attempt, attempt_config.seed
                );
            }
            return Some((resources, attempt_config.seed));
        }
        println!(
            "Map generation failed for seed {}, retrying",
            attempt_config.seed
        );
        attempt_config.seed = next_seed(attempt_config.seed);
    }

    eprintln!("Map generation failed after {MAX_MAP_GENERATION_ATTEMPTS} attempts");
    None
}

fn start_map_generation(mut commands: Commands, config_type: Res<ConfigType>) {
    match &config_type.game_mode {
        GameModeConfig::Local(config) => {
            let generation_config = GenerationConfig::new(&config_type.player_config, config);
            let task = AsyncComputeTaskPool::get()
                .spawn(async move { generate_map_resources(&generation_config) });

            commands.insert_resource(MapGenerationTask { task });
        }
        GameModeConfig::Multiplayer(config) => {
            #[derive(Serialize, Debug)]
            struct MapRequestQuery {
                pub map_size: MapSize,
                pub map_shape: MapShape,
                pub races: String,
            }

            let races_json = serde_json::to_string(&config.races).unwrap();

            let config = MapRequestQuery {
                map_size: config_type.player_config.map_size,
                map_shape: config_type.player_config.map_shape,
                races: races_json,
            };
            let task = AsyncComputeTaskPool::get().spawn(async move {
                let client = reqwest::blocking::Client::new();

                let response = client
                    .get("http://127.0.0.1:3000/map")
                    .query(&config)
                    .send()?
                    .error_for_status()?;

                println!("{:?}", response);

                let map = response.json::<GeneratedMapResources>()?;

                Ok(map)
            });

            commands.insert_resource(GetMapTask { task });
        }
    }
}

enum MapPollStatus {
    Pending,
    Ready,
    Failed,
}

fn poll_map_generation(
    mut commands: Commands,
    task: &mut MapGenerationTask,
    config_type: &mut ConfigType,
) -> MapPollStatus {
    let Some(result) = future::block_on(future::poll_once(&mut task.task)) else {
        return MapPollStatus::Pending;
    };
    let Some((generated, seed)) = result else {
        commands.remove_resource::<MapGenerationTask>();
        return MapPollStatus::Failed;
    };
    // Keep the config seed in sync with the retried seed so debug regeneration
    // and background visuals use the seed that actually produced the map.
    if let GameModeConfig::Local(local) = &mut config_type.game_mode {
        local.seed = seed;
    }
    commands.insert_resource(generated.terrain);
    commands.insert_resource(generated.resources);
    commands.insert_resource(generated.fog);
    let units_map = spawn_units(generated.units, &mut commands);
    commands.insert_resource(units_map);
    let buildings_map = spawn_building(generated.buildings, &mut commands);
    commands.insert_resource(buildings_map);
    let bosses_map = spawn_bosses(generated.bosses, &mut commands);
    commands.insert_resource(bosses_map);
    commands.remove_resource::<MapGenerationTask>();
    MapPollStatus::Ready
}

fn poll_get_map(mut commands: Commands, task: &mut GetMapTask) -> Result<bool, Error> {
    if let Some(result) = future::block_on(future::poll_once(&mut task.task)) {
        let generated = result?;

        println!("{:#?}", generated);

        commands.insert_resource(generated.terrain);
        commands.insert_resource(generated.resources);
        commands.insert_resource(generated.fog);
        let units_map = spawn_units(generated.units, &mut commands);
        commands.insert_resource(units_map);
        let buildings_map = spawn_building(generated.buildings, &mut commands);
        commands.insert_resource(buildings_map);
        let bosses_map = spawn_bosses(generated.bosses, &mut commands);
        commands.insert_resource(bosses_map);
        commands.remove_resource::<GetMapTask>();

        Ok(true)
    } else {
        Ok(false)
    }
}

fn spawn_units(units_map_no_bevy: UnitsMapNoBevy, commands: &mut Commands) -> UnitsMap {
    let mut units_map: Vec<Option<Entity>> = Vec::with_capacity(units_map_no_bevy.size);
    for unit in units_map_no_bevy.units.into_iter() {
        let Some(unit) = unit else {
            units_map.push(None);
            continue;
        };
        match unit.unit_type {
            UnitType::Helper => {
                let unit = commands
                    .spawn((
                        Helper {
                            player_id: unit.id,
                            player_race: unit.player_race,
                            unit_data: HELPER,
                            active_buffs: Buffs::default(),
                            active_debuffs: Debuffs::default(),
                        },
                        MovementPointsMax(HELPER.movement_points.0),
                    ))
                    .id();
                units_map.push(Some(unit));
            }
            _ => unreachable!(),
        }
    }
    UnitsMap {
        map: units_map,
        size: units_map_no_bevy.size,
    }
}

fn spawn_building(
    buildings_map_no_bevy: BuildingMapNoBevy,
    commands: &mut Commands,
) -> BuildingMap {
    let mut buildings_map = Vec::<Option<Entity>>::with_capacity(buildings_map_no_bevy.size);

    for building in buildings_map_no_bevy.buildings.into_iter() {
        let Some(building) = building else {
            buildings_map.push(None);
            continue;
        };
        let building_data = match building.building_type {
            BuildingType::Capital => CAPITAL,
            BuildingType::CapturedCity => CAPTURED_CITY,
            BuildingType::BarbarianCity => BARBARIAN_CITY,
            BuildingType::House => HOUSE,
            BuildingType::MediumBuilding => MEDIUM_BUILDING,
            BuildingType::LargeBuilding => LARGE_BUILDING,
            BuildingType::ResearchCenter => RESEARCH_CENTER,
            _ => unreachable!(),
        };
        let building = commands
            .spawn(Building {
                id: building.id,
                player_race: building.player_race,
                level: BuildingLevel::Standard,
                building_data,
                active_buffs: Buffs::default(),
                active_debuffs: Debuffs::default(),
            })
            .id();
        buildings_map.push(Some(building));
    }
    BuildingMap {
        map: buildings_map,
        size: buildings_map_no_bevy.size,
    }
}

fn spawn_bosses(bosses_map_no_bevy: BossMapNoBevy, commands: &mut Commands) -> BossMap {
    let mut bosses_map = Vec::<Option<Entity>>::with_capacity(bosses_map_no_bevy.size);

    for boss in bosses_map_no_bevy.bosses.into_iter() {
        let Some(boss) = boss else {
            bosses_map.push(None);
            continue;
        };
        let entity = commands
            .spawn(Boss::new(boss.id, boss.player_race, boss.boss_type))
            .id();
        bosses_map.push(Some(entity));
    }
    BossMap {
        map: bosses_map,
        size: bosses_map_no_bevy.size,
    }
}

fn map_ready(
    commands: Commands,
    task: Option<ResMut<MapGenerationTask>>,
    get_task: Option<ResMut<GetMapTask>>,
    mut next_state: ResMut<NextState<MapGenerationLoadingState>>,
    mut config_type: ResMut<ConfigType>,
    mut navigation: MessageWriter<AppNavigation>,
) {
    match config_type.game_mode {
        GameModeConfig::Local(_) => {
            let Some(mut task) = task else {
                return;
            };
            match poll_map_generation(commands, &mut task, &mut config_type) {
                MapPollStatus::Ready => {
                    println!("map ready");
                    next_state.set(MapGenerationLoadingState::Ready);
                }
                MapPollStatus::Failed => {
                    eprintln!("Could not generate a balanced map, returning to main menu");
                    navigation.write(AppNavigation::OpenMainMenu);
                }
                MapPollStatus::Pending => {}
            }
        }
        GameModeConfig::Multiplayer(_) => {
            let Some(mut get_task) = get_task else {
                return;
            };
            match poll_get_map(commands, &mut get_task) {
                Ok(true) => {
                    println!("map ready");
                    next_state.set(MapGenerationLoadingState::Ready);
                }
                Ok(false) => {}
                Err(error) => {
                    eprintln!("Failed to get map: {error:?}");
                }
            }
        }
    }
}

// loading states
#[derive(States, Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum MapGenerationLoadingState {
    #[default]
    Disabled,
    Loading,
    Ready,
}

pub struct GameMapGeneration;

impl Plugin for GameMapGeneration {
    fn build(&self, app: &mut App) {
        app.init_state::<MapGenerationLoadingState>()
            .add_systems(
                OnEnter(MapGenerationLoadingState::Loading),
                start_map_generation,
            )
            .add_systems(
                Update,
                map_ready.run_if(in_state(MapGenerationLoadingState::Loading)),
            );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::components::{AiDifficulty, Id, PlayerRace};
    use crate::world::game_configs::{LocalPlayerConfig, PlayerConfig};
    use smol_str::SmolStr;

    #[test]
    fn medium_game_config_generates_with_starter_parks_and_safe_bosses() {
        let races = vec![
            (Id(0), PlayerRace::new(SmolStr::from("fire_mages"))),
            (Id(1), PlayerRace::new(SmolStr::from("water_mages"))),
            (Id(2), PlayerRace::new(SmolStr::from("stone_mages"))),
        ];
        let mut races = races;
        for i in 0..8u16 {
            races.push((
                Id(Id::BARBARIAN_RANGE.start as u16 + i),
                PlayerRace::new(SmolStr::from("Barbarian")),
            ));
        }
        let player_config = PlayerConfig::new(
            MapSize::Medium,
            MapShape::Jagged,
            Id(0),
            PlayerRace::new(SmolStr::from("fire_mages")),
        );
        let local = LocalPlayerConfig {
            seed: 42,
            races,
            ai_difficulty: AiDifficulty::Normal,
        };
        let mut config = GenerationConfig::new(&player_config, &local);
        let mut generated = None;
        for _ in 0..MAX_MAP_GENERATION_ATTEMPTS {
            if let Some(result) = try_generate_map_resources(&config) {
                generated = Some(result);
                break;
            }
            config.seed = next_seed(config.seed);
        }
        assert!(
            generated.is_some(),
            "medium map must be generatable with starter park and boss clearance"
        );
    }
}
