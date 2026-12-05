use std::{cmp::Ordering, collections::BinaryHeap};

use crate::{
    core_rust::generation::races_generation::capitals_generation::{
        CapitalsPos, PlayerInfluenceCell, PlayerInfluenceMap,
        fps_mainland_generation::helpers::neighbors4,
    },
    world::game_configs::GenerationConfig,
};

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
    pub fn flood_fill_balance(config: &GenerationConfig, capital_pos: &CapitalsPos) -> Self {
        if capital_pos.data.is_empty() {
            return PlayerInfluenceMap { cells: Vec::new() };
        }

        let terrain_size = config.terrain_size;
        let seeds = capital_pos
            .data
            .iter()
            .map(|(_, seeds)| (seeds.0, seeds.1))
            .collect::<Vec<_>>();

        let mut owner: Vec<Option<usize>> = vec![None; terrain_size * terrain_size];
        let mut claimed_count = vec![0usize; seeds.len()];
        let mut regions: Vec<Vec<usize>> = vec![Vec::new(); seeds.len()];
        let mut heap = BinaryHeap::new();

        let push_neighbors = |heap: &mut BinaryHeap<FrontierNode>,
                              owner: usize,
                              x: usize,
                              y: usize,
                              cost: u32,
                              claimed_count: &[usize]| {
            for (nx, ny) in neighbors4(x, y, terrain_size) {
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
            push_neighbors(&mut heap, i, sx, sy, 0, &claimed_count);
        }

        while let Some(node) = heap.pop() {
            let idx = node.x * terrain_size + node.y;
            if owner[idx].is_some() {
                continue; // уже занято
            }
            owner[idx] = Some(node.owner);
            claimed_count[node.owner] += 1;
            let index = node.x * terrain_size + node.y;
            regions[node.owner].push(index);
            push_neighbors(
                &mut heap,
                node.owner,
                node.x,
                node.y,
                node.cost,
                &claimed_count,
            );
        }

        let cells = capital_pos
            .data
            .iter()
            .zip(regions)
            .map(|(((_, race), coord), tile_indices)| PlayerInfluenceCell {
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
