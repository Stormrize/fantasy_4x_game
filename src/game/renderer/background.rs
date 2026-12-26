use bevy::post_process::bloom::Bloom;
use bevy::prelude::*;
use bevy::render::render_resource::AsBindGroup;
use bevy::render::view::Tonemapping;
use bevy::shader::ShaderRef;
use bevy::sprite_render::{AlphaMode2d, Material2d};
use bevy::state::state_scoped::DespawnOnExit;
use bevy::window::PrimaryWindow;

use crate::app::AppState;
use crate::world::game_configs::{ConfigType, GameModeConfig};

pub const STAR_BACKGROUND_SHADER_PATH: &str = "shaders/star_background.wgsl";

/// Static full-screen night sky with procedural stars. Rendering it through a
/// second 2D camera keeps it independent from camera pan/zoom.
#[derive(Asset, TypePath, AsBindGroup, Debug, Clone)]
pub struct StarBackgroundMaterial {
    /// `x` = brightness, `y` = nebula phase, `z`/`w` = salt halves.
    #[uniform(0)]
    pub params: Vec4,
}

/// Mixes a game seed so adjacent seeds (seed, seed + 1) produce unrelated skies.
fn hash_seed(seed: u32) -> u32 {
    let mut x = seed.wrapping_add(0x9e3779b9);
    x = (x ^ (x >> 16)).wrapping_mul(0x85ebca6b);
    x = (x ^ (x >> 13)).wrapping_mul(0xc2b2ae35);
    x ^ (x >> 16)
}

/// Builds shader params for a game seed. The salt is split into two 16-bit
/// halves because `f32` cannot represent an arbitrary `u32` exactly.
pub fn star_background_params(seed: u32) -> Vec4 {
    let mixed = hash_seed(seed);
    let phase = (mixed & 0xffff) as f32 / 65536.0 * 64.0;
    let hi = ((mixed >> 16) & 0xffff) as f32;
    let lo = (mixed & 0xffff) as f32;
    Vec4::new(1.0, phase, hi, lo)
}

fn initial_star_params(config: Option<&ConfigType>) -> Vec4 {
    match config.map(|config| &config.game_mode) {
        Some(GameModeConfig::Local(local)) => star_background_params(local.seed),
        // Online games have no shared seed yet, so use a fresh sky per session.
        _ => star_background_params(rand::random_range(0..u32::MAX)),
    }
}

impl Material2d for StarBackgroundMaterial {
    fn fragment_shader() -> ShaderRef {
        STAR_BACKGROUND_SHADER_PATH.into()
    }

    fn alpha_mode(&self) -> AlphaMode2d {
        AlphaMode2d::Opaque
    }
}

#[derive(Component)]
pub struct StarBackground;

pub fn spawn_star_background(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StarBackgroundMaterial>>,
    window_q: Query<&Window, With<PrimaryWindow>>,
    config: Option<Res<ConfigType>>,
) {
    commands.spawn((
        Camera2d,
        Camera {
            order: -1,
            ..default()
        },
        Tonemapping::TonyMcMapface,
        Bloom {
            intensity: 0.32,
            ..Bloom::NATURAL
        },
        DespawnOnExit(AppState::InGameRenderer),
    ));

    let side = window_q
        .single()
        .map(|window| window.width().max(window.height()))
        .unwrap_or(1920.0)
        .max(1.0);

    commands.spawn((
        StarBackground,
        Mesh2d(meshes.add(Rectangle::new(1.0, 1.0))),
        MeshMaterial2d(materials.add(StarBackgroundMaterial {
            params: initial_star_params(config.as_deref()),
        })),
        Transform::from_scale(Vec3::new(side, side, 1.0)),
        DespawnOnExit(AppState::InGameRenderer),
    ));
}

/// Keeps the star quad large enough to cover the viewport. The quad is square
/// and centered, so star coordinates stay isotropic on any aspect ratio.
/// Also reloads the layout when the local game seed changes (world regenerate).
pub fn sync_star_background(
    window_q: Query<&Window, With<PrimaryWindow>>,
    config: Option<Res<ConfigType>>,
    mut materials: ResMut<Assets<StarBackgroundMaterial>>,
    mut quads: Query<
        (&mut Transform, &MeshMaterial2d<StarBackgroundMaterial>),
        With<StarBackground>,
    >,
) {
    let side = window_q
        .single()
        .ok()
        .map(|window| window.width().max(window.height()).max(1.0));

    let desired = match config.as_deref().map(|config| &config.game_mode) {
        Some(GameModeConfig::Local(local)) => Some(star_background_params(local.seed)),
        _ => None,
    };

    for (mut transform, material_handle) in &mut quads {
        if let Some(side) = side
            && ((transform.scale.x - side).abs() > 0.5 || (transform.scale.y - side).abs() > 0.5)
        {
            transform.scale = Vec3::new(side, side, 1.0);
        }

        let Some(desired) = desired else {
            continue;
        };
        let Some(current) = materials.get(&material_handle.0).map(|m| m.params) else {
            continue;
        };
        // Keep brightness runtime-owned, refresh only seed-derived fields.
        if (current.y != desired.y || current.z != desired.z || current.w != desired.w)
            && let Some(mut material) = materials.get_mut(&material_handle.0)
        {
            material.params = Vec4::new(current.x, desired.y, desired.z, desired.w);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn star_params_are_stable_for_same_seed() {
        assert_eq!(star_background_params(42), star_background_params(42));
    }

    #[test]
    fn star_params_differ_for_different_seeds() {
        let a = star_background_params(0);
        let b = star_background_params(1);
        assert_ne!((a.y, a.z, a.w), (b.y, b.z, b.w));
    }

    #[test]
    fn star_params_encode_seed_halves_exactly() {
        for seed in [0u32, 1, 42, u32::MAX, 0x1234_5678] {
            let p = star_background_params(seed);
            assert_eq!(p.z.fract(), 0.0);
            assert_eq!(p.w.fract(), 0.0);
            assert!((0.0..=65535.0).contains(&p.z));
            assert!((0.0..=65535.0).contains(&p.w));
            assert_eq!((p.z as u32) << 16 | p.w as u32, hash_seed(seed));
        }
    }
}
