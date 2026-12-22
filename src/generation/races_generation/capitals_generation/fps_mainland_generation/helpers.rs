use std::collections::HashMap;

use bevy::math::IVec2;
use rand::RngExt;
use rand_chacha::ChaCha8Rng;

use crate::world::game_resources::terrain_map::TerrainMap;
use crate::world::hex;
// ---------- 1. Компоненты связности (кто с кем на одной земле) ----------

pub(super) fn compute_land_components(terrain: &TerrainMap, terrain_size: usize) -> Vec<i32> {
    let mut comp = vec![-1i32; terrain_size * terrain_size];
    let mut next_id = 0i32;
    let mut stack = Vec::new();

    for x in 0..terrain_size {
        for y in 0..terrain_size {
            let idx = x * terrain_size + y;

            if terrain.get_biome_type(x, y).is_none() {
                continue;
            };

            if comp[idx] != -1 {
                continue;
            }
            // Обычный DFS-flood-fill; порядок (стек вместо очереди) роли не играет,
            // важно только что мы посещаем все связные Ground-тайлы.
            comp[idx] = next_id;
            stack.push((x, y));
            while let Some((cx, cy)) = stack.pop() {
                for (nx, ny) in hex::neighbors(cx, cy, terrain_size) {
                    let nidx = nx * terrain_size + ny;
                    if comp[nidx] == -1 && terrain.get_biome_type(nx, ny).is_some() {
                        comp[nidx] = next_id;
                        stack.push((nx, ny));
                    }
                }
            }
            next_id += 1;
        }
    }
    comp
}

pub(super) fn largest_component_id(comp: &[i32]) -> Option<i32> {
    let mut counts: HashMap<i32, usize> = HashMap::new();
    for &c in comp {
        if c >= 0 {
            *counts.entry(c).or_insert(0) += 1;
        }
    }
    counts
        .into_iter()
        .max_by_key(|&(_, cnt)| cnt)
        .map(|(id, _)| id)
}

// ---------- 2. Жадный max-min (farthest-point sampling) для затравок ----------

/// Seeds (and therefore capitals) are kept this many tiles away from the map
/// border.
const SEED_MARGIN: usize = 3;

pub(super) fn farthest_point_seeds(
    candidates: &[(usize, usize)],
    count: usize,
    terrain_size: usize,
    rng: &mut ChaCha8Rng,
) -> Vec<(usize, usize)> {
    let mut chosen = Vec::with_capacity(count);

    let candidates: Vec<_> = candidates
        .iter()
        .copied()
        .filter(|&(x, y)| {
            x >= SEED_MARGIN
                && y >= SEED_MARGIN
                && x + SEED_MARGIN < terrain_size
                && y + SEED_MARGIN < terrain_size
        })
        .collect();

    if candidates.is_empty() || count == 0 {
        return Vec::new();
    }

    let first = candidates[rng.random_range(0..candidates.len())];
    chosen.push(first);

    let mut min_dist: Vec<i32> = candidates
        .iter()
        .map(|&(x, y)| hex_dist(x, y, first.0, first.1))
        .collect();

    while chosen.len() < count {
        let (best_idx, _) = min_dist
            .iter()
            .enumerate()
            .max_by_key(|&(_, &d)| d)
            .unwrap();
        let picked = candidates[best_idx];
        chosen.push(picked);

        for (i, &(x, y)) in candidates.iter().enumerate() {
            let d = hex_dist(x, y, picked.0, picked.1);
            if d < min_dist[i] {
                min_dist[i] = d;
            }
        }
        min_dist[best_idx] = -1;
    }
    chosen
}

// ---------- 3. Мягкая релаксация Ллойда ----------

/// Nudge every seed towards the centre of the land tiles nearest to it.
///
/// A couple of Lloyd passes are enough to even out the farthest-point layout,
/// but few enough that the result keeps some randomness instead of collapsing
/// into a perfect grid. Each seed is moved to a tile of its own Voronoi region,
/// so seeds stay on land, stay distinct and never leave the border margin.
pub(super) fn lloyd_relax(
    seeds: &mut [(usize, usize)],
    land: &[(usize, usize)],
    terrain_size: usize,
    iterations: usize,
) {
    if seeds.len() <= 1 || land.is_empty() || iterations == 0 {
        return;
    }

    // Reused between iterations to avoid reallocating every pass.
    let mut assigned: Vec<Vec<(usize, usize)>> = vec![Vec::new(); seeds.len()];

    for _ in 0..iterations {
        for region in assigned.iter_mut() {
            region.clear();
        }

        // Voronoi step: every land tile is assigned to its nearest seed.
        for &tile in land {
            let mut best = 0usize;
            let mut best_dist = i32::MAX;
            for (i, &seed) in seeds.iter().enumerate() {
                let d = hex_dist(tile.0, tile.1, seed.0, seed.1);
                if d < best_dist {
                    best_dist = d;
                    best = i;
                }
            }
            assigned[best].push(tile);
        }

        // Centroid step: move each seed to the region tile closest to the
        // region centroid, but only among tiles that respect the border
        // margin. Restricting to its own region keeps seeds distinct.
        for (seed, region) in seeds.iter_mut().zip(assigned.iter()) {
            if region.is_empty() {
                continue;
            }

            let cx = region.iter().map(|&(x, _)| x as f64).sum::<f64>() / region.len() as f64;
            let cy = region.iter().map(|&(_, y)| y as f64).sum::<f64>() / region.len() as f64;

            let mut best_tile = *seed;
            let mut best_d = f64::MAX;
            for &(x, y) in region {
                if x < SEED_MARGIN
                    || y < SEED_MARGIN
                    || x + SEED_MARGIN >= terrain_size
                    || y + SEED_MARGIN >= terrain_size
                {
                    continue;
                }

                let d = (x as f64 - cx).powi(2) + (y as f64 - cy).powi(2);
                if d < best_d {
                    best_d = d;
                    best_tile = (x, y);
                }
            }
            *seed = best_tile;
        }
    }
}

/// Hex distance in offset coordinates. Returns `i32` so the sampling loop can
/// mark already chosen candidates with `-1`.
#[inline]
fn hex_dist(x1: usize, y1: usize, x2: usize, y2: usize) -> i32 {
    hex::distance(
        IVec2::new(x1 as i32, y1 as i32),
        IVec2::new(x2 as i32, y2 as i32),
    ) as i32
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lloyd_keeps_seeds_on_land_distinct_and_inside_margin() {
        let terrain_size = 12;
        let land: Vec<(usize, usize)> = (0..terrain_size)
            .flat_map(|x| (0..terrain_size).map(move |y| (x, y)))
            .collect();

        let mut seeds = vec![(4, 4), (4, 8), (8, 4), (8, 8)];
        lloyd_relax(&mut seeds, &land, terrain_size, 2);

        for &(x, y) in &seeds {
            assert!(land.contains(&(x, y)), "seed must stay on land");
            assert!(
                x >= SEED_MARGIN
                    && y >= SEED_MARGIN
                    && x + SEED_MARGIN < terrain_size
                    && y + SEED_MARGIN < terrain_size,
                "seed must stay inside the border margin"
            );
        }

        let mut unique = seeds.clone();
        unique.sort_unstable();
        unique.dedup();
        assert_eq!(unique.len(), seeds.len(), "seeds must remain distinct");
    }
}
