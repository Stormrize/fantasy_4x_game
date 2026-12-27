use rand::{RngExt, SeedableRng, seq::SliceRandom};
use rand_chacha::ChaCha8Rng;

use crate::{
    generation::{
        boss_generation::generate_bosses::BossMapNoBevy,
        races_generation::generate_cities::BuildingMapNoBevy,
    },
    world::{
        game_configs::GenerationConfig,
        game_resources::{
            data::{
                biome::BiomeType,
                resource::{CommonKind, CommonResource},
            },
            resource_map::ResourceMap,
            terrain_map::TerrainMap,
        },
        hex,
    },
};
use bevy::math::IVec2;

pub struct ResourceWindow;

impl ResourceWindow {
    pub const COMMON: usize = 5;
    /// Resources never spawn within this hex radius (inclusive) of a boss.
    pub const BOSS_CLEARANCE: u16 = 2;
}

impl ResourceMap {
    pub fn new_empty(size: usize) -> Self {
        Self {
            map: vec![None; size * size],
            size,
        }
    }

    pub fn populate_common(
        &mut self,
        config: &GenerationConfig,
        terrain: &TerrainMap,
        buildings: &BuildingMapNoBevy,
        bosses: &BossMapNoBevy,
    ) {
        let mut rng = ChaCha8Rng::seed_from_u64(config.seed as u64);
        generate_common(
            &mut self.map,
            terrain,
            buildings,
            bosses,
            self.size,
            &mut rng,
        );
    }

    pub fn new(
        config: &GenerationConfig,
        terrain: &TerrainMap,
        buildings: &BuildingMapNoBevy,
        bosses: &BossMapNoBevy,
    ) -> Self {
        let mut resources = Self::new_empty(config.terrain_size);
        resources.populate_common(config, terrain, buildings, bosses);
        resources
    }
}

// Common: food / gold / science per biome

fn generate_common(
    map: &mut [Option<CommonResource>],
    terrain: &TerrainMap,
    buildings: &BuildingMapNoBevy,
    bosses: &BossMapNoBevy,
    size: usize,
    rng: &mut ChaCha8Rng,
) {
    let boss_positions = boss_positions(bosses, size);
    let mut windows: [Vec<(usize, usize)>; CommonKind::ALL.len()] = Default::default();

    for row in 0..size {
        for col in 0..size {
            let Some(kind) = common_kind_for_biome(terrain.get_biome_type(row, col)) else {
                continue;
            };

            let window = &mut windows[kind.index()];
            window.push((row, col));

            if window.len() == ResourceWindow::COMMON {
                place_common(map, terrain, buildings, &boss_positions, size, window, rng);
                window.clear();
            }
        }
    }
}

fn boss_positions(bosses: &BossMapNoBevy, size: usize) -> Vec<IVec2> {
    bosses
        .bosses
        .iter()
        .enumerate()
        .filter_map(|(index, boss)| {
            boss.as_ref()
                .map(|_| IVec2::new((index / size) as i32, (index % size) as i32))
        })
        .collect()
}

fn near_boss(row: usize, col: usize, boss_positions: &[IVec2]) -> bool {
    let pos = IVec2::new(row as i32, col as i32);
    boss_positions
        .iter()
        .any(|&boss| hex::distance(pos, boss) <= ResourceWindow::BOSS_CLEARANCE)
}

fn common_kind_for_biome(biome: Option<BiomeType>) -> Option<CommonKind> {
    match biome {
        Some(BiomeType::SmallBiome) => Some(CommonKind::Food),
        Some(BiomeType::MediumBiome) => Some(CommonKind::Gold),
        Some(BiomeType::LargeBiome) => Some(CommonKind::Science),
        _ => None,
    }
}

