use crate::world::game_resources::data::resource::CommonResource;
use bevy::prelude::Resource;
use serde::Deserialize;

#[derive(Resource, Deserialize, Debug)]
pub struct ResourceMap {
    pub map: Vec<Option<CommonResource>>,
    pub size: usize,
}

impl ResourceMap {
    #[inline]
    pub fn get(&self, row: usize, col: usize) -> Option<&CommonResource> {
        debug_assert!(row < self.size);
        debug_assert!(col < self.size);

        self.map[row * self.size + col].as_ref()
    }

    pub fn is_some(&self, row: usize, col: usize) -> bool {
        self.map[row * self.size + col].is_some()
    }

    pub fn set(&mut self, row: usize, col: usize, resource: Option<CommonResource>) {
        debug_assert!(row < self.size);
        debug_assert!(col < self.size);
        self.map[row * self.size + col] = resource;
    }
}
