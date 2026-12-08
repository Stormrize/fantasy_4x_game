use crate::core_rust::generation::races_generation::capitals_generation::CapitalsPos;
use crate::world::components::{Id, PlayerRace};
use crate::world::game_configs::GenerationConfig;
use crate::world::game_resources::data::unit::UnitType;
use serde::Deserialize;

#[derive(Deserialize, Debug, Clone)]
pub struct Unit {
    pub id: Id,
    pub player_race: PlayerRace,
    pub unit_type: UnitType,
}

#[derive(Deserialize, Debug)]
pub struct UnitsMapNoBevy {
    pub units: Vec<Option<Unit>>,
    pub size: usize,
}

impl UnitsMapNoBevy {
    #[cfg(false)]
    pub fn new(
        config: &GenerationConfig,
        capital_coord: &CapitalsPos,
        terrain: &TerrainMap,
    ) -> Self {
        let terrain_size = config.terrain_size;
        let mut data: Vec<Option<Unit>> = vec![None; terrain_size * terrain_size];
        let map = &capital_coord.data;
        let mut rng = ChaCha8Rng::seed_from_u64(config.seed as u64);
        let mut wished_positons: [(i32, i32); 8] = [
            (-1, 0),
            (1, 0),
            (0, -1),
            (0, 1),
            (-1, -1),
            (1, -1),
            (-1, -1),
            (1, 1),
        ];

        for ((id, player_race), coord) in map {
            let mut helpers_spawned: u8 = 0;
            wished_positons.shuffle(&mut rng);
            for position in wished_positons {
                let x = (coord.0 as i32 + position.0) as usize;
                let y = (coord.1 as i32 + position.1) as usize;

                if !matches!(terrain.get_biome_type(x, y), Some(BiomeType::SmallBiome)) {
                    continue;
                }

                let index = x * terrain_size + y;
                data[index] = Some(Unit {
                    id: *id,
                    player_race: player_race.clone(),
                    unit_type: UnitType::Helper,
                });

                helpers_spawned += 1;
                if helpers_spawned == 2 {
                    break;
                }
            }
            if helpers_spawned < 2 {
                println!("fix me helpers not enough");
            }
        }

        Self {
            units: data,
            size: terrain_size,
        }
    }

    pub fn new(config: &GenerationConfig, capital_coord: &CapitalsPos) -> Self {
        let terrain_size = config.terrain_size;
        let mut data: Vec<Option<Unit>> = vec![None; terrain_size * terrain_size];
        let map = &capital_coord.data;

        for ((id, player_race), coord) in map {
            let x = coord.0 as i32 as usize;
            let y = coord.1 as i32 as usize;

            let index = x * terrain_size + y;

            data[index] = Some(Unit {
                id: *id,
                player_race: player_race.clone(),
                unit_type: UnitType::Helper,
            });
        }
        Self {
            units: data,
            size: terrain_size,
        }
    }
}
