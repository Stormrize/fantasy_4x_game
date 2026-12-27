use bevy::math::Vec3;
use bevy::prelude::{Commands, Entity, Handle, IVec2, Transform, WorldAsset, WorldAssetRoot};

use crate::game::renderer::fog_memory::FogMemory;
use crate::world::game_configs::RenderConfig;
use crate::world::hex;

pub struct SpawnedResourceMeshes {
    pub entities: Vec<Entity>,
    pub mesh_handles: Vec<Handle<WorldAsset>>,
}

/// Spawns resources for every explored tile of a chunk, using remembered data
/// for explored-only tiles.
pub fn spawn_resource_meshes(
    commands: &mut Commands,
    config: &RenderConfig,
    coord: IVec2,
    memory: &FogMemory,
) -> SpawnedResourceMeshes {
    let chunk_size = config.chunk_size;
    let tile_size = config.tile_size;

    let mut spawned = SpawnedResourceMeshes {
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
            let Some(kind) = tile.resource else {
                continue;
            };

            let Some(handle) = config.resource_assets.get(&kind).cloned() else {
                continue;
            };

            let center = hex::tile_center(row, col, tile_size);

            // Models follow the buildings' base-at-zero convention.
            let transform = Transform::from_xyz(center.x, 0.0, center.y)
                .with_scale(Vec3::splat(kind.model_scale()));
            let entity = commands
                .spawn((transform, WorldAssetRoot(handle.clone())))
                .id();

            spawned.entities.push(entity);
            spawned.mesh_handles.push(handle);
        }
    }

    spawned
}

pub fn despawn_resource_meshes(commands: &mut Commands, spawned: SpawnedResourceMeshes) {
    for entity in spawned.entities {
        commands.entity(entity).despawn();
    }
}
