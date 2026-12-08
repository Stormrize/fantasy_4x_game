use noise::{NoiseFn, Perlin};
use voronoice::Point;

use crate::core_rust::generation::{
    races_generation::capitals_generation::{CapitalsPos, PlayerInfluenceCell, PlayerInfluenceMap},
    terrain_generator::PerlinPlaceholder,
};
use crate::world::game_configs::GenerationConfig;

impl PlayerInfluenceMap {
    pub fn voronoi_diagram_for_players(
        config: &GenerationConfig,
        player_terrain_data: &CapitalsPos,
        perlin_placeholder: &PerlinPlaceholder,
    ) -> PlayerInfluenceMap {
        let terrain_size = config.terrain_size;

        if player_terrain_data.data.is_empty() {
            return PlayerInfluenceMap { cells: Vec::new() };
        }

        let sites = player_terrain_data
            .data
            .iter()
            .map(|(_, coord)| Point {
                x: coord.0 as f64,
                y: coord.1 as f64,
            })
            .collect::<Vec<_>>();

        let mut cells = player_terrain_data
            .data
            .iter()
            .map(|((id, race), coord)| PlayerInfluenceCell {
                id: *id,
                player_race: race.clone(),
                capital: *coord,
                tile_indices: Vec::new(),
            })
            .collect::<Vec<_>>();

        let noise_scale = config.noise_scale as f64;
        let noise_strength = config.noise_strength as f64;

        for row in 0..terrain_size {
            for col in 0..terrain_size {
                let capital_index = nearest_capital_index_noisy(
                    row,
                    col,
                    &sites,
                    &perlin_placeholder.perlin_main,
                    noise_scale,
                    noise_strength,
                );
                let tile_index = row * terrain_size + col;

                cells[capital_index].tile_indices.push(tile_index);
            }
        }

        PlayerInfluenceMap { cells }
    }
}

fn nearest_capital_index_noisy(
    row: usize,
    col: usize,
    sites: &[Point],
    perlin: &Perlin,
    noise_scale: f64,
    noise_strength: f64,
) -> usize {
    let x = row as f64;
    let y = col as f64;

    let dx = perlin.get([x * noise_scale, y * noise_scale, 0.0]) * noise_strength;
    let dy = perlin.get([x * noise_scale, y * noise_scale, 100.0]) * noise_strength;

    let noisy_x = x + dx;
    let noisy_y = y + dy;

    sites
        .iter()
        .enumerate()
        .min_by(|(_, a), (_, b)| {
            let distance_a = squared_distance(noisy_x, noisy_y, a.x, a.y);
            let distance_b = squared_distance(noisy_x, noisy_y, b.x, b.y);

            distance_a.total_cmp(&distance_b)
        })
        .map(|(index, _)| index)
        .expect("voronoi sites should not be empty")
}

#[inline]
fn squared_distance(ax: f64, ay: f64, bx: f64, by: f64) -> f64 {
    let dx = ax - bx;
    let dy = ay - by;

    dx * dx + dy * dy
}
