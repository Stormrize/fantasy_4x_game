use crate::app::AppState;
use crate::game::game_logic_plugin::action::action_systems::action_router;
use crate::game::renderer::fog_memory::{ChunkSnapshot, FogMemory, update_fog_memory};
use crate::game::renderer::render_actions::{animate_smooth_move, render_move};
use crate::game::renderer::{
    background::{StarBackgroundMaterial, spawn_star_background, sync_star_background},
    boss_renderer::{SpawnedBossesMeshes, despawn_bosses_meshes, spawn_bosses_meshes},
    buildings_renderer::{
        SpawnedBuildingsMeshes, despawn_buildings_meshes, spawn_buildings_meshes,
    },
    chunk_renderer::stream_chunks,
    fog_renderer::{FogMaterial, spawn_fog_cloud, update_fog_cloud_texture},
    resource_renderer::{SpawnedResourceMeshes, despawn_resource_meshes, spawn_resource_meshes},
    selection_renderer::{
        SelectionHighlightState, SelectionMaterial, build_selection_render_assets,
        render_selection_highlights,
    },
    terrain_renderer::{SpawnedTerrainMeshes, despawn_terrain_meshes, spawn_terrain_meshes},
    units_renderer::{SpawnedUnitsMeshes, despawn_units_meshes, sync_unit_visuals},
};
use crate::utils_debug::regenerate_world::{RegenerateWorldEvent, handle_input};
use crate::world::game_configs::RenderConfig;
use crate::world::game_resources::fog_map::FogMap;
use bevy::platform::collections::HashMap;
use bevy::prelude::{
    App, Assets, ClearColor, Color, Commands, DetectChanges, IVec2, Image, IntoScheduleConfigs,
    MaterialPlugin, Mesh, MessageReader, OnEnter, Plugin, Res, ResMut, Resource, Update, in_state,
};
use bevy::sprite_render::Material2dPlugin;

pub mod background;
pub mod boss_renderer;
pub mod buildings_renderer;
pub mod camera_math;
pub mod chunk_renderer;
pub mod fog_memory;
mod fog_renderer;
mod render_actions;
pub mod resource_renderer;
pub mod selection_renderer;
pub mod terrain_renderer;
mod units_renderer;

#[derive(Resource, Default)]
pub struct Rendered {
    pub terrain: HashMap<IVec2, SpawnedTerrainMeshes>,
    pub resources: HashMap<IVec2, SpawnedResourceMeshes>,
    pub buildings: HashMap<IVec2, SpawnedBuildingsMeshes>,
    pub bosses: HashMap<IVec2, SpawnedBossesMeshes>,
    pub units: HashMap<IVec2, SpawnedUnitsMeshes>,
    /// What each loaded chunk currently renders. Used to rebuild only changed
    /// layers instead of every loaded chunk.
    pub snapshots: HashMap<IVec2, ChunkSnapshot>,
}

pub struct MapRenderPlugin;

impl Plugin for MapRenderPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(MaterialPlugin::<FogMaterial>::default())
            .add_plugins(MaterialPlugin::<SelectionMaterial>::default())
            .add_plugins(Material2dPlugin::<StarBackgroundMaterial>::default())
            .init_resource::<FogMemory>()
            .add_message::<RegenerateWorldEvent>()
            .add_systems(
                OnEnter(AppState::InGameRenderer),
                (insert_assets, spawn_star_background),
            )
            .add_systems(
                Update,
                update_fog_memory
                    .after(action_router)
                    .run_if(in_state(AppState::InGameRenderer)),
            )
            .add_systems(
                Update,
                update_fog_cloud_texture
                    .after(update_fog_memory)
                    .run_if(in_state(AppState::InGameRenderer)),
            )
            .add_systems(
                Update,
                (
                    handle_input,
                    despawn,
                    stream_chunks,
                    render_move,
                    sync_unit_visuals,
                    animate_smooth_move,
                    sync_star_background,
                    render_selection_highlights,
                )
                    .chain()
                    .after(update_fog_memory)
                    .run_if(in_state(AppState::InGameRenderer)),
            )
            .add_systems(
                Update,
                refresh_visible_chunks
                    .after(stream_chunks)
                    .after(update_fog_memory)
                    .run_if(in_state(AppState::InGameRenderer)),
            );
    }
}

