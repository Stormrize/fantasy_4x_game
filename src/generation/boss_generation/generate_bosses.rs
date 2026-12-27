use bevy::math::IVec2;
use rand::{SeedableRng, seq::SliceRandom};
use rand_chacha::ChaCha8Rng;
use serde::Deserialize;

use crate::generation::races_generation::generate_cities::BuildingMapNoBevy;
use crate::world::components::{Id, PlayerRace};
use crate::world::game_configs::GenerationConfig;
use crate::world::game_resources::data::boss::BossType;
use crate::world::game_resources::data::building::BuildingType;
use crate::world::game_resources::terrain_map::TerrainMap;
use crate::world::hex;

/// Placement rules for mini-bosses.
pub struct BossPlacement;

impl BossPlacement {
    /// Preferred distance from every building, with a smaller fallback when
    /// the preferred clearance leaves no room.
    pub const BUILDING_CLEARANCE: [u16; 2] = [3, 2];
    /// Bosses must stay at least this many hexes away from every real capital.
    /// A map where this cannot be satisfied is rejected and regenerated.
    pub const CAPITAL_CLEARANCE: u16 = 6;
    /// Bosses never spawn on the outermost ring of the map.
    pub const BORDER_MARGIN: usize = 1;
    /// A boss must have no `None` (void) tile within this hex radius.
    pub const VOID_MARGIN: i32 = 1;
    /// A boss must have no tile of another state within this hex radius.
    pub const FOREIGN_BORDER_MARGIN: i32 = 1;
    /// Minimum hex distance between any two bosses, across all races.
    pub const MIN_SPACING: u16 = 3;

