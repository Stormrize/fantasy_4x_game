use bevy::asset::{AssetServer, Handle, UntypedHandle};
use bevy::platform::collections::HashMap;
use bevy::prelude::Resource;
use bevy::world_serialization::WorldAsset;

use crate::world::game_resources::data::building::BuildingType;

/// Temporary loader registry for shared building models. It is folded into
/// [`RenderConfig`](crate::world::game_configs::RenderConfig) once the game
/// configs are built and is removed afterwards.
#[derive(Resource, Debug, Default, Clone)]
pub struct BuildingAssets {
    models: HashMap<BuildingType, Handle<WorldAsset>>,
}

impl BuildingAssets {
    pub fn load(asset_server: &AssetServer) -> Self {
        let mut assets = Self::default();
        for building_type in BuildingType::ALL {
            if let Some(path) = building_type.shared_model_path() {
                assets.insert(building_type, asset_server.load(path));
            }
        }
        assets
    }

    pub fn insert(&mut self, building_type: BuildingType, handle: Handle<WorldAsset>) {
        self.models.insert(building_type, handle);
    }

    pub fn handles(&self) -> impl Iterator<Item = UntypedHandle> + '_ {
        self.models.values().map(|handle| handle.clone().untyped())
    }

    pub fn into_models(self) -> HashMap<BuildingType, Handle<WorldAsset>> {
        self.models
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    fn assert_asset(path: &str) {
        let file = path.split('#').next().unwrap_or(path);
        let full = Path::new("assets").join(file);
        assert!(full.exists(), "missing asset: {}", full.display());
    }

    #[test]
    fn shared_building_models_exist() {
        for building_type in BuildingType::ALL {
            if let Some(path) = building_type.shared_model_path() {
                assert_asset(path);
            }
        }
    }
}
