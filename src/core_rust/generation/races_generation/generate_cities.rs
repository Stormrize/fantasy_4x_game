use crate::core_rust::generation::races_generation::capitals_generation::CapitalsPos;
use crate::world::components::{Id, PlayerRace};
use crate::world::game_resources::data::building::BuildingType;
use crate::world::{game_configs::GenerationConfig, game_resources::terrain_map::TerrainMap};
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
        _terrain: &TerrainMap,
    ) -> BuildingMapNoBevy {
        let terrain_size = config.terrain_size;
        let players_positions = &player_terrain_data.data;
        let mut cities: Vec<Option<Building>> = vec![None; terrain_size * terrain_size];

        for ((id, player_race), coord) in players_positions {
            let x = coord.0;
            let y = coord.1;
            // Barbarian players use `Id::BARBARIAN_RANGE`, so their capital is
            // a barbarian city instead of a regular player capital.
            let building_type = if id.0 >= Id::BARBARIAN_RANGE.start as u16 {
                BuildingType::BarbarianCity
            } else {
                BuildingType::Capital
            };

            cities[x * terrain_size + y] = Some(Building {
                id: *id,
                player_race: player_race.clone(),
                building_type,
            });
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