fn insert_assets(
    mut commands: Commands,
    config: Res<RenderConfig>,
    fog_map: Res<FogMap>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut fog_materials: ResMut<Assets<FogMaterial>>,
    mut selection_materials: ResMut<Assets<SelectionMaterial>>,
    mut images: ResMut<Assets<Image>>,
) {
    // rendered
    commands.insert_resource(Rendered::default());
    commands.insert_resource(FogMemory::default());
    commands.insert_resource(build_selection_render_assets(
        &config,
        &mut selection_materials,
        &mut meshes,
    ));
    commands.insert_resource(SelectionHighlightState::default());
    let cloud = spawn_fog_cloud(
        &mut commands,
        &mut meshes,
        &mut fog_materials,
        &mut images,
        &fog_map,
        &config,
    );
    commands.insert_resource(cloud);
    // visual note переделается
    commands.insert_resource(ClearColor(Color::BLACK))
}

fn despawn(
    mut commands: Commands,
    mut rendered: ResMut<Rendered>,
    mut memory: ResMut<FogMemory>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut events: MessageReader<RegenerateWorldEvent>,
) {
    if events.read().count() == 0 {
        return;
    }

    for (_, terrain_meshes) in &mut rendered.terrain.drain() {
        despawn_terrain_meshes(&mut commands, &mut meshes, terrain_meshes);
    }
    for (_, resource_meshes) in &mut rendered.resources.drain() {
        despawn_resource_meshes(&mut commands, &mut meshes, resource_meshes);
    }
    for (_, buildings) in &mut rendered.buildings.drain() {
        despawn_buildings_meshes(&mut commands, buildings);
    }
    for (_, bosses) in &mut rendered.bosses.drain() {
        despawn_bosses_meshes(&mut commands, bosses);
    }
    for (_, units_meshes) in &mut rendered.units.drain() {
        despawn_units_meshes(&mut commands, units_meshes);
    }
    rendered.snapshots.clear();
    memory.clear();
}

/// Rebuilds only the chunk layers whose visible content actually changed.
///
/// `FogMemory` already resolves "live now vs. last seen", so a layer only needs
/// a rebuild when the resolved per-tile value differs from what is currently
/// rendered. Static layers are independent from each other: a unit move no
/// longer re-renders the whole chunk.
fn refresh_visible_chunks(
    mut commands: Commands,
    mut rendered: ResMut<Rendered>,
    config: Res<RenderConfig>,
    memory: Res<FogMemory>,
    mut meshes: ResMut<Assets<Mesh>>,
) {
    if !memory.is_changed() {
        return;
    }

    let coords: Vec<IVec2> = rendered.snapshots.keys().copied().collect();

    for coord in coords {
        let Some(old) = rendered.snapshots.get(&coord) else {
            continue;
        };
        let new = ChunkSnapshot::capture(&config, &memory, coord);

        let terrain_changed = new.terrain_differs(old);
        let resources_changed = new.resources_differ(old);
        let buildings_changed = new.buildings_differ(old);
        let bosses_changed = new.bosses_differ(old);

        if terrain_changed {
            if let Some(old) = rendered.terrain.remove(&coord) {
                despawn_terrain_meshes(&mut commands, &mut meshes, old);
            }
            let spawned = spawn_terrain_meshes(&mut commands, &config, &mut meshes, coord, &memory);
            rendered.terrain.insert(coord, spawned);
        }

        if resources_changed {
            if let Some(old) = rendered.resources.remove(&coord) {
                despawn_resource_meshes(&mut commands, &mut meshes, old);
            }
            let spawned =
                spawn_resource_meshes(&mut commands, &config, &mut meshes, coord, &memory);
            rendered.resources.insert(coord, spawned);
        }

        if buildings_changed {
            if let Some(old) = rendered.buildings.remove(&coord) {
                despawn_buildings_meshes(&mut commands, old);
            }
            let spawned = spawn_buildings_meshes(&mut commands, &config, coord, &memory);
            rendered.buildings.insert(coord, spawned);
        }

        if bosses_changed {
            if let Some(old) = rendered.bosses.remove(&coord) {
                despawn_bosses_meshes(&mut commands, old);
            }
            let spawned = spawn_bosses_meshes(&mut commands, &config, coord, &memory);
            rendered.bosses.insert(coord, spawned);
        }

        rendered.snapshots.insert(coord, new);
    }
}
