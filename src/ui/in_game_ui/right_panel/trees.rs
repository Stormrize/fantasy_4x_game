//! Shortcuts to the unit and building progression trees.
//!
//! These replace the two decorative circles the panel used to have. The trees
//! themselves are not implemented yet, so the buttons only exist as clear,
//! labelled placeholders that never leak clicks into the world.

use bevy::picking::Pickable;
use bevy::prelude::*;

use crate::io::startup_loading::localization_loader_plugin::Language;
use crate::ui::in_game_ui::theme;
use crate::world::game_configs::UiConfig;

const BUTTON_WIDTH: f32 = 150.0;
const BUTTON_HEIGHT: f32 = 30.0;

pub(super) fn spawn_tree_buttons(
    commands: &mut Commands,
    parent: Entity,
    ui: &UiConfig,
    language: Language,
) {
    let column = commands
        .spawn((
            Node {
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Stretch,
                row_gap: Val::Px(4.0),
                ..default()
            },
            Pickable::IGNORE,
            ChildOf(parent),
        ))
        .id();

    spawn_tree_button(
        commands,
        column,
        ui,
        language,
        "unit_tree",
        theme::GOLD_TEXT,
    );
    spawn_tree_button(
        commands,
        column,
        ui,
        language,
        "building_tree",
        theme::RES_SCIENCE,
    );
}

fn spawn_tree_button(
    commands: &mut Commands,
    parent: Entity,
    ui: &UiConfig,
    language: Language,
    key: &'static str,
    accent: Color,
) {
    let button = commands
        .spawn((
            Node {
                width: Val::Px(BUTTON_WIDTH),
                height: Val::Px(BUTTON_HEIGHT),
                flex_direction: FlexDirection::Row,
                align_items: AlignItems::Center,
                column_gap: Val::Px(8.0),
                padding: UiRect::horizontal(Val::Px(8.0)),
                border: UiRect::all(Val::Px(1.0)),
                border_radius: BorderRadius::all(Val::Px(6.0)),
                ..default()
            },
            BackgroundColor(theme::BUTTON_BG),
            BorderColor::all(theme::BORDER_SOFT),
            Pickable::default(),
            ChildOf(parent),
        ))
        .id();

    // Thin coloured marker instead of the old circle.
    commands.spawn((
        Node {
            width: Val::Px(3.0),
            height: Val::Px(16.0),
            border_radius: BorderRadius::all(Val::Px(2.0)),
            ..default()
        },
        BackgroundColor(accent),
        Pickable::IGNORE,
        ChildOf(button),
    ));

    theme::spawn_translation(commands, button, ui, language, key, 10.0, theme::TEXT);
    theme::add_hover(commands, button, theme::BUTTON_BG, theme::BUTTON_BG_HOVER);
}
