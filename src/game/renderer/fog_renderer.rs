use bevy::prelude::{
    AssetServer, Assets, Commands, Entity, Handle, IVec2, Image, Mesh, Mesh3d, MeshMaterial3d,
    RegularPolygon, StandardMaterial, Transform, default,
};

use crate::world::game_configs::RenderConfig;
use crate::world::game_resources::fog_map::FogMap;
use crate::world::hex;

pub struct SpawnedFogMeshes {
    pub entities: Vec<Entity>,
    pub mesh_handles: Vec<Handle<Mesh>>,
}

pub fn spawn_fog_meshes(
    commands: &mut Commands,
    config: &RenderConfig,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    coord: IVec2,
    asset_server: &AssetServer,
    fog_map: &FogMap,
) -> SpawnedFogMeshes {
    let chunk_size = config.chunk_size as i32;
    let tile_size = config.tile_size;
    let radius = hex::circumradius(tile_size);

    let min_row = coord.x * chunk_size;
    let min_col = coord.y * chunk_size;

    let mut spawned = SpawnedFogMeshes {
        entities: Vec::with_capacity(config.chunk_size * config.chunk_size),
        mesh_handles: Vec::with_capacity(config.chunk_size * config.chunk_size),
    };

    for row in min_row..min_row + chunk_size {
        for col in min_col..min_col + chunk_size {
            if row < 0 || col < 0 || row as usize >= fog_map.size || col as usize >= fog_map.size {
                continue;
            }

            if fog_map.is_general_visible_player(row as usize, col as usize) {
                continue;
            }

            let handle: Handle<Image> = asset_server.load("fog.png");

            let mesh_handle = meshes.add(RegularPolygon::new(radius * 1.01, 6));

            let center = hex::tile_center(row, col, tile_size);

            let entity = commands
                .spawn((
                    Mesh3d(mesh_handle.clone()),
                    MeshMaterial3d(materials.add(StandardMaterial {
                        base_color_texture: Some(handle.clone()),
                        unlit: true,
                        ..default()
                    })),
                    Transform::from_xyz((center.x + 1.0), 1.0, (center.y + 1.0))
                        .with_rotation(hex::flat_top_rotation()),
                ))
                .id();

            spawned.entities.push(entity);
            spawned.mesh_handles.push(mesh_handle.clone());
        }
    }

    spawned
}

pub fn despawn_fog_meshes(
    commands: &mut Commands,
    images: &mut Assets<Mesh>,
    spawned: SpawnedFogMeshes,
) {
    for entity in spawned.entities {
        commands.entity(entity).despawn();
    }

    for mesh_handle in spawned.mesh_handles {
        images.remove(mesh_handle.id());
    }
}
