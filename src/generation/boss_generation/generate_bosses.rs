use bevy::math::IVec2;
use rand::{RngExt, SeedableRng, seq::SliceRandom};
use rand_chacha::ChaCha8Rng;
use serde::Deserialize;

use crate::generation::races_generation::generate_cities::BuildingMapNoBevy;
use crate::world::components::{Id, PlayerRace};
use crate::world::game_configs::GenerationConfig;
use crate::world::game_resources::data::boss::BossType;
use crate::world::game_resources::terrain_map::TerrainMap;
use crate::world::hex;

/// Placement rules for mini-bosses.
pub struct BossPlacement;

impl BossPlacement {
    /// Preferred distance from every building, with a smaller fallback when
    /// the preferred clearance leaves no room.
    pub const BUILDING_CLEARANCE: [u16; 2] = [3, 2];
    /// Bosses never spawn on the outermost ring of the map.
    pub const BORDER_MARGIN: usize = 1;
    /// Minimum hex distance between bosses of the same race.
    pub const MIN_SPACING: u16 = 3;

    /// Desired number of bosses per race, scaled by map size
    /// (see `design/building_tree.md`: boss count depends on map size).
    pub fn desired_per_race(terrain_size: usize) -> usize {
        match terrain_size {
            0..=16 => 1,
            17..=36 => 2,
            _ => 3,
        }
    }
}

/// A single generated boss, without ECS entities.
#[derive(Deserialize, Debug, Clone, PartialEq)]
pub struct Boss {
    pub id: Id,
    pub player_race: PlayerRace,
    pub boss_type: BossType,
}

#[derive(Deserialize, Debug)]
pub struct BossMapNoBevy {
    pub bosses: Vec<Option<Boss>>,
    pub size: usize,
}

impl BossMapNoBevy {
    pub fn new(
        config: &GenerationConfig,
        terrain: &TerrainMap,
        buildings: &BuildingMapNoBevy,
    ) -> Self {
        let size = config.terrain_size;
        let mut bosses: Vec<Option<Boss>> = vec![None; size * size];
        // Independent stream so boss placement does not shift resource/building RNG.
        let mut rng = ChaCha8Rng::seed_from_u64(config.seed as u64 ^ BOSS_SEED_SALT);

        if config.players.is_empty() {
            return Self { bosses, size };
        }

        let building_positions = building_positions(buildings, size);
        let desired = BossPlacement::desired_per_race(size);

        let mut per_player: Vec<(Id, PlayerRace, Vec<(usize, usize)>)> = config
            .players
            .iter()
            .map(|(id, race)| {
                let positions =
                    select_for_player(*id, terrain, &building_positions, size, desired, &mut rng);
                (*id, race.clone(), positions)
            })
            .collect();

        // Every race gets the same number of bosses: if one race has room for
        // fewer, every race is trimmed down to that minimum.
        let allowed = per_player
            .iter()
            .map(|(_, _, positions)| positions.len())
            .min()
            .unwrap_or(0)
            .min(desired);

        for (id, race, mut positions) in per_player.drain(..) {
            positions.truncate(allowed);
            for (row, col) in positions {
                let boss_type = BossType::ALL[rng.random_range(0..BossType::ALL.len())];
                bosses[row * size + col] = Some(Boss {
                    id,
                    player_race: race.clone(),
                    boss_type,
                });
            }
        }

        Self { bosses, size }
    }

    #[inline]
    pub fn is_some(&self, row: usize, col: usize) -> bool {
        debug_assert!(row < self.size);
        debug_assert!(col < self.size);
        self.bosses[row * self.size + col].is_some()
    }
}

const BOSS_SEED_SALT: u64 = 0xB055_5EED;

fn building_positions(buildings: &BuildingMapNoBevy, size: usize) -> Vec<(i32, i32)> {
    buildings
        .buildings
        .iter()
        .enumerate()
        .filter_map(|(index, building)| {
            building
                .as_ref()
                .map(|_| ((index / size) as i32, (index % size) as i32))
        })
        .collect()
}

