use bevy::prelude::{MessageWriter, Query, Res};

use crate::game::game_logic_plugin::action::rules::move_rules::MovementCostGrid;
use crate::game::game_logic_plugin::selection::highlight_rules::{
    control_radius_tiles, costs_with_walls, reachable_tiles,
};
use crate::world::components::{AlreadySelectedTile, Id, TileLayer};
use crate::world::events::render_selection_messages::{
    RenderBoss, RenderBuilding, RenderFog, RenderMessages, RenderResource, RenderSelectionClear,
    RenderTerrain, RenderUnit,
};
use crate::world::game_configs::GameLogicConfig;
use crate::world::game_resources::WorldMaps;
use crate::world::game_resources::data::building::{BuildingLevel, BuildingType, Levels};
use crate::world::game_resources::data::unit::MovementPoints;
use crate::world::grid::tile;
use crate::world::turn_manager::TurnManager;

#[allow(clippy::too_many_arguments)]
pub fn manage_selected_entity(
    selected_entity: Res<AlreadySelectedTile>,
    world_maps: WorldMaps,
    config: Res<GameLogicConfig>,
    turn_manager: Res<TurnManager>,
    cost_grid: Res<MovementCostGrid>,
    units_q: Query<(&Id, &MovementPoints)>,
    buildings_q: Query<(&Id, &BuildingType, &BuildingLevel, &Levels)>,
    mut render_messages: RenderMessages,
    mut clear_highlight: MessageWriter<RenderSelectionClear>,
) {
    let (Some(pos), Some(layer)) = (selected_entity.pos, selected_entity.layer) else {
        clear_highlight.write(RenderSelectionClear);
        return;
    };

    match layer {
        TileLayer::Fog => {
            render_messages.fog.write(RenderFog { pos });
        }
        TileLayer::Unit => {
            let mut tiles = Vec::new();
            if let Some((row, col)) = tile(pos, world_maps.terrain.size)
                && let Some(entity) = world_maps.units.get(row, col)
                && let Ok((unit_id, points)) = units_q.get(entity)
                && *unit_id == config.player.id
                && turn_manager
                    .current_player
                    .is_some_and(|current| current.id == *unit_id)
            {
                let walls = wall_indices(&world_maps, &buildings_q);
                let costs = costs_with_walls(&cost_grid, &walls);
                tiles = reachable_tiles(
                    &costs,
                    cost_grid.size,
                    &world_maps.units,
                    &world_maps.fog,
                    pos,
                    points.0,
                );
                for gate in own_gate_tiles(&world_maps, &buildings_q, *unit_id, pos) {
                    if !tiles.contains(&gate) {
                        tiles.push(gate);
                    }
                }
            }
            if tiles.is_empty() {
                tiles.push(pos);
            }
            render_messages.unit.write(RenderUnit { pos, tiles });
        }
        TileLayer::Building => {
            let mut tiles = Vec::new();
            if let Some((row, col)) = tile(pos, world_maps.terrain.size)
                && let Some(entity) = world_maps.buildings.get(row, col)
                && let Ok((_, _, level, levels)) = buildings_q.get(entity)
            {
                let radius = levels.stats(*level).control_radius();
                tiles = control_radius_tiles(pos, radius, &world_maps.terrain, &world_maps.fog);
            }
            if tiles.is_empty() {
                tiles.push(pos);
            }
            render_messages
                .building
                .write(RenderBuilding { pos, tiles });
        }
        TileLayer::Boss => {
            render_messages.boss.write(RenderBoss { pos });
        }
        TileLayer::Resource => {
            render_messages.resource.write(RenderResource { pos });
        }
        TileLayer::Terrain => {
            render_messages.terrain.write(RenderTerrain { pos });
        }
    }
}

fn wall_indices(
    world_maps: &WorldMaps,
    buildings_q: &Query<(&Id, &BuildingType, &BuildingLevel, &Levels)>,
) -> Vec<usize> {
    world_maps
        .buildings
        .map
        .iter()
        .enumerate()
        .filter_map(|(index, slot)| {
            let entity = (*slot)?;
            let (_, building_type, _, _) = buildings_q.get(entity).ok()?;
            building_type.is_wall().then_some(index)
        })
        .collect()
}

/// Own teleport gates reachable instantly from the unit's current gate.
fn own_gate_tiles(
    world_maps: &WorldMaps,
    buildings_q: &Query<(&Id, &BuildingType, &BuildingLevel, &Levels)>,
    unit_owner: Id,
    start: bevy::math::IVec2,
) -> Vec<bevy::math::IVec2> {
    let Some((row, col)) = tile(start, world_maps.buildings.size) else {
        return Vec::new();
    };
    let Some(start_entity) = world_maps.buildings.get(row, col) else {
        return Vec::new();
    };
    let Ok((start_owner, start_type, _, _)) = buildings_q.get(start_entity) else {
        return Vec::new();
    };
    if *start_owner != unit_owner || !start_type.is_teleport_gate() {
        return Vec::new();
    }

    let size = world_maps.buildings.size;
    let mut tiles = Vec::new();
    for (index, slot) in world_maps.buildings.map.iter().enumerate() {
        let Some(entity) = *slot else {
            continue;
        };
        let Ok((owner, building_type, _, _)) = buildings_q.get(entity) else {
            continue;
        };
        if *owner != unit_owner || !building_type.is_teleport_gate() {
            continue;
        }
        let gate = bevy::math::IVec2::new((index / size) as i32, (index % size) as i32);
        if gate == start || world_maps.units.is_some(gate.x as usize, gate.y as usize) {
            continue;
        }
        tiles.push(gate);
    }
    tiles
}
