use bevy::asset::{Handle, UntypedHandle};
use bevy::pbr::StandardMaterial;
use bevy::world_serialization::WorldAsset;

#[derive(Debug, Clone)]
pub struct RaceAssets {
    pub biomes: [Handle<StandardMaterial>; 4],

    pub resources: [Handle<StandardMaterial>; 7],

    pub buildings: [Handle<WorldAsset>; 9],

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
    pub fn get_building(&self, index: usize) -> Handle<WorldAsset> {
        self.buildings[index].clone()
    }
    pub fn get_unit(&self, index: usize) -> Handle<WorldAsset> {
        self.units[index].clone()
    }
}
