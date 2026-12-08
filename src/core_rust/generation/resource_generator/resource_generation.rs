use rand::{RngExt, SeedableRng, seq::SliceRandom};
use rand_chacha::ChaCha8Rng;

use crate::{
    core_rust::generation::races_generation::generate_cities::BuildingMapNoBevy,
    world::{
        game_configs::GenerationConfig,
        game_resources::{
            data::{
                biome::BiomeType,
                resource::{CommonKind, CommonResource, RareKind, RareResource, ResourceType},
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
    pub const COMMON: usize = 3;
}

pub struct RareSpawn;

impl RareSpawn {
    pub const TILES_PER_RESOURCE: usize = 20;
    pub const MAX_TOTAL: usize = 16;
    pub const MIN_DISTANCE: usize = 8;
}

impl ResourceMap {
    pub fn new(
        config: &GenerationConfig,
        terrain: &TerrainMap,
        buildings: &BuildingMapNoBevy,
    ) -> Self {
        let mut rng = ChaCha8Rng::seed_from_u64(config.seed as u64);
        let size = config.terrain_size;
        let mut map: Vec<Option<ResourceType>> = vec![None; size * size];

        // First the common ones (the order of calls matters for seed determinism),
        // then the rare ones: they do not alter the layout of the common ones.
        generate_common(&mut map, terrain, buildings, size, &mut rng);
        generate_rare(&mut map, terrain, buildings, size, &mut rng);

        Self { map, size }
    }
}

// Common: food / gold / science per biome

fn generate_common(
    map: &mut [Option<ResourceType>],
    terrain: &TerrainMap,
    buildings: &BuildingMapNoBevy,
    size: usize,
    rng: &mut ChaCha8Rng,
) {
    let mut windows: [Vec<(usize, usize)>; CommonKind::ALL.len()] = Default::default();

    for row in 0..size {
        for col in 0..size {
            let Some(kind) = common_kind_for_biome(terrain.get_biome_type(row, col)) else {
                continue;
            };

            let window = &mut windows[kind.index()];
            window.push((row, col));

            if window.len() == ResourceWindow::COMMON {
                place_common(map, terrain, buildings, size, window, rng);
                window.clear();
            }
        }
    }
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
    map: &mut [Option<ResourceType>],
    terrain: &TerrainMap,
    buildings: &BuildingMapNoBevy,
    size: usize,
    window: &mut [(usize, usize)],
    rng: &mut ChaCha8Rng,
) {
    window.shuffle(rng);

    let Some((row, col)) = window
        .iter()
        .copied()
        .find(|&(row, col)| !buildings.is_some(row, col))
    else {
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

    map[row * size + col] = Some(ResourceType::Common(CommonResource {
        kind,
        amount,
        owner_id: Some(biome.id),
        owner_race: biome.owner_race.clone(),
    }));
}

// Rare: scrolls

fn generate_rare(
    map: &mut [Option<ResourceType>],
    terrain: &TerrainMap,
    buildings: &BuildingMapNoBevy,
    size: usize,
    rng: &mut ChaCha8Rng,
) {
    // 1. Candidates: land without resources. Start with neutral territories
    //    (outside of player biomes) so that scrolls encourage exploration.
    let mut land_count = 0;
    let mut candidates = Vec::new();

    for row in 0..size {
        for col in 0..size {
            if terrain.get_biome(row, col).is_none() {
                continue;
            }
            if buildings.is_some(row, col) {
                continue;
            }
            land_count += 1;

            if map[row * size + col].is_some() {
                continue;
            }
            candidates.push((row, col));
        }
    }

    // 2. Total amount: proportional to the dry matter, but not exceeding the upper limit.
    let target = (land_count / RareSpawn::TILES_PER_RESOURCE).clamp(1, RareSpawn::MAX_TOTAL);

    // 3. Deterministic shuffling (Fisher–Yates).

    for i in (1..candidates.len()).rev() {
        let j = rng.random_range(0..=i);
        candidates.swap(i, j);
    }

    // 4. Take candidates one by one, skipping those that are too close to the ones already selected.
    let mut placed: Vec<(usize, usize)> = Vec::new();

    for (row, col) in candidates {
        if placed.len() >= target {
            break;
        }
        let too_close = placed.iter().any(|&(r, c)| {
            hex::distance(
                IVec2::new(row as i32, col as i32),
                IVec2::new(r as i32, c as i32),
            ) < RareSpawn::MIN_DISTANCE as u16
        });
        if too_close {
            continue;
        }

        let kind = pick_rare_kind(rng);
        let power = rare_power(kind, row, col, size);

        let Some(biome) = terrain.get_biome(row, col) else {
            continue;
        };
        let owner_race = biome.owner_race.clone();

        map[row * size + col] = Some(ResourceType::Rare(RareResource {
            kind,
            power,
            owner_race,
        }));
        placed.push((row, col));
    }
}

fn pick_rare_kind(rng: &mut ChaCha8Rng) -> RareKind {
    let total: u32 = RareKind::ALL.iter().map(|k| k.weight()).sum();
    let mut roll = rng.random_range(0..total);

    for kind in RareKind::ALL {
        if roll < kind.weight() {
            return kind;
        }
        roll -= kind.weight();
    }
    RareKind::ALL[0]
}

/// The center of the map is considered a contested zone: scrolls are twice as powerful there.
fn rare_power(kind: RareKind, row: usize, col: usize, size: usize) -> u32 {
    let center = size / 2;
    let dist = hex::distance(
        IVec2::new(row as i32, col as i32),
        IVec2::new(center as i32, center as i32),
    ) as usize;
    let bonus = if dist < size / 4 { 2 } else { 1 };
    kind.base_power() * bonus
}