fn select_for_player(
    id: Id,
    terrain: &TerrainMap,
    building_positions: &[(i32, i32)],
    size: usize,
    desired: usize,
    rng: &mut ChaCha8Rng,
) -> Vec<(usize, usize)> {
    let mut best = Vec::new();
    for &clearance in &BossPlacement::BUILDING_CLEARANCE {
        let candidates = candidates_for(id, terrain, building_positions, size, clearance);
        let picked = pick_spaced(candidates, desired, rng);
        // Keep the larger clearance unless the fallback actually fits more bosses.
        if picked.len() > best.len() {
            best = picked;
        }
        if best.len() >= desired {
            break;
        }
    }
    best
}

fn candidates_for(
    id: Id,
    terrain: &TerrainMap,
    building_positions: &[(i32, i32)],
    size: usize,
    clearance: u16,
) -> Vec<(usize, usize)> {
    let margin = BossPlacement::BORDER_MARGIN;
    let mut candidates = Vec::new();

    for row in margin..size.saturating_sub(margin) {
        for col in margin..size.saturating_sub(margin) {
            let Some(biome) = terrain.get_biome(row, col) else {
                continue;
            };
            if biome.id != id {
                continue;
            }
            let pos = IVec2::new(row as i32, col as i32);
            let far_from_buildings = building_positions
                .iter()
                .all(|&(r, c)| hex::distance(pos, IVec2::new(r, c)) >= clearance);
            if far_from_buildings {
                candidates.push((row, col));
            }
        }
    }

    candidates
}

