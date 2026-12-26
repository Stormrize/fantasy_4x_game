use bevy::math::IVec2;

use crate::game::game_logic_plugin::action::rules::move_rules::MovementCostGrid;
use crate::game::game_logic_plugin::action::rules::movement::{UNREACHABLE, movement_field};
use crate::world::game_resources::fog_map::FogMap;
use crate::world::game_resources::terrain_map::TerrainMap;
use crate::world::game_resources::unit_map::UnitsMap;
use crate::world::hex;

/// Copy of the movement cost grid where wall tiles are impassable. Walls block
/// passage through the tile in `move_entity`, so reachability must know about
/// them as well.
pub fn costs_with_walls(cost_grid: &MovementCostGrid, wall_indices: &[usize]) -> Vec<u8> {
    let mut costs = cost_grid.grid.clone();
    for &index in wall_indices {
        if let Some(cost) = costs.get_mut(index) {
            *cost = 0;
        }
    }
    costs
}

/// Tiles a unit can move to during the current turn, using the same movement
/// rules as `move_entity`: movement points, biome costs, explored fog, wall
/// blocking and occupied destination tiles. The starting tile is excluded.
pub fn reachable_tiles(
    costs: &[u8],
    size: usize,
    units_map: &UnitsMap,
    fog_map: &FogMap,
    start: IVec2,
    movement_points: u16,
) -> Vec<IVec2> {
    if start.x < 0
        || start.y < 0
        || start.x as usize >= size
        || start.y as usize >= size
        || costs.len() < size * size
    {
        return Vec::new();
    }

    let start_xy = (start.x as usize, start.y as usize);
    let field = movement_field(costs, size, start_xy, movement_points);
    let mut tiles = Vec::new();

    for row in 0..size {
        for col in 0..size {
            if (row, col) == start_xy {
                continue;
            }
            let cost = field[row * size + col];
            if cost == UNREACHABLE || cost > movement_points {
                continue;
            }
            if units_map.is_some(row, col) {
                continue;
            }
            if !fog_map.is_general_visible_player(row, col) {
                continue;
            }
            tiles.push(IVec2::new(row as i32, col as i32));
        }
    }

    tiles
}

/// Tiles inside a building's control radius that the player can actually see
/// as islands: explored, in bounds, and not void/`Ground`.
pub fn control_radius_tiles(
    center: IVec2,
    radius: u16,
    terrain: &TerrainMap,
    fog_map: &FogMap,
) -> Vec<IVec2> {
    let size = terrain.size;
    let radius = radius as i32;
    let mut tiles = Vec::new();

    for (row, col) in hex::within_radius(center.x, center.y, radius) {
        if row < 0 || col < 0 || row as usize >= size || col as usize >= size {
            continue;
        }
        let (row, col) = (row as usize, col as usize);
        if !fog_map.is_general_visible_player(row, col) {
            continue;
        }
        let Some(biome) = terrain.get_biome_type(row, col) else {
            continue;
        };
        if biome.terrain_entry().is_none() {
            continue;
        }
        tiles.push(IVec2::new(row as i32, col as i32));
    }

    tiles
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::components::{Id, PlayerRace};
    use crate::world::game_resources::data::biome::{Biome, BiomeType};
    use crate::world::game_resources::fog_map::Fog;
    use bevy::prelude::Entity;

    fn fog_map(size: usize, visible: &[(usize, usize)]) -> FogMap {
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

    fn all_visible_fog(size: usize) -> FogMap {
        FogMap {
            map: vec![Fog::new(true, Vec::new(), true, Vec::new()); size * size],
            size,
            debug_full_visibility: false,
        }
    }

    fn terrain_map(size: usize, biome: Option<BiomeType>) -> TerrainMap {
        TerrainMap {
            map: vec![
                biome.map(|biome_type| Biome {
                    biome_type,
                    id: Id(0),
                    owner_race: PlayerRace::default(),
                });
                size * size
            ],
            size,
        }
    }

    fn empty_units(size: usize) -> UnitsMap {
        UnitsMap {
            map: vec![None; size * size],
            size,
        }
    }

    #[test]
    fn costs_with_walls_blocks_only_wall_tiles() {
        let cost_grid = MovementCostGrid {
            grid: vec![1, 2, 3, 1],
            size: 2,
        };
        let costs = costs_with_walls(&cost_grid, &[1]);
        assert_eq!(costs, vec![1, 0, 3, 1]);
    }

    #[test]
    fn reachable_tiles_respect_budget_occupancy_and_fog() {
        let size = 5;
        let costs = vec![1u8; size * size];
        let mut fog = all_visible_fog(size);
        let mut units = empty_units(size);

        let start = IVec2::new(2, 2);
        let reachable = reachable_tiles(&costs, size, &units, &fog, start, 1);

        assert_eq!(reachable.len(), 6, "six hex neighbors are reachable");
        assert!(!reachable.contains(&start), "start tile is excluded");

        // Occupy one neighbor and hide another from the fog.
        units.set(2, 3, Some(Entity::from_bits(1)));
        fog.map[size + 2].general_visible_player = false;

        let reachable = reachable_tiles(&costs, size, &units, &fog, start, 1);
        assert_eq!(reachable.len(), 4);
        assert!(!reachable.contains(&IVec2::new(2, 3)));
        assert!(!reachable.contains(&IVec2::new(1, 2)));
    }

    #[test]
    fn reachable_tiles_are_limited_by_movement_points() {
        let size = 7;
        let costs = vec![1u8; size * size];
        let fog = all_visible_fog(size);
        let units = empty_units(size);
        let start = IVec2::new(3, 3);

        let one_step = reachable_tiles(&costs, size, &units, &fog, start, 1);
        let two_steps = reachable_tiles(&costs, size, &units, &fog, start, 2);

        assert_eq!(one_step.len(), 6);
        assert!(two_steps.len() > one_step.len());
    }

    #[test]
    fn control_radius_filters_void_and_unexplored_tiles() {
        let size = 5;
        let center = IVec2::new(2, 2);
        let fog = fog_map(
            size,
            &(0..size)
                .flat_map(|row| (0..size).map(move |col| (row, col)))
                .collect::<Vec<_>>(),
        );
        let terrain = terrain_map(size, Some(BiomeType::SmallBiome));

        let tiles = control_radius_tiles(center, 1, &terrain, &fog);
        assert_eq!(tiles.len(), 7, "center plus six neighbors");
        assert!(tiles.contains(&center));

        let mut terrain_with_void = terrain_map(size, Some(BiomeType::SmallBiome));
        terrain_with_void.map[2 * size + 3] = None;
        terrain_with_void.map[3 * size + 2] = Some(Biome {
            biome_type: BiomeType::Ground,
            id: Id(0),
            owner_race: PlayerRace::default(),
        });
        let hidden = size + 2;
        let mut fog_with_hidden = fog;
        fog_with_hidden.map[hidden].general_visible_player = false;

        let tiles = control_radius_tiles(center, 1, &terrain_with_void, &fog_with_hidden);
        assert!(!tiles.contains(&IVec2::new(2, 3)), "void tile");
        assert!(!tiles.contains(&IVec2::new(3, 2)), "ground tile");
        assert!(!tiles.contains(&IVec2::new(1, 2)), "unexplored tile");
    }
}
