use bevy::asset::RenderAssetUsages;
use bevy::image::ImageSampler;
use bevy::prelude::{
    AlphaMode, Asset, Assets, Commands, DetectChanges, Handle, Image, Material, Mesh, Mesh3d,
    MeshMaterial3d, Meshable, Plane3d, Res, ResMut, Resource, Time, Transform, TypePath, Vec4,
};
use bevy::render::render_resource::{AsBindGroup, Extent3d, TextureDimension, TextureFormat};
use bevy::shader::ShaderRef;
use bevy::state::state_scoped::DespawnOnExit;

use crate::app::AppState;
use crate::world::game_configs::RenderConfig;
use crate::world::game_resources::fog_map::FogMap;
use crate::world::hex;

pub const FOG_SHADER_PATH: &str = "shaders/fog_cloud.wgsl";
/// Resolution of the world-space fog mask texture. Updated only when fog
/// visibility changes, so a single moderate texture is cheap.
pub const FOG_TEXTURE_SIZE: u32 = 256;
/// Mask units faded per second; 255 units disappear in ~0.85s at base speed.
const FOG_REVEAL_SPEED: f32 = 300.0;

/// Single cloud layer covering the whole map. The texture stores which world
/// regions are still hidden; the shader turns it into wispy clouds.
#[derive(Asset, TypePath, AsBindGroup, Debug, Clone)]
pub struct FogMaterial {
    /// `x` = world min X, `y` = world min Z, `z` = width, `w` = depth.
    #[uniform(0)]
    pub bounds: Vec4,
    #[texture(1)]
    #[sampler(2)]
    pub fog_texture: Handle<Image>,
    /// `x` = elapsed time, used for uneven wind-driven dissipation.
    #[uniform(3)]
    pub anim: Vec4,
}

impl Material for FogMaterial {
    fn fragment_shader() -> ShaderRef {
        FOG_SHADER_PATH.into()
    }

    fn alpha_mode(&self) -> AlphaMode {
        AlphaMode::Blend
    }

    fn enable_prepass() -> bool {
        false
    }

    fn enable_shadows() -> bool {
        false
    }
}

/// World-space rectangle covered by the cloud plane.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FogBounds {
    pub min_x: f32,
    pub min_z: f32,
    pub width: f32,
    pub depth: f32,
}

impl FogBounds {
    pub fn from_map(size: usize, tile_size: f32) -> Self {
        let row_spacing = hex::row_spacing(tile_size);
        let column_spacing = hex::column_spacing(tile_size);
        let radius = hex::circumradius(tile_size);
        let last = size.saturating_sub(1) as f32;

        // Flat-top hexes extend by the circumradius along X and by the
        // inradius (`tile_size / 2`) along Z; keep a small margin.
        let min_x = -radius;
        let max_x = last * row_spacing + radius;
        let min_z = -radius;
        let max_z = (last + 0.5) * column_spacing + radius;

        Self {
            min_x,
            min_z,
            width: (max_x - min_x).max(1.0),
            depth: (max_z - min_z).max(1.0),
        }
    }

    pub fn center(&self) -> (f32, f32) {
        (self.min_x + self.width * 0.5, self.min_z + self.depth * 0.5)
    }

    pub fn contains(&self, x: f32, z: f32) -> bool {
        x >= self.min_x
            && x <= self.min_x + self.width
            && z >= self.min_z
            && z <= self.min_z + self.depth
    }
}

/// Handles and fade state of the currently spawned fog cloud.
#[derive(Resource)]
pub struct FogCloud {
    pub image: Handle<Image>,
    pub material: Handle<FogMaterial>,
    pub bounds: FogBounds,
    /// Per-texel target mask (`0` revealed, `255` hidden).
    pub target: Vec<f32>,
    /// Per-texel current mask animated towards `target`.
    pub current: Vec<f32>,
}

/// Deterministic per-texel fade multiplier so neighbouring fog patches dissolve
/// at different moments instead of fading uniformly.
fn fog_texel_speed(x: u32, y: u32) -> f32 {
    let mut hash = x.wrapping_mul(0x9e37_79b1) ^ y.wrapping_mul(0x85eb_ca77);
    hash ^= hash >> 13;
    hash = hash.wrapping_mul(0xc2b2_ae3d);
    hash ^= hash >> 16;
    0.55 + (hash & 0xffff) as f32 / 65_535.0 * 0.95
}

