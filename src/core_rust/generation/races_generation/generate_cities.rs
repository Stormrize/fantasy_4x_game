use crate::core_rust::generation::races_generation::capitals_generation::CapitalsPos;
use crate::world::components::{Id, PlayerRace};
use crate::world::game_resources::data::building::BuildingType;
use crate::world::{
    game_configs::GenerationConfig,
    game_resources::{data::biome::BiomeType, terrain_map::TerrainMap},
    hex,
};
use serde::Deserialize;

#[derive(Deserialize, Debug, Clone)]
pub struct Building {
    pub id: Id,
    pub player_race: PlayerRace,
    pub building_type: BuildingType,
}

#[derive(Deserialize, Debug)]
pub struct BuildingMapNoBevy {
    pub buildings: Vec<Option<Building>>,
    pub size: usize,
}

impl BuildingMapNoBevy {
    pub fn new(
        config: &GenerationConfig,
        player_terrain_data: &CapitalsPos,
        terrain: &TerrainMap,
    ) -> BuildingMapNoBevy {
        let terrain_size = config.terrain_size;
        let players_positions = &player_terrain_data.data;
        let mut cities: Vec<Option<Building>> = vec![None; terrain_size * terrain_size];
        let mut blocked = vec![false; terrain_size * terrain_size];

        for ((id, player_race), coord) in players_positions {
            let x = coord.0;
            let y = coord.1;
            cities[x * terrain_size + y] = Some(Building {
                id: *id,
                player_race: player_race.clone(),
                building_type: BuildingType::Capital,
            });
            block_hex_area(&mut blocked, x, y, 5, terrain_size);
        }

        let mut counter = Id::BARBARIAN_RANGE.start;
        for x in 3..terrain_size - 2 {
            for y in 3..terrain_size - 2 {
                let biome = terrain.get_biome(x, y);

                if biome.biome_type != BiomeType::SmallBiome {
                    continue;
                }

                let index = x * terrain_size + y;

                if blocked[index] {
                    continue;
                }

                cities[index] = Some(Building {
                    id: Id(counter as u16),
                    player_race: biome.owner_race.clone(),
                    building_type: BuildingType::BarbarianCity,
                });
                block_hex_area(&mut blocked, x, y, 7, terrain_size);
                counter += 1;
            }
        }
        Self {
            buildings: cities,
            size: terrain_size,
        }
    }

    #[inline]
    pub fn is_some(&self, row: usize, col: usize) -> bool {
        debug_assert!(row < self.size);
        debug_assert!(col < self.size);

        self.buildings[row * self.size + col].is_some()
    }
}

/// Marks every tile within `radius` hex steps of `(row, col)` as blocked.
fn block_hex_area(blocked: &mut [bool], row: usize, col: usize, radius: i32, size: usize) {
    for (r, c) in hex::within_radius(row as i32, col as i32, radius) {
        if r < 0 || c < 0 || r as usize >= size || c as usize >= size {
            continue;
        }
        blocked[r as usize * size + c as usize] = true;
    }
}
