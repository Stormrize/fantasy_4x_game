use bevy::app::{App, Plugin, Update};
use bevy::ecs::system::Commands;
use bevy::prelude::{IntoScheduleConfigs, NextState, OnEnter, Res, ResMut, State, in_state};

use crate::app_state::AppState;
use crate::io::startup_loading::fonts_loader_plugin::{Fonts, FontsLoadingState};
use crate::io::startup_loading::localization_loader_plugin::{Localization, LocalizationState};
use crate::io::startup_loading::ui_assets_loader_plugin::{RaceLoadingState, RacesUiData};
use crate::ui::fist_loading_screen::spawn_loading_screen::spawn_loading_screen;
use crate::world::game_configs::UiConfig;

mod spawn_loading_screen;
pub(super) struct InitialLoader;

impl Plugin for InitialLoader {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(AppState::InitialAssetLoading), spawn_loading_screen)
            .add_systems(
                Update,
                try_enter_main_menu.run_if(in_state(AppState::InitialAssetLoading)),
            );
    }
}

fn try_enter_main_menu(
    race_loading_state: Res<State<RaceLoadingState>>,
    localization_state: Res<State<LocalizationState>>,
    fonts_loading_state: Res<State<FontsLoadingState>>,
    mut next_state: ResMut<NextState<AppState>>,
    races: Option<ResMut<RacesUiData>>,
    localization: Option<ResMut<Localization>>,
    fonts: Option<ResMut<Fonts>>,
    mut commands: Commands,
) {
    let races_ready = *race_loading_state.get() == RaceLoadingState::Ready;
    let localization_ready = *localization_state.get() == LocalizationState::Ready;
    let fonts_ready = *fonts_loading_state.get() == FontsLoadingState::Ready;

    if !(races_ready && localization_ready && fonts_ready) {
        return;
    }

    // The loading states guarantee the registries are present by now.
    let (Some(races), Some(localization), Some(fonts)) = (races, localization, fonts) else {
        return;
    };

    build_ui_config(races, localization, fonts, &mut commands);
    println!("Loaded all handles fist_loading_screen");
    next_state.set(AppState::MainMenu);
}

/// Folds the three startup loading registries into a single [`UiConfig`]
/// resource, the one place every UI system reads from.
fn build_ui_config(
    mut races: ResMut<RacesUiData>,
    mut localization: ResMut<Localization>,
    mut fonts: ResMut<Fonts>,
    commands: &mut Commands,
) {
    let ui_config = UiConfig {
        races_data: std::mem::take(&mut races.races_data),
        localization: std::mem::take(&mut *localization),
        fonts: std::mem::take(&mut *fonts),
    };

    commands.insert_resource(ui_config);
    commands.remove_resource::<RacesUiData>();
    commands.remove_resource::<Localization>();
    commands.remove_resource::<Fonts>();
}