/// Moves `current` towards `target` by one time step. Returns `true` when any
/// texel changed so the upload can be skipped while the fog is settled.
pub fn advance_fog_mask(
    current: &mut [f32],
    target: &[f32],
    dt: f32,
    resolution: u32,
    speed: f32,
) -> bool {
    let step = dt.max(0.0) * speed;
    let mut changed = false;

    for y in 0..resolution {
        for x in 0..resolution {
            let index = (y * resolution + x) as usize;
            let (Some(value), Some(desired)) = (current.get_mut(index), target.get(index)) else {
                continue;
            };
            let delta = *desired - *value;
            if delta.abs() <= 0.01 {
                if *value != *desired {
                    *value = *desired;
                    changed = true;
                }
                continue;
            }

            let rate = step * fog_texel_speed(x, y);
            let next = if delta > 0.0 {
                (*value + rate).min(*desired)
            } else {
                (*value - rate).max(*desired)
            };
            if next != *value {
                *value = next;
                changed = true;
            }
        }
    }

    changed
}

fn fog_mask_to_texture_rgba(current: &[f32]) -> Vec<u8> {
    let mut data = Vec::with_capacity(current.len() * 4);
    for &value in current {
        let value = value.clamp(0.0, 255.0).round() as u8;
        data.extend_from_slice(&[value, value, value, 255]);
    }
    data
}

/// Builds the fog mask texture: `255` where the local player has not explored
/// the tile yet, `0` on explored tiles. Void tiles are fogged as well.
pub fn build_fog_texture_data(
    fog_map: &FogMap,
    bounds: &FogBounds,
    tile_size: f32,
    resolution: u32,
) -> Vec<u8> {
    let resolution = resolution.max(1);
    let mut data = vec![0u8; (resolution * resolution * 4) as usize];

    for y in 0..resolution {
        for x in 0..resolution {
            let world_x = bounds.min_x + (x as f32 + 0.5) / resolution as f32 * bounds.width;
            let world_z = bounds.min_z + (y as f32 + 0.5) / resolution as f32 * bounds.depth;
            let tile = hex::world_to_tile(world_x, world_z, tile_size);

            let in_map = bounds.contains(world_x, world_z)
                && tile.x >= 0
                && tile.y >= 0
                && (tile.x as usize) < fog_map.size
                && (tile.y as usize) < fog_map.size;
            let hidden =
                in_map && !fog_map.is_general_visible_player(tile.x as usize, tile.y as usize);

            let value = if hidden { 255 } else { 0 };
            let index = ((y * resolution + x) * 4) as usize;
            data[index] = value;
            data[index + 1] = value;
            data[index + 2] = value;
            data[index + 3] = 255;
        }
    }

    data
}