fn pick_spaced(
    mut candidates: Vec<(usize, usize)>,
    limit: usize,
    rng: &mut ChaCha8Rng,
) -> Vec<(usize, usize)> {
    candidates.shuffle(rng);
    let mut chosen: Vec<(usize, usize)> = Vec::with_capacity(limit);

    for (row, col) in candidates {
        if chosen.len() >= limit {
            break;
        }
        let pos = IVec2::new(row as i32, col as i32);
        let far_enough = chosen.iter().all(|&(r, c)| {
            hex::distance(pos, IVec2::new(r as i32, c as i32)) >= BossPlacement::MIN_SPACING
        });
        if far_enough {
            chosen.push((row, col));
        }
    }

    chosen
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::generation::races_generation::generate_cities::Building as GeneratedBuilding;
    use crate::world::components::MapShape;
    use crate::world::game_resources::data::biome::{Biome, BiomeType};
    use crate::world::game_resources::data::building::BuildingType;
    use bevy::math::IVec2;
    use smol_str::SmolStr;

    fn generation_config(size: usize, players: Vec<(Id, PlayerRace)>) -> GenerationConfig {
        GenerationConfig {
            seed: 42,
            terrain_size: size,
            players,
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

    fn player(id: u16, race: &str) -> (Id, PlayerRace) {
        (Id(id), PlayerRace::new(SmolStr::from(race)))
    }

    fn filled_terrain(size: usize, id: Id, race: &PlayerRace) -> TerrainMap {
        TerrainMap {
            map: vec![
                Some(Biome {
                    biome_type: BiomeType::SmallBiome,
                    id,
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

    fn boss_positions(map: &BossMapNoBevy) -> Vec<(usize, usize)> {
        map.bosses
            .iter()
            .enumerate()
            .filter_map(|(index, boss)| boss.as_ref().map(|_| (index / map.size, index % map.size)))
            .collect()
    }

    fn count_by_id(map: &BossMapNoBevy) -> Vec<(Id, usize)> {
        let mut counts: Vec<(Id, usize)> = Vec::new();
        for boss in map.bosses.iter().flatten() {
            match counts.iter_mut().find(|(id, _)| *id == boss.id) {
                Some((_, count)) => *count += 1,
                None => counts.push((boss.id, 1)),
            }
        }
        counts
    }

    #[test]
    fn bosses_are_equally_distributed_and_respect_clearance() {
        let size = 24;
        let players = vec![player(0, "fire_mages"), player(1, "water_mages")];
        let mut terrain = filled_terrain(size, players[0].0, &players[0].1);

        // Small 3x3 territory for player 1: the best building distance is 2,
        // so the fallback clearance is required and only one boss fits.
        for row in 1..=3 {
            for col in 1..=3 {
                terrain.map[row * size + col] = Some(Biome {
                    biome_type: BiomeType::SmallBiome,
                    id: players[1].0,
                    owner_race: players[1].1.clone(),
                });
            }
        }

        let mut buildings = empty_buildings(size);
        buildings.buildings[10 * size + 10] = Some(GeneratedBuilding {
            id: players[0].0,
            player_race: players[0].1.clone(),
            building_type: BuildingType::Capital,
        });
        buildings.buildings[2 * size + 2] = Some(GeneratedBuilding {
            id: players[1].0,
            player_race: players[1].1.clone(),
            building_type: BuildingType::Capital,
        });

        let config = generation_config(size, players);
        let map = BossMapNoBevy::new(&config, &terrain, &buildings);

        let counts = count_by_id(&map);
        assert_eq!(counts.len(), 2, "both races must get bosses: {counts:?}");
        for (id, count) in &counts {
            assert_eq!(*count, 1, "race {id:?} must get the same count");
        }

        let positions = boss_positions(&map);
        assert_eq!(positions.len(), 2);

        for &(row, col) in &positions {
            assert!(
                row >= BossPlacement::BORDER_MARGIN
                    && col >= BossPlacement::BORDER_MARGIN
                    && row + BossPlacement::BORDER_MARGIN < size
                    && col + BossPlacement::BORDER_MARGIN < size,
                "boss ({row}, {col}) must stay inside the border margin"
            );
            assert!(
                !buildings.is_some(row, col),
                "boss ({row}, {col}) spawned on a building"
            );

            let pos = IVec2::new(row as i32, col as i32);
            let nearest_building = buildings
                .buildings
                .iter()
                .enumerate()
                .filter_map(|(index, building)| {
                    building
                        .as_ref()
                        .map(|_| IVec2::new((index / size) as i32, (index % size) as i32))
                })
                .map(|building| hex::distance(pos, building))
                .min()
                .unwrap();
            assert!(
                nearest_building >= 2,
                "boss ({row}, {col}) is only {nearest_building} tiles from a building"
            );
        }

        let small_territory = positions
            .iter()
            .find(|&&(row, col)| row <= 3 && col <= 3)
            .expect("player 1 territory must host its boss");
        let pos = IVec2::new(small_territory.0 as i32, small_territory.1 as i32);
        assert_eq!(
            hex::distance(pos, IVec2::new(2, 2)),
            2,
            "fallback clearance 2 must be used for the cramped territory"
        );

        for boss in map.bosses.iter().flatten() {
            assert!(BossType::ALL.contains(&boss.boss_type));
        }
    }

    #[test]
    fn same_race_bosses_keep_minimum_spacing() {
        let size = 24;
        let players = vec![player(0, "fire_mages")];
        let terrain = filled_terrain(size, players[0].0, &players[0].1);
        let buildings = empty_buildings(size);
        let config = generation_config(size, players);

        let map = BossMapNoBevy::new(&config, &terrain, &buildings);
        let positions = boss_positions(&map);
        assert_eq!(positions.len(), BossPlacement::desired_per_race(size));

        for (i, &(row, col)) in positions.iter().enumerate() {
            for &(other_row, other_col) in positions.iter().skip(i + 1) {
                let distance = hex::distance(
                    IVec2::new(row as i32, col as i32),
                    IVec2::new(other_row as i32, other_col as i32),
                );
                assert!(distance >= BossPlacement::MIN_SPACING);
            }
        }
    }

    #[test]
    fn generation_is_deterministic_for_a_seed() {
        let size = 24;
        let players = vec![player(0, "fire_mages"), player(1, "water_mages")];
        let terrain = filled_terrain(size, players[0].0, &players[0].1);
        let buildings = empty_buildings(size);
        let config = generation_config(size, players.clone());
        let same_config = generation_config(size, players);

        let first = BossMapNoBevy::new(&config, &terrain, &buildings);
        let second = BossMapNoBevy::new(&same_config, &terrain, &buildings);

        assert_eq!(first.bosses, second.bosses);
    }

    #[test]
    fn no_players_means_no_bosses() {
        let size = 24;
        let race = PlayerRace::new(SmolStr::from("fire_mages"));
        let terrain = filled_terrain(size, Id(0), &race);
        let buildings = empty_buildings(size);
        let config = generation_config(size, vec![]);

        let map = BossMapNoBevy::new(&config, &terrain, &buildings);
        assert!(map.bosses.iter().all(Option::is_none));
    }
}
