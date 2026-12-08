use bevy::prelude::{
    Assets, Commands, Entity, Extrusion, Handle, IVec2, Mesh, Mesh3d, MeshMaterial3d,
    RegularPolygon, Transform,
};

use crate::game::renderer::fog_memory::FogMemory;
use crate::world::game_configs::RenderConfig;
use crate::world::hex;

pub struct SpawnedTerrainMeshes {
    pub entities: Vec<Entity>,
    pub mesh_handles: Vec<Handle<Mesh>>,
}

/// Spawns hexagonal terrain for every explored tile of a chunk.
///
/// Full visibility always shows the current biome. Tiles that are only explored
/// use the last state the local player saw (`FogMemory`), so they never leak
/// live information through the fog.
pub fn spawn_terrain_meshes(
    commands: &mut Commands,
    config: &RenderConfig,
    meshes: &mut Assets<Mesh>,
    coord: IVec2,
    memory: &FogMemory,
) -> SpawnedTerrainMeshes {
    let chunk_size = config.chunk_size as i32;
    let tile_size = config.tile_size;
    let radius = hex::circumradius(tile_size);
    let depth = (tile_size * 0.15).max(0.05);

    let min_row = coord.x * chunk_size;
    let min_col = coord.y * chunk_size;

    let mut spawned = SpawnedTerrainMeshes {
        entities: Vec::with_capacity(config.chunk_size * config.chunk_size),
        mesh_handles: Vec::with_capacity(config.chunk_size * config.chunk_size),
    };

    for row in min_row..min_row + chunk_size {
        for col in min_col..min_col + chunk_size {
            let Some(tile) = memory.get(row as usize, col as usize) else {
                continue;
            };
            let Some(terrain) = &tile.terrain else {
                continue;
            };

            if config.assets_registry.get(&terrain.race).is_none() {
                continue;
            }

            let handle = config
                .assets_registry
                .get(&terrain.race)
                .unwrap_or_else(|| {
                    panic!("assets for this race do not exist, if it is moded race, dont forget to configure assets");
                })
                .get_biome(terrain.index);

            let mesh_handle = meshes.add(Extrusion::new(RegularPolygon::new(radius, 6), depth));

            let center = hex::tile_center(row, col, tile_size);

            let entity = commands
                .spawn((
                    Transform::from_xyz(center.x, -depth * 0.5, center.y)
                        .with_rotation(hex::flat_top_rotation()),
                    Mesh3d(mesh_handle.clone()),
                    MeshMaterial3d(handle.clone()),
                ))
                .id();

            spawned.entities.push(entity);
            spawned.mesh_handles.push(mesh_handle);
        }
    }
    spawned
}

pub fn despawn_terrain_meshes(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    spawned: SpawnedTerrainMeshes,
) {
    for entity in spawned.entities {
        commands.entity(entity).despawn();
    }

    for mesh_handle in spawned.mesh_handles {
        meshes.remove(mesh_handle.id());
    }
}
