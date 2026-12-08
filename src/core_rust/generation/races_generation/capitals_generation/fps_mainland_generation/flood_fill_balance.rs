use std::{cmp::Ordering, collections::BinaryHeap};

use crate::{
    core_rust::generation::races_generation::capitals_generation::{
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

#[derive(Eq, PartialEq)]
struct FrontierNode {
    priority_key: (usize, u32), // (размер региона владельца на момент push, расстояние)
    owner: usize,
    x: usize,
    y: usize,
    cost: u32,
}

impl Ord for FrontierNode {
    fn cmp(&self, other: &Self) -> Ordering {
        other.priority_key.cmp(&self.priority_key) // инвертируем — BinaryHeap это max-heap
    }
}
impl PartialOrd for FrontierNode {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl PlayerInfluenceMap {
    pub fn flood_fill_balance(
        config: &GenerationConfig,
        terrain: &TerrainMap,
        capital_pos: &CapitalsPos,
    ) -> Self {
        if capital_pos.data.is_empty() {
            return PlayerInfluenceMap { cells: Vec::new() };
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
        let mut heap = BinaryHeap::new();

        let push_neighbors = |heap: &mut BinaryHeap<FrontierNode>,
                              owner: usize,
                              x: usize,
                              y: usize,
                              cost: u32,
                              claimed_count: &[usize],
                              max_tiles: &[usize]| {
            // A region that reached its cap stops expanding; its remaining
            // tiles will be taken by the other owners.
            if claimed_count[owner] >= max_tiles[owner] {
                return;
            }
            for (nx, ny) in hex::neighbors(x, y, terrain_size) {
                heap.push(FrontierNode {
                    priority_key: (claimed_count[owner], cost + 1),
                    owner,
                    x: nx,
                    y: ny,
                    cost: cost + 1,
                });
            }
        };

        for (i, &(sx, sy)) in seeds.iter().enumerate() {
            owner[sx * terrain_size + sy] = Some(i);
            claimed_count[i] += 1;
            let idx = sx * terrain_size + sy;
            regions[i].push(idx);
            push_neighbors(&mut heap, i, sx, sy, 0, &claimed_count, &max_tiles);
        }

        while let Some(node) = heap.pop() {
            let idx = node.x * terrain_size + node.y;
            if owner[idx].is_some() {
                continue; // уже занято
            }
            // The barbarian region already reached its cap: leave this tile
            // to the players instead of growing the region further.
            if claimed_count[node.owner] >= max_tiles[node.owner] {
                continue;
            }

            let biome = terrain.get_biome_type(node.x, node.y);

            if biome.is_none() {
                continue;
            }

            owner[idx] = Some(node.owner);
            claimed_count[node.owner] += 1;
            regions[node.owner].push(idx);
            push_neighbors(
                &mut heap,
                node.owner,
                node.x,
                node.y,
                node.cost,
                &claimed_count,
                &max_tiles,
            );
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

        Self { cells }
    }
}
