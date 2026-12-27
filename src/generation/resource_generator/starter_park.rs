//! Deterministic starter park around every real player's capital.
//!
//! Every non-barbarian race gets the same opening layout: four small, one
//! medium and one large biome tile around the capital, plus fixed amounts of
//! gold, science and food. The park is created before the random resource pass
//! so it is identical for every seed and race.

use std::collections::HashSet;

use bevy::math::IVec2;

use crate::generation::races_generation::capitals_generation::CapitalsPos;
use crate::world::components::{Id, PlayerRace};
use crate::world::game_resources::data::biome::{Biome, BiomeType};
use crate::world::game_resources::data::resource::{CommonKind, CommonResource};
use crate::world::game_resources::resource_map::ResourceMap;
use crate::world::game_resources::terrain_map::TerrainMap;
use crate::world::hex;

pub const STARTER_GOLD: u32 = 6;
pub const STARTER_SCIENCE: u32 = 2;
pub const STARTER_FOOD: u32 = 6;

/// Apply the fixed opening layout for every real race. Returns `None` when a
/// capital does not have enough free cells in radius 2; the seed is then
/// rejected and regenerated.
pub fn apply_starter_park(
    terrain: &mut TerrainMap,
    resources: &mut ResourceMap,
    capitals: &CapitalsPos,
) -> Option<()> {
    let size = terrain.size;
    let all_capitals: Vec<(usize, usize)> = capitals
        .data
        .iter()
        .map(|(_, coord)| (coord.0, coord.1))
        .collect();
    let mut claimed: HashSet<(usize, usize)> = HashSet::new();
    let mut real_index = 0usize;

    for ((id, race), coord) in &capitals.data {
        if id.0 >= Id::BARBARIAN_RANGE.start as u16 {
            continue;
        }
        let (cx, cy) = (coord.0, coord.1);
        if cx >= size || cy >= size {
            return None;
        }

        // The capital tile itself is always a small biome owned by the player.
        terrain.map[cx * size + cy] = Some(Biome {
            biome_type: BiomeType::SmallBiome,
            id: *id,
            owner_race: race.clone(),
        });

        let mut candidates = ordered_candidates(cx, cy, size, real_index);
        candidates.retain(|&(row, col)| {
            row < size
                && col < size
                && !(row == cx && col == cy)
                && !claimed.contains(&(row, col))
                && !all_capitals.contains(&(row, col))
        });

        if candidates.len() < 6 {
            return None;
        }

        // `ordered_candidates` is sorted nearest-first; reverse so `pop` takes
        // the closest ring cell first.
        candidates.reverse();
        let mut next_cell = || -> Option<(usize, usize)> {
            let cell = candidates.pop()?;
            claimed.insert(cell);
            Some(cell)
        };

        let large = next_cell()?;
        let medium = next_cell()?;
        let small = [next_cell()?, next_cell()?, next_cell()?, next_cell()?];

        place_biome(terrain, large, BiomeType::LargeBiome, *id, race);
        place_biome(terrain, medium, BiomeType::MediumBiome, *id, race);
        for cell in small {
            place_biome(terrain, cell, BiomeType::SmallBiome, *id, race);
        }

        place_resource(
            resources,
            large,
            CommonKind::Science,
            STARTER_SCIENCE,
            *id,
            race,
        )?;
        place_resource(resources, medium, CommonKind::Gold, STARTER_GOLD, *id, race)?;
        place_resource(
            resources,
            small[0],
            CommonKind::Food,
            STARTER_FOOD,
            *id,
            race,
        )?;

        real_index += 1;
    }

    Some(())
}

/// Whether every real race still has its deterministic park in radius 2.
pub fn validate_starter_park(
    terrain: &TerrainMap,
    resources: &ResourceMap,
    capitals: &CapitalsPos,
) -> bool {
    let size = terrain.size;
    for ((id, _race), coord) in &capitals.data {
        if id.0 >= Id::BARBARIAN_RANGE.start as u16 {
            continue;
        }
        let (cx, cy) = (coord.0, coord.1);
        if cx >= size || cy >= size {
            return false;
        }
        let center = IVec2::new(cx as i32, cy as i32);
        let mut small = 0usize;
        let mut medium = 0usize;
        let mut large = 0usize;
        let mut gold = false;
        let mut science = false;
        let mut food = false;

        for (row, col) in hex::within_radius(cx as i32, cy as i32, 2) {
            if row < 0 || col < 0 || row as usize >= size || col as usize >= size {
                continue;
            }
            let pos = IVec2::new(row, col);
            if hex::distance(center, pos) > 2 {
                continue;
            }
            if pos != center {
                match terrain.get_biome_type(row as usize, col as usize) {
                    Some(BiomeType::SmallBiome) => small += 1,
                    Some(BiomeType::MediumBiome) => medium += 1,
                    Some(BiomeType::LargeBiome) => large += 1,
                    _ => {}
                }
            }
            if let Some(resource) = resources.get(row as usize, col as usize) {
                match (resource.kind, resource.amount) {
                    (CommonKind::Gold, STARTER_GOLD) => gold = true,
                    (CommonKind::Science, STARTER_SCIENCE) => science = true,
                    (CommonKind::Food, STARTER_FOOD) => food = true,
                    _ => {}
                }
            }
        }

        if small < 4 || medium < 1 || large < 1 || !gold || !science || !food {
            return false;
        }
    }
    true
}

