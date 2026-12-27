use bevy::asset::AssetServer;
use bevy::prelude::{
    App, AppExtStates, Commands, IntoScheduleConfigs, NextState, OnEnter, Plugin, Res, ResMut,
    Resource, States, Update, in_state,
};

use crate::io::loading_utils::all_handles_loaded;
use crate::world::game_resources::data::boss::BossType;
use crate::world::game_resources::data::building::{BuildingBranch, BuildingType};
use crate::world::game_resources::data::icons::{GATHER_ICON_PATH, Icons};
use crate::world::game_resources::data::resource::CommonKind;
use crate::world::game_resources::data::unit::UnitType;

/// Shared icons loaded at startup and later folded into
/// [`UiConfig`](crate::world::game_configs::UiConfig).
#[derive(Resource, Default, Debug)]
pub struct SharedIcons(pub Icons);

#[allow(clippy::field_reassign_with_default)]
fn load_shared_icons(asset_server: &AssetServer) -> Icons {
    let mut icons = Icons::default();
    icons.gather = asset_server.load(GATHER_ICON_PATH);

    for unit_type in UnitType::ALL {
        icons
            .units
            .insert(unit_type, asset_server.load(unit_type.icon_path()));
    }

    for building_type in BuildingType::ALL {
        if let Some(path) = building_type.icon_path() {
            icons
                .buildings
                .insert(building_type, asset_server.load(path));
        }
    }

    for boss_type in BossType::ALL {
        icons
            .bosses
            .insert(boss_type, asset_server.load(boss_type.icon_path()));
    }

    for branch in BuildingBranch::TREE_BRANCHES {
        if let Some(path) = branch.icon_path() {
            icons.branches.insert(branch, asset_server.load(path));
        }
    }

    for kind in CommonKind::ALL {
        icons
            .resources
            .insert(kind, asset_server.load(kind.icon_path()));
    }

    icons
}

fn start_loading_icons(asset_server: Res<AssetServer>, mut commands: Commands) {
    commands.insert_resource(SharedIcons(load_shared_icons(&asset_server)));
}

fn icons_loading_ready(
    asset_server: Res<AssetServer>,
    icons: Res<SharedIcons>,
    mut next_state: ResMut<NextState<IconsLoadingState>>,
) {
    if all_handles_loaded(icons.0.handles(), &asset_server) {
        println!("icons loaded");
        next_state.set(IconsLoadingState::Ready);
    }
}

// states
#[derive(States, Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum IconsLoadingState {
    #[default]
    Disabled,
    Loading,
    Ready,
}

// plugin
pub struct IconsLoader;

impl Plugin for IconsLoader {
    fn build(&self, app: &mut App) {
        app.init_state::<IconsLoadingState>()
            .add_systems(OnEnter(IconsLoadingState::Loading), start_loading_icons)
            .add_systems(
                Update,
                icons_loading_ready.run_if(in_state(IconsLoadingState::Loading)),
            );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    fn assert_asset(path: &str) {
        let full = Path::new("assets").join(path);
        assert!(full.exists(), "missing asset: {}", full.display());
    }

    #[test]
    fn shared_icons_exist() {
        assert_asset(GATHER_ICON_PATH);
        for unit_type in UnitType::ALL {
            assert_asset(unit_type.icon_path());
        }
        for building_type in BuildingType::ALL {
            if let Some(path) = building_type.icon_path() {
                assert_asset(path);
            }
        }
        for boss_type in BossType::ALL {
            assert_asset(boss_type.icon_path());
        }
        for branch in BuildingBranch::TREE_BRANCHES {
            if let Some(path) = branch.icon_path() {
                assert_asset(path);
            }
        }
        for kind in CommonKind::ALL {
            assert_asset(kind.icon_path());
        }
    }
}
