use std::f32::consts::{FRAC_PI_2, TAU};

use bevy::asset::RenderAssetUsages;
use bevy::mesh::{Indices, Mesh, PrimitiveTopology};
use bevy::platform::collections::HashMap;
use bevy::prelude::{
    AlphaMode, Asset, Assets, Color, Commands, Entity, Handle, IVec2, LinearRgba, Material, Mesh3d,
    MeshMaterial3d, MessageReader, Res, ResMut, Resource, Transform, TypePath, Vec3, Vec4,
};
use bevy::render::render_resource::AsBindGroup;
use bevy::shader::ShaderRef;
use bevy::state::state_scoped::DespawnOnExit;

use crate::app::AppState;
use crate::game::renderer::fog_memory::FogMemory;
use crate::utils_debug::regenerate_world::RegenerateWorldEvent;
use crate::world::events::render_selection_messages::{
    RenderBoss, RenderBuilding, RenderFog, RenderResource, RenderSelectionClear, RenderTerrain,
    RenderUnit,
};
use crate::world::game_configs::RenderConfig;
use crate::world::hex;

pub const SELECTION_SHADER_PATH: &str = "shaders/selection_ring.wgsl";
const HIGHLIGHT_HEIGHT_FACTOR: f32 = 0.025;

/// Selection outline follows the tile silhouette with a small inner offset so
/// the lamp stays inside the hexagon border.
const RING_INNER_SCALE: f32 = 0.78;
const RING_OUTER_SCALE: f32 = 1.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SelectionKind {
    UnitReachable,
    BuildingControl,
    Single,
}

/// Transparent ring drawn on top of a hex tile. The fragment shader shapes the
/// glow from the ring UVs, so the mesh only needs the inner/outer edges.
#[derive(Asset, TypePath, AsBindGroup, Debug, Clone)]
pub struct SelectionMaterial {
    #[uniform(0)]
    pub color: LinearRgba,
    /// `x` = tile size, `y` = hex radius, `z` = ring width, `w` = reserved.
    #[uniform(1)]
    pub params: Vec4,
}