fn create_fog_texture(data: &[u8], resolution: u32) -> Image {
    let mut image = Image::new_fill(
        Extent3d {
            width: resolution,
            height: resolution,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        data,
        TextureFormat::Rgba8Unorm,
        RenderAssetUsages::MAIN_WORLD | RenderAssetUsages::RENDER_WORLD,
    );
    image.sampler = ImageSampler::linear();
    image
}

pub fn spawn_fog_cloud(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    fog_materials: &mut Assets<FogMaterial>,
    images: &mut Assets<Image>,
    fog_map: &FogMap,
    config: &RenderConfig,
) -> FogCloud {
    let bounds = FogBounds::from_map(fog_map.size, config.tile_size);
    let data = build_fog_texture_data(fog_map, &bounds, config.tile_size, FOG_TEXTURE_SIZE);
    let image = images.add(create_fog_texture(&data, FOG_TEXTURE_SIZE));

    let material = fog_materials.add(FogMaterial {
        bounds: Vec4::new(bounds.min_x, bounds.min_z, bounds.width, bounds.depth),
        fog_texture: image.clone(),
        anim: Vec4::ZERO,
    });

    let mesh = meshes.add(Plane3d::default().mesh().size(bounds.width, bounds.depth));
    let (center_x, center_z) = bounds.center();
    commands.spawn((
        Mesh3d(mesh),
        MeshMaterial3d(material.clone()),
        Transform::from_xyz(center_x, config.tile_size * 0.03, center_z),
        DespawnOnExit(AppState::InGameRenderer),
    ));

    let target: Vec<f32> = data.chunks_exact(4).map(|c| c[0] as f32).collect();
    FogCloud {
        image,
        material,
        bounds,
        current: target.clone(),
        target,
    }
}

/// Smoothly animates the fog mask towards the current visibility and feeds the
/// elapsed time to the shader for direction-dependent dissipation.
pub fn update_fog_cloud_texture(
    time: Res<Time>,
    fog_map: Res<FogMap>,
    config: Res<RenderConfig>,
    mut cloud: ResMut<FogCloud>,
    mut images: ResMut<Assets<Image>>,
    mut fog_materials: ResMut<Assets<FogMaterial>>,
) {
    let cloud = &mut *cloud;
    if fog_map.is_changed() {
        let data =
            build_fog_texture_data(&fog_map, &cloud.bounds, config.tile_size, FOG_TEXTURE_SIZE);
        cloud.target = data.chunks_exact(4).map(|c| c[0] as f32).collect();
    }

    let changed = advance_fog_mask(
        &mut cloud.current,
        &cloud.target,
        time.delta_secs(),
        FOG_TEXTURE_SIZE,
        FOG_REVEAL_SPEED,
    );
    if changed {
        let data = fog_mask_to_texture_rgba(&cloud.current);
        if let Some(mut image) = images.get_mut(&cloud.image) {
            image.data = Some(data);
        }
    }

    let material_handle = cloud.material.clone();
    if let Some(mut material) = fog_materials.get_mut(&material_handle) {
        material.anim.x = time.elapsed_secs();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::game_resources::fog_map::Fog;

    fn test_fog_map(size: usize, visible: &[(usize, usize)]) -> FogMap {
        let mut map = vec![Fog::new(false, Vec::new(), false, Vec::new()); size * size];
        for &(row, col) in visible {
            map[row * size + col].general_visible_player = true;
        }
        FogMap {
            map,
            size,
            debug_full_visibility: false,
        }
    }

    fn texel_at(bounds: &FogBounds, resolution: u32, world: (f32, f32)) -> usize {
        let x = (((world.0 - bounds.min_x) / bounds.width) * resolution as f32).floor() as u32;
        let y = (((world.1 - bounds.min_z) / bounds.depth) * resolution as f32).floor() as u32;
        ((y * resolution + x) * 4) as usize
    }

    #[test]
    fn bounds_cover_all_tile_centers() {
        let tile_size = 4.0;
        let size = 8;
        let bounds = FogBounds::from_map(size, tile_size);

        for row in 0..size as i32 {
            for col in 0..size as i32 {
                let center = hex::tile_center(row, col, tile_size);
                assert!(
                    bounds.contains(center.x, center.y),
                    "tile ({row}, {col}) center must be inside fog bounds"
                );
            }
        }
    }

    #[test]
    fn fog_texture_marks_visible_tiles_clear_and_others_fogged() {
        let tile_size = 4.0;
        let resolution = 64;
        let size = 5;
        let bounds = FogBounds::from_map(size, tile_size);
        let fog_map = test_fog_map(size, &[(2, 2)]);

        let data = build_fog_texture_data(&fog_map, &bounds, tile_size, resolution);

        let visible_center = hex::tile_center(2, 2, tile_size);
        let hidden_center = hex::tile_center(1, 1, tile_size);
        let visible = texel_at(&bounds, resolution, (visible_center.x, visible_center.y));
        let hidden = texel_at(&bounds, resolution, (hidden_center.x, hidden_center.y));

        assert_eq!(data[visible], 0, "visible tile must have no fog");
        assert_eq!(data[hidden], 255, "unexplored tile must be covered by fog");
    }

    #[test]
    fn fog_texture_covers_void_tiles_too() {
        let tile_size = 4.0;
        let resolution = 64;
        let size = 3;
        let bounds = FogBounds::from_map(size, tile_size);
        let fog_map = test_fog_map(size, &[]);

        let data = build_fog_texture_data(&fog_map, &bounds, tile_size, resolution);
        let void_like = texel_at(&bounds, resolution, (0.0, 0.0));

        assert_eq!(data[void_like], 255);
    }

    #[test]
    fn fog_mask_advances_towards_target_and_stops() {
        let mut current = vec![255.0; 4];
        let target = vec![0.0; 4];

        let moved = advance_fog_mask(&mut current, &target, 0.01, 2, 300.0);
        assert!(moved);
        assert!(current.iter().all(|&v| v > 0.0 && v < 255.0));

        let settled = advance_fog_mask(&mut current, &target, 10.0, 2, 300.0);
        assert!(settled);
        assert!(current.iter().all(|&v| v == 0.0));

        assert!(!advance_fog_mask(&mut current, &target, 1.0, 2, 300.0));
    }

    #[test]
    fn fog_texel_speeds_vary_and_stay_bounded() {
        let speeds: Vec<f32> = (0..16)
            .map(|i| fog_texel_speed(i as u32, (i * 7) as u32 % 13))
            .collect();
        assert!(speeds.iter().all(|&s| (0.55..=1.5).contains(&s)));
        assert!(
            speeds
                .windows(2)
                .any(|pair| (pair[0] - pair[1]).abs() > 1e-3)
        );
    }
}