    /// Desired number of bosses per race, scaled by map size
    /// (see `design/building_tree.md`: boss count depends on map size).
    pub fn desired_per_race(terrain_size: usize) -> usize {
        match terrain_size {
            0..=20 => 1,
            21..=24 => 2,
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
        let capitals = capital_positions(buildings, size);
        let desired = BossPlacement::desired_per_race(size);

        let players: Vec<(Id, PlayerRace)> = config
            .players
            .iter()
            .filter(|(_, race)| race.0 != "Barbarian")
            .map(|(id, race)| (*id, race.clone()))
            .collect();

        let mut best: Option<(Vec<(Id, PlayerRace, Vec<(usize, usize)>)>, usize)> = None;
        for &clearance in &BossPlacement::BUILDING_CLEARANCE {
            let run = select_globally(
                &players,
                terrain,
                &building_positions,
                &capitals,
                size,
                desired,
                clearance,
                &mut rng,
            );
            // Every race gets the same number of bosses: if one race has room
            // for fewer, every race is trimmed down to that minimum.
            let allowed = run
                .iter()
                .map(|(_, _, positions)| positions.len())
                .min()
                .unwrap_or(0)
                .min(desired);
            if best
                .as_ref()
                .is_none_or(|(_, best_allowed)| allowed > *best_allowed)
            {
                best = Some((run, allowed));
            }
            if allowed >= desired {
                break;
            }
        }
        let (per_player, allowed) = best.unwrap_or_else(|| (Vec::new(), 0));

        for (id, race, mut positions) in per_player {
            positions.truncate(allowed);
            let mut possible_bosses = BossType::ALL;
            possible_bosses.shuffle(&mut rng);
            for (idx, (row, col)) in positions.iter().enumerate() {
                bosses[row * size + col] = Some(Boss {
                    id,
                    player_race: race.clone(),
                    boss_type: possible_bosses[idx],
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

fn capital_positions(buildings: &BuildingMapNoBevy, size: usize) -> Vec<IVec2> {
    buildings
        .buildings
        .iter()
        .enumerate()
        .filter_map(|(index, building)| {
            let building = building.as_ref()?;
            (building.building_type == BuildingType::Capital)
                .then_some(IVec2::new((index / size) as i32, (index % size) as i32))
        })
        .collect()
}

/// Whether the generated boss map satisfies the capital clearance and has the
/// desired number of bosses for every real race.
pub fn validate_boss_placement(
    config: &GenerationConfig,
    bosses: &BossMapNoBevy,
    buildings: &BuildingMapNoBevy,
) -> bool {
    let size = bosses.size;
    let capitals = capital_positions(buildings, size);
    for (index, boss) in bosses.bosses.iter().enumerate() {
        let Some(_boss) = boss else { continue };
        let pos = IVec2::new((index / size) as i32, (index % size) as i32);
        if capitals
            .iter()
            .any(|&capital| hex::distance(pos, capital) < BossPlacement::CAPITAL_CLEARANCE)
        {
            return false;
        }
    }

    let desired = BossPlacement::desired_per_race(size);
    for (id, _race) in config
        .players
        .iter()
        .filter(|(_, race)| race.0 != "Barbarian")
    {
        let count = bosses
            .bosses
            .iter()
            .flatten()
            .filter(|boss| boss.id == *id)
            .count();
        if count < desired {
            return false;
        }
    }
    true
}

fn select_globally(
    players: &[(Id, PlayerRace)],
    terrain: &TerrainMap,
    building_positions: &[(i32, i32)],
    capitals: &[IVec2],
    size: usize,
    desired: usize,
    clearance: u16,
    rng: &mut ChaCha8Rng,
) -> Vec<(Id, PlayerRace, Vec<(usize, usize)>)> {
    let pools: Vec<Vec<(usize, usize)>> = players
        .iter()
        .map(|(id, _)| {
            let mut candidates =
                candidates_for(*id, terrain, building_positions, capitals, size, clearance);
            // Shuffle once so equal-score ties are deterministic but seeded.
            candidates.shuffle(rng);
            candidates
        })
        .collect();
    let mut picks: Vec<Vec<(usize, usize)>> = vec![Vec::new(); players.len()];
    let mut selected: Vec<IVec2> = building_positions
        .iter()
        .map(|&(row, col)| IVec2::new(row, col))
        .collect();
    let mut chosen_bosses: Vec<IVec2> = Vec::new();

    // Round-robin so every race gets the same number of attempts and all
    // chosen bosses (not just same-race ones) take part in farthest-point sampling.
    for _ in 0..desired {
        for (index, pool) in pools.iter().enumerate() {
            let Some((row, col)) = pick_farthest(pool, &selected, &chosen_bosses) else {
                continue;
            };
            let pos = IVec2::new(row as i32, col as i32);
            picks[index].push((row, col));
            selected.push(pos);
            chosen_bosses.push(pos);
        }
    }

    players
        .iter()
        .zip(picks)
        .map(|((id, race), positions)| (*id, race.clone(), positions))
        .collect()
}

fn candidates_for(
    id: Id,
    terrain: &TerrainMap,
    building_positions: &[(i32, i32)],
    capitals: &[IVec2],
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
            if !has_clear_surroundings(terrain, row, col, id, size) {
                continue;
            }
            let pos = IVec2::new(row as i32, col as i32);
            let far_from_buildings = building_positions
                .iter()
                .all(|&(r, c)| hex::distance(pos, IVec2::new(r, c)) >= clearance);
            let far_from_capitals = capitals
                .iter()
                .all(|&capital| hex::distance(pos, capital) >= BossPlacement::CAPITAL_CLEARANCE);
            if far_from_buildings && far_from_capitals {
                candidates.push((row, col));
            }
        }
    }

    candidates
}

/// Rejects tiles that touch the void or another state: both rules keep a
/// one-cell buffer around the boss so it never sits on an exposed border.
fn has_clear_surroundings(
    terrain: &TerrainMap,
    row: usize,
    col: usize,
    id: Id,
    size: usize,
) -> bool {
    let void_radius = BossPlacement::VOID_MARGIN;
    let foreign_radius = BossPlacement::FOREIGN_BORDER_MARGIN;
    let radius = void_radius.max(foreign_radius);
    let center = IVec2::new(row as i32, col as i32);

    for (r, c) in hex::within_radius(center.x, center.y, radius) {
        if r < 0 || c < 0 || r as usize >= size || c as usize >= size {
            return false;
        }
        let distance = hex::distance(center, IVec2::new(r, c));
        let Some(biome) = terrain.get_biome(r as usize, c as usize) else {
            if i32::from(distance) <= void_radius {
                return false;
            }
            continue;
        };
        if i32::from(distance) <= foreign_radius && biome.id != id {
            return false;
        }
    }

    true
}

fn pick_farthest(
    candidates: &[(usize, usize)],
    selected: &[IVec2],
    chosen_bosses: &[IVec2],
) -> Option<(usize, usize)> {
    let mut best: Option<((usize, usize), u16)> = None;

    for &(row, col) in candidates {
        let pos = IVec2::new(row as i32, col as i32);
        if chosen_bosses
            .iter()
            .any(|&boss| hex::distance(pos, boss) < BossPlacement::MIN_SPACING)
        {
            continue;
        }
        let score = selected
            .iter()
            .map(|&point| hex::distance(pos, point))
            .min()
            .unwrap_or(u16::MAX);
        if best.is_none_or(|(_, best_score)| score > best_score) {
            best = Some(((row, col), score));
        }
    }

    best.map(|(pos, _)| pos)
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

    fn assert_clean_surroundings(
        terrain: &TerrainMap,
        id: Id,
        row: usize,
        col: usize,
        size: usize,
    ) {
        for (r, c) in hex::within_radius(row as i32, col as i32, 1) {
            assert!(
                r >= 0 && c >= 0 && (r as usize) < size && (c as usize) < size,
                "({row}, {col}) has an out-of-map tile ({r}, {c}) in its neighbourhood"
            );
            let biome = terrain
                .get_biome(r as usize, c as usize)
                .unwrap_or_else(|| panic!("({row}, {col}) touches void at ({r}, {c})"));
            assert_eq!(
                biome.id, id,
                "({row}, {col}) touches a foreign state at ({r}, {c})"
            );
        }
    }

    #[test]
    fn bosses_are_equally_distributed_and_respect_clearance() {
        let size = 24;
        let players = vec![player(0, "fire_mages"), player(1, "water_mages")];
        let p0_id = players[0].0;
        let p1_id = players[1].0;
        let p0_race = players[0].1.clone();
        let p1_race = players[1].1.clone();
        let mut terrain = filled_terrain(size, p0_id, &p0_race);

        // Radius-8 territory around player 1's capital leaves room for bosses
        // that are at least 6 hexes away from the capital.
        let capital_0 = IVec2::new(20, 20);
        let capital_1 = IVec2::new(10, 10);
        for (row, col) in hex::within_radius(capital_1.x, capital_1.y, 8) {
            terrain.map[row as usize * size + col as usize] = Some(Biome {
                biome_type: BiomeType::SmallBiome,
                id: p1_id,
                owner_race: p1_race.clone(),
            });
        }

        let mut buildings = empty_buildings(size);
        buildings.buildings[capital_0.x as usize * size + capital_0.y as usize] =
            Some(GeneratedBuilding {
                id: p0_id,
                player_race: p0_race,
                building_type: BuildingType::Capital,
            });
        buildings.buildings[capital_1.x as usize * size + capital_1.y as usize] =
            Some(GeneratedBuilding {
                id: p1_id,
                player_race: p1_race,
                building_type: BuildingType::Capital,
            });

        let config = generation_config(size, players);
        let map = BossMapNoBevy::new(&config, &terrain, &buildings);

        let counts = count_by_id(&map);
        assert_eq!(counts.len(), 2, "both races must get bosses: {counts:?}");
        for (id, count) in &counts {
            assert_eq!(
                *count,
                BossPlacement::desired_per_race(size),
                "race {id:?} must get the same count"
            );
        }

        let positions = boss_positions(&map);
        assert_eq!(positions.len(), 2 * BossPlacement::desired_per_race(size));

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
            for capital in [capital_0, capital_1] {
                assert!(
                    hex::distance(pos, capital) >= BossPlacement::CAPITAL_CLEARANCE,
                    "boss ({row}, {col}) is too close to a capital"
                );
            }

            let boss = map.bosses[row * size + col]
                .as_ref()
                .expect("position must hold a boss");
            assert_clean_surroundings(&terrain, boss.id, row, col, size);
        }

        let small_territory: Vec<_> = positions
            .iter()
            .filter(|&&(row, col)| {
                terrain
                    .get_biome(row, col)
                    .is_some_and(|biome| biome.id == p1_id)
            })
            .collect();
        assert_eq!(
            small_territory.len(),
            BossPlacement::desired_per_race(size),
            "player 1 territory must host its bosses"
        );

        for boss in map.bosses.iter().flatten() {
            assert!(BossType::ALL.contains(&boss.boss_type));
        }
    }

    #[test]
    fn bosses_keep_minimum_spacing_across_all_races() {
        let size = 24;
        let players = vec![player(0, "fire_mages"), player(1, "water_mages")];
        let p0_id = players[0].0;
        let p0_race = players[0].1.clone();
        let p1_id = players[1].0;
        let p1_race = players[1].1.clone();
        let mut terrain = filled_terrain(size, p0_id, &p0_race);

        // Two touching states: bosses must stay off the shared border and keep
        // their spacing globally, not just within one race.
        for row in 12..size {
            for col in 0..size {
                terrain.map[row * size + col] = Some(Biome {
                    biome_type: BiomeType::SmallBiome,
                    id: p1_id,
                    owner_race: p1_race.clone(),
                });
            }
        }

        let mut buildings = empty_buildings(size);
        buildings.buildings[5 * size + 12] = Some(GeneratedBuilding {
            id: p0_id,
            player_race: p0_race,
            building_type: BuildingType::Capital,
        });
        buildings.buildings[18 * size + 12] = Some(GeneratedBuilding {
            id: p1_id,
            player_race: p1_race,
            building_type: BuildingType::Capital,
        });

        let config = generation_config(size, players);
        let map = BossMapNoBevy::new(&config, &terrain, &buildings);
        let positions = boss_positions(&map);
        assert_eq!(
            positions.len(),
            2 * BossPlacement::desired_per_race(size),
            "both races must get the desired number of bosses"
        );

        for (i, &(row, col)) in positions.iter().enumerate() {
            for &(other_row, other_col) in positions.iter().skip(i + 1) {
                let distance = hex::distance(
                    IVec2::new(row as i32, col as i32),
                    IVec2::new(other_row as i32, other_col as i32),
                );
                assert!(
                    distance >= BossPlacement::MIN_SPACING,
                    "bosses ({row}, {col}) and ({other_row}, {other_col}) are only {distance} apart"
                );
            }
            let boss = map.bosses[row * size + col]
                .as_ref()
                .expect("position must hold a boss");
            assert_clean_surroundings(&terrain, boss.id, row, col, size);
        }
    }

    #[test]
    fn barbarians_get_no_bosses_but_their_land_is_still_respected() {
        let size = 24;
        let players = vec![
            player(0, "fire_mages"),
            player(1, "water_mages"),
            player(100, "Barbarian"),
        ];
        let p0_id = players[0].0;
        let p0_race = players[0].1.clone();
        let p1_id = players[1].0;
        let p1_race = players[1].1.clone();
        let barbarian_id = players[2].0;
        let barbarian_race = players[2].1.clone();
        let mut terrain = filled_terrain(size, p0_id, &p0_race);

        let barbarian_capital = IVec2::new(5, 5);
        for (row, col) in hex::within_radius(barbarian_capital.x, barbarian_capital.y, 3) {
            terrain.map[row as usize * size + col as usize] = Some(Biome {
                biome_type: BiomeType::SmallBiome,
                id: barbarian_id,
                owner_race: barbarian_race.clone(),
            });
        }
        let territory_1 = IVec2::new(15, 15);
        for (row, col) in hex::within_radius(territory_1.x, territory_1.y, 7) {
            terrain.map[row as usize * size + col as usize] = Some(Biome {
                biome_type: BiomeType::SmallBiome,
                id: p1_id,
                owner_race: p1_race.clone(),
            });
        }

        let mut buildings = empty_buildings(size);
        buildings.buildings[4 * size + 14] = Some(GeneratedBuilding {
            id: p0_id,
            player_race: p0_race,
            building_type: BuildingType::Capital,
        });
        buildings.buildings[territory_1.x as usize * size + territory_1.y as usize] =
            Some(GeneratedBuilding {
                id: p1_id,
                player_race: p1_race,
                building_type: BuildingType::Capital,
            });
        buildings.buildings[barbarian_capital.x as usize * size + barbarian_capital.y as usize] =
            Some(GeneratedBuilding {
                id: barbarian_id,
                player_race: barbarian_race,
                building_type: BuildingType::BarbarianCity,
            });

        let config = generation_config(size, players);
        let map = BossMapNoBevy::new(&config, &terrain, &buildings);
        let counts = count_by_id(&map);
        assert!(
            counts.iter().all(|(id, _)| *id != barbarian_id),
            "barbarians must not receive bosses: {counts:?}"
        );
        assert_eq!(
            counts.len(),
            2,
            "both real races must get bosses: {counts:?}"
        );
        for (id, count) in &counts {
            assert_eq!(*count, BossPlacement::desired_per_race(size), "race {id:?}");
        }

        for &(row, col) in &boss_positions(&map) {
            let boss = map.bosses[row * size + col]
                .as_ref()
                .expect("position must hold a boss");
            assert_clean_surroundings(&terrain, boss.id, row, col, size);
        }
    }

    #[test]
    fn clear_surroundings_rejects_void_and_foreign_neighbours() {
        let size = 12;
        let players = vec![player(0, "fire_mages"), player(1, "water_mages")];
        let p0_id = players[0].0;
        let p0_race = players[0].1.clone();
        let p1_id = players[1].0;
        let p1_race = players[1].1.clone();
        let mut terrain = filled_terrain(size, p0_id, &p0_race);

        assert!(has_clear_surroundings(&terrain, 5, 5, p0_id, size));

        terrain.map[5 * size + 6] = None;
        assert!(
            !has_clear_surroundings(&terrain, 5, 5, p0_id, size),
            "a void neighbour must reject the tile"
        );

        terrain.map[5 * size + 6] = Some(Biome {
            biome_type: BiomeType::SmallBiome,
            id: p1_id,
            owner_race: p1_race,
        });
        assert!(
            !has_clear_surroundings(&terrain, 5, 5, p0_id, size),
            "a foreign-state neighbour must reject the tile"
        );

        terrain.map[5 * size + 6] = Some(Biome {
            biome_type: BiomeType::SmallBiome,
            id: p0_id,
            owner_race: p0_race,
        });
        terrain.map[5 * size + 7] = None;
        assert!(
            has_clear_surroundings(&terrain, 5, 5, p0_id, size),
            "void two hex steps away does not affect the tile"
        );
    }

    #[test]
    fn validate_boss_placement_rejects_bosses_near_a_capital() {
        let size = 24;
        let p = player(0, "fire_mages");
        let cap = IVec2::new(12, 12);
        let mut buildings = empty_buildings(size);
        buildings.buildings[cap.x as usize * size + cap.y as usize] = Some(GeneratedBuilding {
            id: p.0,
            player_race: p.1.clone(),
            building_type: BuildingType::Capital,
        });
        let config = generation_config(size, vec![p.clone()]);

        let far_a = (2usize, 2usize);
        let far_b = (2usize, 3usize);
        let close = (12usize, 13usize);
        assert!(hex::distance(cap, IVec2::new(far_a.0 as i32, far_a.1 as i32)) >= 6);
        assert!(hex::distance(cap, IVec2::new(close.0 as i32, close.1 as i32)) < 6);

        let mut bosses = vec![None; size * size];
        bosses[far_a.0 * size + far_a.1] = Some(Boss {
            id: p.0,
            player_race: p.1.clone(),
            boss_type: BossType::Attacker,
        });
        bosses[far_b.0 * size + far_b.1] = Some(Boss {
            id: p.0,
            player_race: p.1.clone(),
            boss_type: BossType::Attacker,
        });
        let valid = BossMapNoBevy {
            bosses: bosses.clone(),
            size,
        };
        assert!(validate_boss_placement(&config, &valid, &buildings));

        bosses[far_b.0 * size + far_b.1] = None;
        bosses[close.0 * size + close.1] = Some(Boss {
            id: p.0,
            player_race: p.1.clone(),
            boss_type: BossType::Attacker,
        });
        let invalid = BossMapNoBevy { bosses, size };
        assert!(!validate_boss_placement(&config, &invalid, &buildings));
    }

    #[test]
    fn generation_is_deterministic_for_a_seed() {
        let size = 24;
        let players = vec![player(0, "fire_mages"), player(1, "water_mages")];
        let p0_id = players[0].0;
        let p0_race = players[0].1.clone();
        let p1_id = players[1].0;
        let p1_race = players[1].1.clone();
        let mut terrain = filled_terrain(size, p0_id, &p0_race);
        for row in 12..size {
            for col in 0..size {
                terrain.map[row * size + col] = Some(Biome {
                    biome_type: BiomeType::SmallBiome,
                    id: p1_id,
                    owner_race: p1_race.clone(),
                });
            }
        }
        let buildings = empty_buildings(size);
        let config = generation_config(size, players.clone());
        let same_config = generation_config(size, players);

        let first = BossMapNoBevy::new(&config, &terrain, &buildings);
        let second = BossMapNoBevy::new(&same_config, &terrain, &buildings);

        assert!(
            first.bosses.iter().any(Option::is_some),
            "determinism test must generate at least one boss"
        );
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