impl Material for SelectionMaterial {
    fn fragment_shader() -> ShaderRef {
        SELECTION_SHADER_PATH.into()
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

#[derive(Resource)]
pub struct SelectionRenderAssets {
    pub materials: HashMap<SelectionKind, [Handle<SelectionMaterial>; 3]>,
    pub overlay_mesh: Handle<Mesh>,
}

impl SelectionRenderAssets {
    pub fn material(
        &self,
        kind: SelectionKind,
        biome_index: usize,
    ) -> Option<&Handle<SelectionMaterial>> {
        self.materials.get(&kind)?.get(biome_index)
    }
}

#[derive(Resource, Default)]
pub struct SelectionHighlightState {
    pub entities: Vec<Entity>,
}

fn build_selection_ring_mesh() -> Mesh {
    const SEGMENTS: usize = 6;
    let mut positions: Vec<[f32; 3]> = Vec::with_capacity(SEGMENTS * 2);
    let mut uvs: Vec<[f32; 2]> = Vec::with_capacity(SEGMENTS * 2);
    let mut indices: Vec<u32> = Vec::new();

    for seg in 0..SEGMENTS {
        let angle = FRAC_PI_2 + seg as f32 / SEGMENTS as f32 * TAU;
        let cos = angle.cos();
        let sin = angle.sin();

        positions.push([cos * RING_INNER_SCALE, sin * RING_INNER_SCALE, 0.0]);
        uvs.push([0.0, 0.0]);

        positions.push([cos * RING_OUTER_SCALE, sin * RING_OUTER_SCALE, 0.0]);
        uvs.push([1.0, 0.0]);
    }

    for seg in 0..SEGMENTS {
        let next = (seg + 1) % SEGMENTS;
        let inner = (seg * 2) as u32;
        let outer = inner + 1;
        let next_inner = (next * 2) as u32;
        let next_outer = next_inner + 1;

        // Wound so the face normal points toward +Z, which `flat_top_rotation`
        // turns upward (+Y) for the top-down camera.
        indices.extend_from_slice(&[inner, outer, next_outer]);
        indices.extend_from_slice(&[inner, next_outer, next_inner]);
    }

    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::MAIN_WORLD | RenderAssetUsages::RENDER_WORLD,
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
    .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uvs)
    .with_inserted_indices(Indices::U32(indices))
}

pub fn build_selection_render_assets(
    config: &RenderConfig,
    selection_materials: &mut Assets<SelectionMaterial>,
    meshes: &mut Assets<Mesh>,
) -> SelectionRenderAssets {
    let tile_size = config.tile_size;
    let radius = hex::circumradius(tile_size);
    let ring_width = (radius * 0.14).max(tile_size * 0.03);
    let kinds = [
        (SelectionKind::UnitReachable, Color::srgb(0.25, 1.0, 0.55)),
        (SelectionKind::BuildingControl, Color::srgb(0.35, 0.65, 1.0)),
        (SelectionKind::Single, Color::srgb(1.0, 0.85, 0.35)),
    ];

    let mut materials = HashMap::default();
    for (kind, color) in kinds {
        let handles = std::array::from_fn(|_| {
            selection_materials.add(SelectionMaterial {
                color: color.to_linear(),
                params: Vec4::new(tile_size, radius, ring_width, 0.0),
            })
        });
        materials.insert(kind, handles);
    }

    SelectionRenderAssets {
        materials,
        overlay_mesh: meshes.add(build_selection_ring_mesh()),
    }
}

#[allow(clippy::too_many_arguments)]
pub fn render_selection_highlights(
    mut commands: Commands,
    mut state: ResMut<SelectionHighlightState>,
    config: Res<RenderConfig>,
    assets: Res<SelectionRenderAssets>,
    memory: Res<FogMemory>,
    mut terrain_msgs: MessageReader<RenderTerrain>,
    mut resource_msgs: MessageReader<RenderResource>,
    mut building_msgs: MessageReader<RenderBuilding>,
    mut boss_msgs: MessageReader<RenderBoss>,
    mut unit_msgs: MessageReader<RenderUnit>,
    mut fog_msgs: MessageReader<RenderFog>,
    mut clear_msgs: MessageReader<RenderSelectionClear>,
    mut regenerate_msgs: MessageReader<RegenerateWorldEvent>,
) {
    let mut clear = false;
    for _ in clear_msgs.read() {
        clear = true;
    }
    for _ in regenerate_msgs.read() {
        clear = true;
    }

    let mut request: Option<(SelectionKind, Vec<IVec2>)> = None;
    for message in terrain_msgs.read() {
        request = Some((SelectionKind::Single, vec![message.pos]));
    }
    for message in resource_msgs.read() {
        request = Some((SelectionKind::Single, vec![message.pos]));
    }
    for message in boss_msgs.read() {
        request = Some((SelectionKind::Single, vec![message.pos]));
    }
    for message in fog_msgs.read() {
        request = Some((SelectionKind::Single, vec![message.pos]));
    }
    for message in building_msgs.read() {
        let tiles = if message.tiles.is_empty() {
            vec![message.pos]
        } else {
            message.tiles.clone()
        };
        request = Some((SelectionKind::BuildingControl, tiles));
    }
    for message in unit_msgs.read() {
        let tiles = if message.tiles.is_empty() {
            vec![message.pos]
        } else {
            message.tiles.clone()
        };
        request = Some((SelectionKind::UnitReachable, tiles));
    }

    if !clear && request.is_none() {
        return;
    }

    for entity in state.entities.drain(..) {
        commands.entity(entity).despawn();
    }

    let Some((kind, tiles)) = request else {
        return;
    };

    let tile_size = config.tile_size;
    let radius = hex::circumradius(tile_size);
    let highlight_y = tile_size * HIGHLIGHT_HEIGHT_FACTOR;

    for pos in tiles {
        if pos.x < 0 || pos.y < 0 {
            continue;
        }
        let Some(tile) = memory.get(pos.x as usize, pos.y as usize) else {
            continue;
        };
        let Some(terrain) = &tile.terrain else {
            continue;
        };
        // BiomeType indices start at 1 because index 0 is reserved for water.
        let biome_index = terrain.index.saturating_sub(1).min(2);
        let Some(material) = assets.material(kind, biome_index) else {
            continue;
        };

        let center = hex::tile_center(pos.x, pos.y, tile_size);
        let entity = commands
            .spawn((
                Transform::from_xyz(center.x, highlight_y, center.y)
                    .with_rotation(hex::flat_top_rotation())
                    .with_scale(Vec3::splat(radius)),
                Mesh3d(assets.overlay_mesh.clone()),
                MeshMaterial3d(material.clone()),
                DespawnOnExit(AppState::InGameRenderer),
            ))
            .id();
        state.entities.push(entity);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::mesh::VertexAttributeValues;

    #[test]
    fn selection_ring_mesh_has_hex_outline_and_uv_edges() {
        let mesh = build_selection_ring_mesh();
        let positions = match mesh.attribute(Mesh::ATTRIBUTE_POSITION) {
            Some(VertexAttributeValues::Float32x3(values)) => values.clone(),
            other => panic!("unexpected position attribute: {other:?}"),
        };
        let uvs = match mesh.attribute(Mesh::ATTRIBUTE_UV_0) {
            Some(VertexAttributeValues::Float32x2(values)) => values.clone(),
            other => panic!("unexpected uv attribute: {other:?}"),
        };

        assert_eq!(positions.len(), 12);
        assert_eq!(uvs.len(), positions.len());
        assert!(uvs.iter().any(|uv| uv[0] <= 0.001));
        assert!(uvs.iter().any(|uv| uv[0] >= 0.999));

        for (index, p) in positions.iter().enumerate() {
            let radial = (p[0] * p[0] + p[1] * p[1]).sqrt();
            let expected = if index % 2 == 0 {
                RING_INNER_SCALE
            } else {
                RING_OUTER_SCALE
            };
            assert!((radial - expected).abs() < 1e-4);
            assert!(p[2].abs() < 1e-6);
        }
    }

    #[test]
    fn selection_ring_faces_the_top_down_camera() {
        let mesh = build_selection_ring_mesh();
        let positions = match mesh.attribute(Mesh::ATTRIBUTE_POSITION) {
            Some(VertexAttributeValues::Float32x3(values)) => values.clone(),
            other => panic!("unexpected position attribute: {other:?}"),
        };
        let indices = match mesh.indices() {
            Some(Indices::U32(values)) => values.clone(),
            other => panic!("unexpected indices: {other:?}"),
        };

        let [a, b, c] = [indices[0], indices[1], indices[2]];
        let p0 = Vec3::from_array(positions[a as usize]);
        let p1 = Vec3::from_array(positions[b as usize]);
        let p2 = Vec3::from_array(positions[c as usize]);
        let normal = (p1 - p0).cross(p2 - p0);
        let world_normal = hex::flat_top_rotation() * normal;

        assert!(world_normal.y > 0.0, "ring must face up: {world_normal:?}");
    }
}