fn ordered_candidates(cx: usize, cy: usize, size: usize, real_index: usize) -> Vec<(usize, usize)> {
    let mut ring: Vec<(usize, usize)> = hex::neighbors(cx, cy, size).collect();
    if !ring.is_empty() {
        let len = ring.len();
        ring.rotate_left(real_index % len);
    }

    let mut fallback: Vec<(usize, usize)> = hex::within_radius(cx as i32, cy as i32, 2)
        .filter_map(|(row, col)| {
            if row < 0 || col < 0 || row as usize >= size || col as usize >= size {
                return None;
            }
            let cell = (row as usize, col as usize);
            (cell != (cx, cy) && !ring.contains(&cell)).then_some(cell)
        })
        .collect();
    let center = IVec2::new(cx as i32, cy as i32);
    fallback.sort_by_key(|&(row, col)| {
        (
            hex::distance(center, IVec2::new(row as i32, col as i32)),
            row,
            col,
        )
    });

    ring.extend(fallback);
    ring
}

fn place_biome(
    terrain: &mut TerrainMap,
    (row, col): (usize, usize),
    biome_type: BiomeType,
    id: Id,
    race: &PlayerRace,
) {
    terrain.map[row * terrain.size + col] = Some(Biome {
        biome_type,
        id,
        owner_race: race.clone(),
    });
}

fn place_resource(
    resources: &mut ResourceMap,
    (row, col): (usize, usize),
    kind: CommonKind,
    amount: u32,
    id: Id,
    race: &PlayerRace,
) -> Option<()> {
    if resources.is_some(row, col) {
        return None;
    }
    resources.set(
        row,
        col,
        Some(CommonResource {
            kind,
            amount,
            owner_id: Some(id),
            owner_race: race.clone(),
        }),
    );
    Some(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::generation::races_generation::capitals_generation::CapitalCoord;
    use smol_str::SmolStr;

    fn flat_ground(size: usize, id: Id, race: &PlayerRace) -> TerrainMap {
        TerrainMap {
            map: vec![
                Some(Biome {
                    biome_type: BiomeType::Ground,
                    id,
                    owner_race: race.clone(),
                });
                size * size
            ],
            size,
        }
    }

    fn capitals(entries: Vec<((Id, PlayerRace), (usize, usize))>) -> CapitalsPos {
        CapitalsPos {
            data: entries
                .into_iter()
                .map(|((id, race), (row, col))| ((id, race), CapitalCoord(row, col)))
                .collect(),
        }
    }

    fn player(id: u16, name: &str) -> (Id, PlayerRace) {
        (Id(id), PlayerRace::new(SmolStr::from(name)))
    }

    #[test]
    fn starter_park_has_all_biomes_and_resources() {
        let size = 7;
        let p = player(0, "fire_mages");
        let mut terrain = flat_ground(size, p.0, &p.1);
        let mut resources = ResourceMap::new_empty(size);
        let caps = capitals(vec![(p.clone(), (3, 3))]);

        assert!(apply_starter_park(&mut terrain, &mut resources, &caps).is_some());
        assert!(validate_starter_park(&terrain, &resources, &caps));

        let center = IVec2::new(3, 3);
        let mut found = Vec::new();
        for (row, col) in hex::within_radius(3, 3, 2) {
            if row < 0 || col < 0 || row as usize >= size || col as usize >= size {
                continue;
            }
            if let Some(resource) = resources.get(row as usize, col as usize) {
                found.push((resource.kind, resource.amount, resource.owner_id));
                assert!(hex::distance(center, IVec2::new(row, col)) <= 2);
            }
        }
        assert!(found.contains(&(CommonKind::Gold, STARTER_GOLD, Some(p.0))));
        assert!(found.contains(&(CommonKind::Science, STARTER_SCIENCE, Some(p.0))));
        assert!(found.contains(&(CommonKind::Food, STARTER_FOOD, Some(p.0))));
    }

    #[test]
    fn barbarians_do_not_get_a_starter_park() {
        let size = 7;
        let barb = player(100, "Barbarian");
        let mut terrain = flat_ground(size, barb.0, &barb.1);
        let mut resources = ResourceMap::new_empty(size);
        let caps = capitals(vec![(barb, (3, 3))]);

        assert!(apply_starter_park(&mut terrain, &mut resources, &caps).is_some());
        assert!(validate_starter_park(&terrain, &resources, &caps));
        assert!(resources.map.iter().all(Option::is_none));
    }

    #[test]
    fn starter_park_fails_when_there_is_not_enough_space() {
        let size = 2;
        let p = player(0, "fire_mages");
        let mut terrain = flat_ground(size, p.0, &p.1);
        let mut resources = ResourceMap::new_empty(size);
        let caps = capitals(vec![(p, (0, 0))]);

        assert!(apply_starter_park(&mut terrain, &mut resources, &caps).is_none());
    }

    #[test]
    fn validation_rejects_missing_starter_resource() {
        let size = 7;
        let p = player(0, "fire_mages");
        let mut terrain = flat_ground(size, p.0, &p.1);
        let mut resources = ResourceMap::new_empty(size);
        let caps = capitals(vec![(p.clone(), (3, 3))]);
        assert!(apply_starter_park(&mut terrain, &mut resources, &caps).is_some());

        let (row, col) = hex::within_radius(3, 3, 2)
            .filter_map(|(row, col)| {
                if row < 0 || col < 0 || row as usize >= size || col as usize >= size {
                    return None;
                }
                let cell = (row as usize, col as usize);
                resources
                    .get(cell.0, cell.1)
                    .is_some_and(|r| r.kind == CommonKind::Gold)
                    .then_some(cell)
            })
            .next()
            .expect("starter gold");
        resources.set(row, col, None);
        assert!(!validate_starter_park(&terrain, &resources, &caps));
    }
}
