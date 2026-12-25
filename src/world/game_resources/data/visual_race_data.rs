use bevy::asset::{Handle, UntypedHandle};
use bevy::pbr::StandardMaterial;
use bevy::world_serialization::WorldAsset;

use crate::world::game_resources::data::building::BuildingType;

#[derive(Debug, Clone)]
pub struct RaceAssets {
    pub biomes: [Handle<StandardMaterial>; 3],

    pub resources: [Handle<StandardMaterial>; 7],

    /// Race-specific buildings: capital and captured city.
    pub buildings: [Handle<WorldAsset>; 2],

    pub units: [Handle<WorldAsset>; 4],
}

impl RaceAssets {
    pub fn handles(&self) -> impl Iterator<Item = UntypedHandle> {
        self.biomes
            .iter()
            .map(|h| h.clone().untyped())
            .chain(self.resources.iter().map(|h| h.clone().untyped()))
            .chain(self.buildings.iter().map(|h| h.clone().untyped()))
            .chain(self.units.iter().map(|h| h.clone().untyped()))
    }

    pub fn get_biome(&self, index: usize) -> Handle<StandardMaterial> {
        self.biomes[index].clone()
    }
    pub fn get_resource(&self, index: usize) -> Handle<StandardMaterial> {
        self.resources[index].clone()
    }
    /// Per-race model for `building_type` (`Capital` or `CapturedCity`).
    pub fn get_building(&self, building_type: BuildingType) -> Option<Handle<WorldAsset>> {
        match building_type {
            BuildingType::Capital => Some(self.buildings[0].clone()),
            BuildingType::CapturedCity => Some(self.buildings[1].clone()),
            _ => None,
        }
    }
    pub fn get_unit(&self, index: usize) -> Handle<WorldAsset> {
        self.units[index].clone()
    }
}
