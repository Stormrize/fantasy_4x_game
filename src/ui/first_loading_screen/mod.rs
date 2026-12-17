use bevy::app::{App, Plugin, Update};
use bevy::ecs::observer::On;
use bevy::ecs::system::Commands;
use bevy::prelude::{Event, IntoScheduleConfigs, NextState, OnEnter, Res, ResMut, State, in_state};

use crate::app_state::AppState;
use crate::io::startup_loading::buildings_data_loader_plugin::{
    BuildingsDataLoadingState, RacesBuildingsData,
};
use crate::io::startup_loading::fonts_loader_plugin::{Fonts, FontsLoadingState};
use crate::io::startup_loading::localization_loader_plugin::{Localization, LocalizationState};
use crate::io::startup_loading::ui_assets_loader_plugin::{RaceLoadingState, RacesUiData};
use crate::io::startup_loading::units_data_loader_plugin::{RacesUnitsData, UnitsDataLoadingState};
use crate::ui::first_loading_screen::spawn_loading_screen::spawn_loading_screen;
use crate::world::game_configs::UiConfig;

mod spawn_loading_screen;
pub(super) struct InitialLoader;

/// Fired once every startup registry finished loading, to fold them into
/// [`UiConfig`] before the main menu opens.
#[derive(Event)]
struct BuildUiConfig;

impl Plugin for InitialLoader {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(AppState::InitialAssetLoading), spawn_loading_screen)
            .add_systems(
                Update,
                try_enter_main_menu.run_if(in_state(AppState::InitialAssetLoading)),
            )
            .add_observer(build_ui_config);
    }
}

fn try_enter_main_menu(
    race_loading_state: Res<State<RaceLoadingState>>,
    localization_state: Res<State<LocalizationState>>,
    fonts_loading_state: Res<State<FontsLoadingState>>,
    units_loading_state: Res<State<UnitsDataLoadingState>>,
    buildings_loading_state: Res<State<BuildingsDataLoadingState>>,
    mut next_state: ResMut<NextState<AppState>>,
    mut commands: Commands,
) {
    let races_ready = *race_loading_state.get() == RaceLoadingState::Ready;
    let localization_ready = *localization_state.get() == LocalizationState::Ready;
    let fonts_ready = *fonts_loading_state.get() == FontsLoadingState::Ready;
    let units_ready = *units_loading_state.get() == UnitsDataLoadingState::Ready;
    let buildings_ready = *buildings_loading_state.get() == BuildingsDataLoadingState::Ready;

    if !(races_ready && localization_ready && fonts_ready && units_ready && buildings_ready) {
        return;
    }

    commands.trigger(BuildUiConfig);
    println!("Loaded all handles fist_loading_screen");
    next_state.set(AppState::MainMenu);
}

/// Folds the startup loading registries into a single [`UiConfig`] resource,
/// the one place every UI system (and in-game setup) reads from.
fn build_ui_config(
    _event: On<BuildUiConfig>,
    races: ResMut<RacesUiData>,
    units: ResMut<RacesUnitsData>,
    buildings: ResMut<RacesBuildingsData>,
    localization: ResMut<Localization>,
    fonts: ResMut<Fonts>,
    mut commands: Commands,
) {
    let ui_config = fold_ui_config(races, units, buildings, localization, fonts);
    insert_ui_config(ui_config, &mut commands);
}

/// Takes every registry's contents and combines them into [`UiConfig`].
fn fold_ui_config(
    mut races: ResMut<RacesUiData>,
    mut units: ResMut<RacesUnitsData>,
    mut buildings: ResMut<RacesBuildingsData>,
    mut localization: ResMut<Localization>,
    mut fonts: ResMut<Fonts>,
) -> UiConfig {
    let races_data = std::mem::take(&mut races.races_data);
    let units_data = std::mem::take(&mut units.0);
    let buildings_data = std::mem::take(&mut buildings.0);
    let localization = std::mem::take(&mut *localization);
    let fonts = std::mem::take(&mut *fonts);

    UiConfig::new(
        // note it must be changed to not default value
        None,
        races_data,
        units_data,
        buildings_data,
        localization,
        fonts,
    )
}

/// Publishes [`UiConfig`] and drops the registries it consumed.
fn insert_ui_config(ui_config: UiConfig, commands: &mut Commands) {
    commands.insert_resource(ui_config);
    commands.remove_resource::<RacesUiData>();
    commands.remove_resource::<RacesUnitsData>();
    commands.remove_resource::<RacesBuildingsData>();
    commands.remove_resource::<Localization>();
    commands.remove_resource::<Fonts>();
}
