use std::{cmp::Reverse, collections::BinaryHeap};

use crate::{
    generation::races_generation::capitals_generation::{
        CapitalsPos, PlayerInfluenceCell, PlayerInfluenceMap,
    },
    world::{
        components::Id, game_configs::GenerationConfig, game_resources::terrain_map::TerrainMap,
        hex,
    },
};

/// Barbarian players own a much smaller patch of land than real players: each
/// barbarian region is capped at `map_size / BARBARIAN_REGION_DIVISOR` hexes.
/// `2.0` gives ~12 hexes on a Medium (24) map, `1.5` gives ~16. The tiles a
/// capped barbarian does not take are claimed by the real players instead.
const BARBARIAN_REGION_DIVISOR: f32 = 1.5;

/// A non-barbarian player may not end up with more than this fraction of tiles
/// fewer than the largest player region; otherwise the seed is rejected and the
/// map is regenerated.
const MAX_REAL_PLAYER_AREA_DISADVANTAGE: f32 = 0.25;

impl PlayerInfluenceMap {
    pub fn flood_fill_balance(
        config: &GenerationConfig,
        terrain: &TerrainMap,
        capital_pos: &CapitalsPos,
    ) -> Option<Self> {
        if capital_pos.data.is_empty() {
            return Some(PlayerInfluenceMap { cells: Vec::new() });
        }

        let terrain_size = config.terrain_size;
        let seeds = capital_pos
            .data
            .iter()
            .map(|(_, seeds)| (seeds.0, seeds.1))
            .collect::<Vec<_>>();

        // Cap barbarian regions at `map_size / BARBARIAN_REGION_DIVISOR` tiles
        // so they do not compete with real players 1:1 for territory.
        let barbarian_region_cap = ((terrain_size as f32) / BARBARIAN_REGION_DIVISOR)
            .round()
            .max(1.0) as usize;
        let max_tiles: Vec<usize> = capital_pos
            .data
            .iter()
            .map(|((id, _), _)| {
                if id.0 >= Id::BARBARIAN_RANGE.start as u16 {
                    barbarian_region_cap
                } else {
                    usize::MAX
                }
            })
            .collect();

        let mut owner: Vec<Option<usize>> = vec![None; terrain_size * terrain_size];
        let mut claimed_count = vec![0usize; seeds.len()];
        let mut regions: Vec<Vec<usize>> = vec![Vec::new(); seeds.len()];
        // Per-owner frontier ordered by BFS distance from the capital.
        let mut frontiers: Vec<BinaryHeap<Reverse<(u32, usize, usize)>>> =
            (0..seeds.len()).map(|_| BinaryHeap::new()).collect();
        // Owners ordered by their *current* region size. Stale entries are
        // ignored on pop via the size check.
        let mut owner_heap: BinaryHeap<Reverse<(usize, usize)>> = BinaryHeap::new();

        for (i, &(sx, sy)) in seeds.iter().enumerate() {
            owner[sx * terrain_size + sy] = Some(i);
            claimed_count[i] = 1;
            regions[i].push(sx * terrain_size + sy);
            for (nx, ny) in hex::neighbors(sx, sy, terrain_size) {
                if terrain.get_biome_type(nx, ny).is_some() {
                    frontiers[i].push(Reverse((1, nx, ny)));
                }
            }
            if claimed_count[i] < max_tiles[i] && !frontiers[i].is_empty() {
                owner_heap.push(Reverse((claimed_count[i], i)));
            }
        }

        while let Some(Reverse((entry_count, owner_idx))) = owner_heap.pop() {
            // This entry is stale: the owner already grew since it was pushed.
            if entry_count != claimed_count[owner_idx] {
                continue;
            }
            // A region that reached its cap stops expanding; its remaining
            // tiles will be taken by the other owners.
            if claimed_count[owner_idx] >= max_tiles[owner_idx] {
                continue;
            }

            let mut claimed = false;
            while let Some(Reverse((cost, x, y))) = frontiers[owner_idx].pop() {
                let idx = x * terrain_size + y;
                if owner[idx].is_some() || terrain.get_biome_type(x, y).is_none() {
                    continue;
                }

                owner[idx] = Some(owner_idx);
                claimed_count[owner_idx] += 1;
                regions[owner_idx].push(idx);
                for (nx, ny) in hex::neighbors(x, y, terrain_size) {
                    if owner[nx * terrain_size + ny].is_none()
                        && terrain.get_biome_type(nx, ny).is_some()
                    {
                        frontiers[owner_idx].push(Reverse((cost + 1, nx, ny)));
                    }
                }
                claimed = true;
                break;
            }

            if claimed
                && claimed_count[owner_idx] < max_tiles[owner_idx]
                && !frontiers[owner_idx].is_empty()
            {
                owner_heap.push(Reverse((claimed_count[owner_idx], owner_idx)));
            }
        }

        let cells = capital_pos
            .data
            .iter()
            .zip(regions)
            .map(|(((id, race), coord), tile_indices)| PlayerInfluenceCell {
                id: *id,
                player_race: race.clone(),
                capital: *coord,
                tile_indices,
            })
            .collect::<Vec<_>>();

        for (i, cell) in cells.iter().enumerate() {
            println!(
                "CELL {}: race={:?}, capital={:?}, tiles={}",
                i,
                cell.player_race,
                cell.capital,
                cell.tile_indices.len()
            );
        }

        let max_tiles = cells
            .iter()
            .map(|cell| cell.tile_indices.len())
            .max()
            .unwrap_or(0);
        let min_real_tiles = cells
            .iter()
            .filter(|cell| cell.id.0 < Id::BARBARIAN_RANGE.start as u16)
            .map(|cell| cell.tile_indices.len())
            .min();

        if let Some(min_real_tiles) = min_real_tiles {
            // Compare with integer math to avoid float rounding at the boundary.
            let disadvantage_bps = (MAX_REAL_PLAYER_AREA_DISADVANTAGE * 10_000.0).round() as usize;
            if min_real_tiles * 10_000 < max_tiles * (10_000 - disadvantage_bps) {
                println!(
                    "Unbalanced regions: min real player has {} tiles, max has {}",
                    min_real_tiles, max_tiles
                );
                return None;
            }
        }

        Some(Self { cells })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::generation::races_generation::capitals_generation::{
        CapitalCoord, CapitalsPos, PlayerInfluenceMap,
    };
    use crate::world::components::{Id, MapShape, PlayerRace};
    use crate::world::game_resources::data::biome::{Biome, BiomeType};
    use crate::world::game_resources::terrain_map::TerrainMap;
    use smol_str::SmolStr;

    fn player(id: u16, race: &str) -> (Id, PlayerRace) {
        (Id(id), PlayerRace::new(SmolStr::from(race)))
    }

    fn config(size: usize, players: Vec<(Id, PlayerRace)>) -> GenerationConfig {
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

    fn flat_terrain(size: usize, id: Id, race: &PlayerRace) -> TerrainMap {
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

    fn capitals(entries: Vec<((Id, PlayerRace), (usize, usize))>) -> CapitalsPos {
        CapitalsPos {
            data: entries
                .into_iter()
                .map(|((id, race), (row, col))| ((id, race), CapitalCoord(row, col)))
                .collect(),
        }
    }

    fn region_sizes(map: &PlayerInfluenceMap) -> Vec<usize> {
        map.cells
            .iter()
            .map(|cell| cell.tile_indices.len())
            .collect()
    }

    #[test]
    fn real_players_get_balanced_regions_on_uniform_land() {
        let size = 15;
        let players = vec![
            player(0, "fire_mages"),
            player(1, "water_mages"),
            player(2, "earth_mages"),
        ];
        let p0 = players[0].clone();
        let terrain = flat_terrain(size, p0.0, &p0.1);
        let seeds = capitals(vec![
            (players[0].clone(), (7, 3)),
            (players[1].clone(), (7, 7)),
            (players[2].clone(), (7, 11)),
        ]);
        let map = PlayerInfluenceMap::flood_fill_balance(&config(size, players), &terrain, &seeds)
            .expect("balanced map should be accepted");
        let sizes = region_sizes(&map);

        assert_eq!(sizes.iter().sum::<usize>(), size * size);
        let min = *sizes.iter().min().expect("non-empty regions");
        let max = *sizes.iter().max().expect("non-empty regions");
        assert!(
            max - min <= 4,
            "real players should stay balanced, got {sizes:?}"
        );
    }

    #[test]
    fn capped_barbarians_leave_the_rest_evenly_to_real_players() {
        let size = 15;
        let players = vec![
            player(0, "fire_mages"),
            player(100, "Barbarian"),
            player(1, "water_mages"),
        ];
        let p0 = players[0].clone();
        let terrain = flat_terrain(size, p0.0, &p0.1);
        let seeds = capitals(vec![
            (players[0].clone(), (7, 2)),
            (players[1].clone(), (7, 7)),
            (players[2].clone(), (7, 12)),
        ]);
        let map = PlayerInfluenceMap::flood_fill_balance(&config(size, players), &terrain, &seeds)
            .expect("capped barbarian map should be accepted");
        let sizes = region_sizes(&map);
        let cap = ((size as f32) / BARBARIAN_REGION_DIVISOR).round().max(1.0) as usize;

        assert_eq!(sizes[1], cap, "barbarian must be capped: {sizes:?}");
        assert_eq!(sizes.iter().sum::<usize>(), size * size);
        assert!(
            sizes[0].abs_diff(sizes[2]) <= 4,
            "real players should split the leftover evenly: {sizes:?}"
        );
    }

    #[test]
    fn rejects_map_when_a_real_player_gets_25_percent_fewer_tiles() {
        let size = 15;
        let players = vec![player(0, "fire_mages"), player(1, "water_mages")];
        let p0 = players[0].clone();
        let mut terrain = flat_terrain(size, p0.0, &p0.1);
        // Carve out a small isolated island around (0, 14) so the second
        // player can only claim a handful of tiles there.
        for x in 0..5 {
            for y in 11..15 {
                terrain.map[x * size + y] = None;
            }
        }
        terrain.map[size + 13] = Some(Biome {
            biome_type: BiomeType::SmallBiome,
            id: p0.0,
            owner_race: p0.1.clone(),
        });

        let seeds = capitals(vec![
            (players[0].clone(), (7, 7)),
            (players[1].clone(), (1, 13)),
        ]);
        let map = PlayerInfluenceMap::flood_fill_balance(&config(size, players), &terrain, &seeds);

        assert!(map.is_none(), "unbalanced regions must be rejected");
    }
}
