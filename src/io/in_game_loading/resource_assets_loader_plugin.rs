use bevy::asset::{AssetServer, Handle, UntypedHandle};
use bevy::platform::collections::HashMap;
use bevy::prelude::Resource;
use bevy::world_serialization::WorldAsset;

use crate::world::game_resources::data::resource::CommonKind;

/// Temporary loader registry for shared common-resource models. It is folded
/// into [`RenderConfig`](crate::world::game_configs::RenderConfig) once the game
/// configs are built and is removed afterwards.
#[derive(Resource, Debug, Default, Clone)]
pub struct ResourceAssets {
    models: HashMap<CommonKind, Handle<WorldAsset>>,
}

impl ResourceAssets {
    pub fn load(asset_server: &AssetServer) -> Self {
        let mut assets = Self::default();
        for kind in CommonKind::ALL {
            assets.insert(kind, asset_server.load(kind.model_path()));
        }
        assets
    }

    pub fn insert(&mut self, kind: CommonKind, handle: Handle<WorldAsset>) {
        self.models.insert(kind, handle);
    }

    pub fn handles(&self) -> impl Iterator<Item = UntypedHandle> + '_ {
        self.models.values().map(|handle| handle.clone().untyped())
    }

    pub fn into_models(self) -> HashMap<CommonKind, Handle<WorldAsset>> {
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
    fn shared_resource_models_exist() {
        for kind in CommonKind::ALL {
            assert_asset(kind.model_path());
            assert_asset(kind.icon_path());
        }
    }
}
