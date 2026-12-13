//! Layout of the combat command bar.
//!
//! The skill selection and the simulate button live in the persistent
//! right-hand panel, so the combat bar only keeps the planning helpers:
//!
//! ```text
//! |<  <  >  >|
//! ```

use bevy::picking::Pickable;
use bevy::prelude::*;

use crate::app_state::AppState;
use crate::io::startup_loading::localization_loader_plugin::Language;
use crate::ui::in_game_ui::theme;
use crate::world::game_configs::UiConfig;
use crate::world::ui_and_graphic_resources::in_game_ui::hud_ui_state::HudPart;

use super::army_nav::spawn_army_nav_buttons;
use super::help_panel::spawn_help_panel;

pub(crate) fn spawn_combat_bar(commands: &mut Commands, ui: &UiConfig, language: Language) {
    let bar = spawn_bar_root(commands);

    spawn_army_nav_buttons(commands, bar, ui, language);

    spawn_help_panel(commands, ui, language);
}

fn spawn_bar_root(commands: &mut Commands) -> Entity {
    commands
        .spawn((
            HudPart::CombatBar,
            Node {
                position_type: PositionType::Absolute,
                left: Val::Percent(27.5),
                right: Val::Percent(30.0),
                bottom: Val::Percent(1.2),
                width: Val::Percent(35.0),
                height: Val::Percent(16.0),
                display: Display::None,
                flex_direction: FlexDirection::Row,
                flex_wrap: FlexWrap::Wrap,
                justify_content: JustifyContent::SpaceAround,
                align_items: AlignItems::Center,
                column_gap: Val::Px(8.0),
                row_gap: Val::Px(8.0),
                padding: UiRect::all(Val::Px(10.0)),
                border: UiRect::all(Val::Px(1.0)),
                border_radius: BorderRadius::all(Val::Px(12.0)),
                ..default()
            },
            BackgroundColor(theme::PANEL_BG),
            BorderColor::all(theme::BORDER),
            Pickable::default(),
            GlobalZIndex(12),
            DespawnOnExit(AppState::InGameRenderer),
        ))
        .id()
}
