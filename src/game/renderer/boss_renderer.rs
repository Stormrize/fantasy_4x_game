use std::f32::consts::FRAC_PI_4;

use bevy::math::{Quat, Vec3};
use bevy::prelude::{Commands, Entity, Handle, IVec2, Transform, WorldAsset, WorldAssetRoot};

use crate::game::renderer::fog_memory::FogMemory;
use crate::world::game_configs::RenderConfig;
use crate::world::hex;

/// Boss models use the same base-at-zero convention as buildings. Scaling them
/// slightly larger than buildings keeps them readable as a threat on a tile.
const BOSS_MODEL_SCALE: f32 = 0.07;

/// Models are authored facing `+Z`. The camera looks from the `+X/+Z` diagonal,
/// so a quarter-turn faces every boss toward the viewer and spreads wings
/// horizontally across the screen.
const BOSS_FACING_YAW: f32 = FRAC_PI_4;

pub struct SpawnedBossesMeshes {
    pub entities: Vec<Entity>,
    pub mesh_handles: Vec<Handle<WorldAsset>>,
}

/// Spawns bosses for every remembered tile of a chunk, using `FogMemory` so
/// bosses on explored-only tiles stay visible as last seen.
pub fn spawn_bosses_meshes(
    commands: &mut Commands,
    config: &RenderConfig,
    coord: IVec2,
    memory: &FogMemory,
) -> SpawnedBossesMeshes {
    let chunk_size = config.chunk_size;
    let tile_size = config.tile_size;
    let mut spawned = SpawnedBossesMeshes {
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
            let Some(boss_type) = tile.boss else {
                continue;
            };
            let Some(handle) = config.boss_assets.get(&boss_type).cloned() else {
                continue;
            };

            let center = hex::tile_center(row, col, tile_size);

            let transform = Transform::from_xyz(center.x, 0.0, center.y)
                .with_rotation(Quat::from_rotation_y(BOSS_FACING_YAW))
                .with_scale(Vec3::splat(BOSS_MODEL_SCALE));
            let entity = commands
                .spawn((transform, WorldAssetRoot(handle.clone())))
                .id();

            spawned.entities.push(entity);
            spawned.mesh_handles.push(handle);
        }
    }

    spawned
}

pub fn despawn_bosses_meshes(commands: &mut Commands, spawned: SpawnedBossesMeshes) {
    for entity in spawned.entities {
        commands.entity(entity).despawn();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn boss_faces_the_camera_diagonal() {
        let facing = Quat::from_rotation_y(BOSS_FACING_YAW) * Vec3::Z;
        let expected = Vec3::new(1.0, 0.0, 1.0).normalize();
        assert!(
            (facing - expected).length() < 1e-4,
            "boss should face the camera, got {facing:?}"
        );
    }
}
