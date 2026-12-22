use bevy::app::{App, Plugin};
use bevy::prelude::OnEnter;

use crate::app::AppState;
use crate::ui::first_loading_screen::spawn_loading_screen::spawn_loading_screen;

mod spawn_loading_screen;

pub(super) struct LoadingScreen;

impl Plugin for LoadingScreen {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(AppState::InitialAssetLoading), spawn_loading_screen);
    }
}
