use bevy::asset::{AssetServer, Handle, UntypedHandle};
use bevy::platform::collections::HashMap;
use bevy::prelude::Resource;
use bevy::world_serialization::WorldAsset;

use crate::world::game_resources::data::boss::BossType;

/// Temporary loader registry for shared mini-boss models. It is folded into
/// [`RenderConfig`](crate::world::game_configs::RenderConfig) once the game
/// configs are built and is removed afterwards.
#[derive(Resource, Debug, Default, Clone)]
pub struct BossAssets {
    models: HashMap<BossType, Handle<WorldAsset>>,
}

impl BossAssets {
    pub fn load(asset_server: &AssetServer) -> Self {
        let mut assets = Self::default();
        for boss_type in BossType::ALL {
            assets.insert(boss_type, asset_server.load(boss_type.model_path()));
        }
        assets
    }

    pub fn insert(&mut self, boss_type: BossType, handle: Handle<WorldAsset>) {
        self.models.insert(boss_type, handle);
    }

    pub fn handles(&self) -> impl Iterator<Item = UntypedHandle> + '_ {
        self.models.values().map(|handle| handle.clone().untyped())
    }

    pub fn into_models(self) -> HashMap<BossType, Handle<WorldAsset>> {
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
    fn every_boss_has_model_and_preview() {
        for boss_type in BossType::ALL {
            assert_asset(boss_type.model_path());
            assert_asset(boss_type.icon_path());
        }
    }
}