fn place_common(
    map: &mut [Option<CommonResource>],
    terrain: &TerrainMap,
    buildings: &BuildingMapNoBevy,
    boss_positions: &[IVec2],
    size: usize,
    window: &mut [(usize, usize)],
    rng: &mut ChaCha8Rng,
) {
    window.shuffle(rng);

    let Some((row, col)) = window.iter().copied().find(|&(row, col)| {
        map[row * size + col].is_none()
            && !buildings.is_some(row, col)
            && !near_boss(row, col, boss_positions)
    }) else {
        return;
    };

    let Some(biome) = terrain.get_biome(row, col) else {
        return;
    };

    let Some(kind) = common_kind_for_biome(Some(biome.biome_type)) else {
        return;
    };

    let (min, max) = kind.amount_range();
    let amount = rng.random_range(min..=max);

    map[row * size + col] = Some(CommonResource {
        kind,
        amount,
        owner_id: Some(biome.id),
        owner_race: biome.owner_race.clone(),
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::generation::boss_generation::generate_bosses::Boss as GeneratedBoss;
    use crate::world::components::{Id, MapShape, PlayerRace};
    use crate::world::game_resources::data::biome::Biome;
    use crate::world::game_resources::data::boss::BossType;
    use smol_str::SmolStr;

    fn generation_config(size: usize) -> GenerationConfig {
        GenerationConfig {
            seed: 42,
            terrain_size: size,
            players: Vec::new(),
            water_threshold: 100,
            global_octaves: 1,
            global_frequency: 1.0,
            global_persistence: 0.5,
            global_lacunarity: 2.0,
            global_detail_frequency: 1.0,
            global_detail_weight: 0.1,
            local_octaves: 1,
            local_frequency: 1.0,
            local_persistence: 0.5,
            local_lacunarity: 2.0,
            local_small_threshold: 100,
            local_middle_threshold: 150,
            local_seed_offset: 1.0,
            noise_scale: 1.0,
            noise_strength: 1.0,
            terrain_shape: MapShape::Jagged,
        }
    }

    fn all_land(size: usize, race: &PlayerRace) -> TerrainMap {
        TerrainMap {
            map: vec![
                Some(Biome {
                    biome_type: BiomeType::SmallBiome,
                    id: Id(0),
                    owner_race: race.clone(),
                });
                size * size
            ],
            size,
        }
    }

    fn empty_buildings(size: usize) -> BuildingMapNoBevy {
        BuildingMapNoBevy {
            buildings: vec![None; size * size],
            size,
        }
    }

    fn boss_map(size: usize, positions: &[(usize, usize)], race: &PlayerRace) -> BossMapNoBevy {
        let mut bosses = vec![None; size * size];
        for &(row, col) in positions {
            bosses[row * size + col] = Some(GeneratedBoss {
                id: Id(0),
                player_race: race.clone(),
                boss_type: BossType::Attacker,
            });
        }
        BossMapNoBevy { bosses, size }
    }

    #[test]
    fn occupied_tiles_are_not_overwritten_by_random_resources() {
        let size = 5;
        let race = PlayerRace::new(SmolStr::from("fire_mages"));
        let mut terrain = TerrainMap {
            map: vec![None; size * size],
            size,
        };
        // Exactly one window of five small-biome cells.
        for col in 0..5 {
            terrain.map[col] = Some(Biome {
                biome_type: BiomeType::SmallBiome,
                id: Id(0),
                owner_race: race.clone(),
            });
        }
        let mut resources = ResourceMap::new_empty(size);
        for col in 0..5 {
            resources.set(
                0,
                col,
                Some(CommonResource {
                    kind: CommonKind::Food,
                    amount: 99,
                    owner_id: Some(Id(0)),
                    owner_race: race.clone(),
                }),
            );
        }
        let config = generation_config(size);
        let buildings = empty_buildings(size);
        let bosses = BossMapNoBevy {
            bosses: vec![None; size * size],
            size,
        };

        resources.populate_common(&config, &terrain, &buildings, &bosses);

        for col in 0..5 {
            assert_eq!(
                resources.get(0, col).map(|r| r.amount),
                Some(99),
                "occupied tile {col} must keep its resource"
            );
        }
    }

    #[test]
    fn resources_never_spawn_within_boss_clearance() {
        let size = 24;
        let race = PlayerRace::new(SmolStr::from("fire_mages"));
        let terrain = all_land(size, &race);
        let buildings = empty_buildings(size);
        let boss_positions = [(12, 12), (5, 18)];
        let bosses = boss_map(size, &boss_positions, &race);
        let config = generation_config(size);

        let resources = ResourceMap::new(&config, &terrain, &buildings, &bosses);

        let mut resource_count = 0;
        for (index, slot) in resources.map.iter().enumerate() {
            let Some(_resource) = slot else {
                continue;
            };
            resource_count += 1;
            let row = index / size;
            let col = index % size;
            assert!(!buildings.is_some(row, col));

            let pos = IVec2::new(row as i32, col as i32);
            for &(boss_row, boss_col) in &boss_positions {
                let distance = hex::distance(pos, IVec2::new(boss_row as i32, boss_col as i32));
                assert!(
                    distance > ResourceWindow::BOSS_CLEARANCE,
                    "resource at ({row}, {col}) is {distance} tiles from boss ({boss_row}, {boss_col})"
                );
            }
        }
        assert!(resource_count > 0, "common resources must still spawn");
    }

    #[test]
    fn no_bosses_place_resources_across_the_map() {
        let size = 24;
        let race = PlayerRace::new(SmolStr::from("fire_mages"));
        let terrain = all_land(size, &race);
        let buildings = empty_buildings(size);
        let bosses = BossMapNoBevy {
            bosses: vec![None; size * size],
            size,
        };
        let config = generation_config(size);

        let resources = ResourceMap::new(&config, &terrain, &buildings, &bosses);
        assert!(resources.map.iter().any(Option::is_some));
    }
}
