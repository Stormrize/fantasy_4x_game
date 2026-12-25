use bevy::math::Vec3;
use bevy::prelude::{Commands, Entity, Handle, IVec2, Transform, WorldAsset, WorldAssetRoot};

use crate::game::renderer::fog_memory::FogMemory;
use crate::world::game_configs::RenderConfig;
use crate::world::game_resources::data::building::BuildingType;
use crate::world::hex;

pub struct SpawnedBuildingsMeshes {
    pub entities: Vec<Entity>,
    pub mesh_handles: Vec<Handle<WorldAsset>>,
}

/// Spawns buildings for every explored tile of a chunk, using remembered data
/// for explored-only tiles.
pub fn spawn_buildings_meshes(
    commands: &mut Commands,
    config: &RenderConfig,
    coord: IVec2,
    memory: &FogMemory,
) -> SpawnedBuildingsMeshes {
    let chunk_size = config.chunk_size;
    let tile_size = config.tile_size;
    let mut spawned = SpawnedBuildingsMeshes {
        entities: Vec::with_capacity(chunk_size),
        mesh_handles: Vec::with_capacity(chunk_size),
    };

    let min_row = coord.x * chunk_size as i32;
    let min_col = coord.y * chunk_size as i32;
    let max_row = min_row + chunk_size as i32;
    let max_col = min_col + chunk_size as i32;

    for row in min_row..max_row {
        for col in min_col..max_col {
            let Some(tile) = memory.get(row as usize, col as usize) else {
                continue;
            };
            let Some(building) = &tile.building else {
                continue;
            };

            let handle = match building.building_type {
                BuildingType::Capital | BuildingType::CapturedCity => {
                    let Some(race_assets) = config.assets_registry.get(&building.race) else {
                        continue;
                    };
                    let Some(handle) = race_assets.get_building(building.building_type) else {
                        continue;
                    };
                    handle
                }
                building_type => {
                    let Some(handle) = config.building_assets.get(&building_type).cloned() else {
                        continue;
                    };
                    handle
                }
            };

            let center = hex::tile_center(row, col, tile_size);

            let entity = commands
                .spawn((
                    Transform::from_xyz(center.x, 0.0, center.y).with_scale(Vec3::splat(0.07)),
                    WorldAssetRoot(handle.clone()),
                ))
                .id();

            spawned.entities.push(entity);
            spawned.mesh_handles.push(handle);
        }
    }

    spawned
}

pub fn despawn_buildings_meshes(commands: &mut Commands, spawned: SpawnedBuildingsMeshes) {
    for entity in spawned.entities {
        commands.entity(entity).despawn();
    }
}
