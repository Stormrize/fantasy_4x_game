use crate::world::game_resources::data::biome::{Biome, BiomeType};
use bevy::prelude::Resource;
use serde::Deserialize;

#[derive(Resource, Deserialize, Debug)]
pub struct TerrainMap {
    pub map: Vec<Option<Biome>>,
    pub size: usize,
}

impl TerrainMap {
    #[inline]
    pub fn get_biome(&self, row: usize, col: usize) -> Option<&Biome> {
        debug_assert!(col < self.size);
        debug_assert!(row < self.size);

        self.map[row * self.size + col].as_ref()
    }

    #[inline]
    pub fn get_biome_type(&self, row: usize, col: usize) -> Option<BiomeType> {
        debug_assert!(col < self.size);
        debug_assert!(row < self.size);

        let maybe_biome = self.map[row * self.size + col].as_ref();

        maybe_biome.map(|biome| biome.biome_type)
    }
}
