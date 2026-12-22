use bevy::camera::Camera2d;
use bevy::prelude::{Camera, ClearColorConfig, Commands, default};
use bevy::state::state_scoped::DespawnOnExit;

use crate::app::AppState;

pub(super) fn spawn_loading_screen(mut commands: Commands) {
    commands.spawn((
        Camera2d,
        Camera {
            order: 1,
            clear_color: ClearColorConfig::None,
            ..default()
        },
        DespawnOnExit(AppState::InGameAssetLoading),
    ));
}
