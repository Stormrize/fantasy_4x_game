//! Shared building blocks of the bottom detail pane.

use bevy::picking::Pickable;
use bevy::prelude::*;

use crate::ui::in_game_ui::theme;
use crate::world::game_configs::UiConfig;
use crate::world::ui_and_graphic_resources::in_game_ui::glossary_state::{
    GlossaryNode, GlossaryState,
};
use crate::world::ui_and_graphic_resources::localization::Language;

use super::icons::spawn_icon_slot;
use super::palette;

/// Width of the icon in a detail header.
const HEADER_ICON: f32 = 54.0;

#[allow(clippy::too_many_arguments)]
/// Page header: large icon, title and a small category line.
pub fn spawn_detail_header(
    commands: &mut Commands,
    parent: Entity,
    ui: &UiConfig,
    language: Language,
    title: impl Into<String>,
    subtitle: impl Into<String>,
    icon: Option<Handle<Image>>,
    accent: Color,
) -> Entity {
    let header = commands
        .spawn((
            Node {
                width: Val::Percent(100.0),
                flex_direction: FlexDirection::Row,
                align_items: AlignItems::Center,
                column_gap: Val::Px(12.0),
                padding: UiRect::bottom(Val::Px(8.0)),
                border: UiRect::bottom(Val::Px(1.0)),
                ..default()
            },
            BorderColor::all(palette::BORDER_SOFT),
            Pickable::IGNORE,
            ChildOf(parent),
        ))
        .id();

    spawn_icon_slot(commands, header, icon, accent, HEADER_ICON);

    let text = commands
        .spawn((
            Node {
                flex_direction: FlexDirection::Column,
                flex_grow: 1.0,
                row_gap: Val::Px(3.0),
                ..default()
            },
            Pickable::IGNORE,
            ChildOf(header),
        ))
        .id();

    theme::spawn_label(commands, text, ui, language, title, 22.0, palette::GOLD);
    theme::spawn_label(commands, text, ui, language, subtitle, 14.0, palette::MUTED);

    header
}

/// Uppercase gold section title with a hairline underneath.
pub fn spawn_section(
    commands: &mut Commands,
    parent: Entity,
    ui: &UiConfig,
    language: Language,
    key: &'static str,
) -> Entity {
    spawn_section_text(
        commands,
        parent,
        ui,
        language,
        ui.get(language, key).to_uppercase(),
    )
}

/// [`spawn_section`] with an already-resolved title (e.g. `Level II`).
pub fn spawn_section_text(
    commands: &mut Commands,
    parent: Entity,
    ui: &UiConfig,
    language: Language,
    title: impl Into<String>,
) -> Entity {
    let section = commands
        .spawn((
            Node {
                width: Val::Percent(100.0),
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(4.0),
                margin: UiRect::top(Val::Px(4.0)),
                ..default()
            },
            Pickable::IGNORE,
            ChildOf(parent),
        ))
        .id();

    theme::spawn_label(
        commands,
        section,
        ui,
        language,
        title.into().to_uppercase(),
        16.0,
        palette::GOLD,
    );
    commands.spawn((
        Node {
            width: Val::Percent(100.0),
            height: Val::Px(1.0),
            ..default()
        },
        BackgroundColor(palette::DIVIDER),
        Pickable::IGNORE,
        ChildOf(section),
    ));

    section
}

/// `Label            value` row with a large font.
pub fn spawn_stat(
    commands: &mut Commands,
    parent: Entity,
    ui: &UiConfig,
    language: Language,
    key: &'static str,
    value: impl Into<String>,
    value_color: Color,
) -> Entity {
    let row = commands
        .spawn((
            Node {
                width: Val::Percent(100.0),
                flex_direction: FlexDirection::Row,
                justify_content: JustifyContent::SpaceBetween,
                align_items: AlignItems::Center,
                column_gap: Val::Px(10.0),
                ..default()
            },
            Pickable::IGNORE,
            ChildOf(parent),
        ))
        .id();

    theme::spawn_translation(commands, row, ui, language, key, 16.0, palette::MUTED);
    theme::spawn_label(commands, row, ui, language, value, 16.0, value_color);

    row
}

/// Wrapped description resolved from a locale key.
pub fn spawn_description(
    commands: &mut Commands,
    parent: Entity,
    ui: &UiConfig,
    language: Language,
    key: &'static str,
) -> Entity {
    theme::spawn_wrapped_translation(commands, parent, ui, language, key, 15.0, palette::MUTED)
}

#[allow(clippy::too_many_arguments)]
/// Full-width clickable navigation row with an icon, title and subtitle.
pub fn spawn_nav_row(
    commands: &mut Commands,
    parent: Entity,
    ui: &UiConfig,
    language: Language,
    icon: Option<Handle<Image>>,
    accent: Color,
    title: impl Into<String>,
    subtitle: Option<String>,
    target: GlossaryNode,
) -> Entity {
    let row = commands
        .spawn((
            Node {
                width: Val::Percent(100.0),
                flex_direction: FlexDirection::Row,
                align_items: AlignItems::Center,
                column_gap: Val::Px(10.0),
                padding: UiRect::axes(Val::Px(8.0), Val::Px(6.0)),
                border: UiRect::all(Val::Px(1.0)),
                border_radius: BorderRadius::all(Val::Px(6.0)),
                ..default()
            },
            BackgroundColor(palette::ROW_BG),
            BorderColor::all(palette::BORDER_SOFT),
            Pickable::default(),
            ChildOf(parent),
        ))
        .id();

    spawn_icon_slot(commands, row, icon, accent, 30.0);

    let text = commands
        .spawn((
            Node {
                flex_direction: FlexDirection::Column,
                flex_grow: 1.0,
                row_gap: Val::Px(2.0),
                ..default()
            },
            Pickable::IGNORE,
            ChildOf(row),
        ))
        .id();
    theme::spawn_label(commands, text, ui, language, title, 17.0, palette::TEXT);
    if let Some(subtitle) = subtitle {
        theme::spawn_wrapped_text(commands, text, ui, language, subtitle, 14.0, palette::MUTED);
    }

    theme::spawn_label(commands, row, ui, language, ">", 18.0, palette::GOLD);

    theme::add_hover(commands, row, palette::ROW_BG, palette::ROW_HOVER);
    attach_reveal(commands, row, target);

    row
}

/// Small clickable chip used for cross-links such as skills or effects.
pub fn spawn_link_chip(
    commands: &mut Commands,
    parent: Entity,
    ui: &UiConfig,
    language: Language,
    text: impl Into<String>,
    accent: Color,
    target: GlossaryNode,
) -> Entity {
    let chip = commands
        .spawn((
            Node {
                flex_direction: FlexDirection::Row,
                align_items: AlignItems::Center,
                column_gap: Val::Px(7.0),
                padding: UiRect::axes(Val::Px(9.0), Val::Px(5.0)),
                border: UiRect::all(Val::Px(1.0)),
                border_radius: BorderRadius::all(Val::Px(5.0)),
                ..default()
            },
            BackgroundColor(palette::CHIP_BG),
            BorderColor::all(palette::BORDER_SOFT),
            Pickable::default(),
            ChildOf(parent),
        ))
        .id();

    commands.spawn((
        Node {
            width: Val::Px(8.0),
            height: Val::Px(8.0),
            border_radius: BorderRadius::MAX,
            ..default()
        },
        BackgroundColor(accent),
        Pickable::IGNORE,
        ChildOf(chip),
    ));
    theme::spawn_label(commands, chip, ui, language, text, 15.0, palette::TEXT);
    theme::spawn_label(commands, chip, ui, language, ">", 14.0, palette::GOLD);

    theme::add_hover(commands, chip, palette::CHIP_BG, palette::CHIP_HOVER);
    attach_reveal(commands, chip, target);

    chip
}

#[allow(clippy::too_many_arguments)]
/// One applied effect: a clickable card with the effect name and its numbers.
pub fn spawn_effect_instance(
    commands: &mut Commands,
    parent: Entity,
    ui: &UiConfig,
    language: Language,
    name: impl Into<String>,
    values: Vec<(&'static str, u16)>,
    accent: Color,
    target: GlossaryNode,
) -> Entity {
    let card = commands
        .spawn((
            Node {
                width: Val::Percent(100.0),
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(4.0),
                padding: UiRect::axes(Val::Px(9.0), Val::Px(6.0)),
                border: UiRect::all(Val::Px(1.0)),
                border_radius: BorderRadius::all(Val::Px(6.0)),
                ..default()
            },
            BackgroundColor(palette::CHIP_BG),
            BorderColor::all(palette::BORDER_SOFT),
            Pickable::default(),
            ChildOf(parent),
        ))
        .id();

    let title = commands
        .spawn((
            Node {
                width: Val::Percent(100.0),
                flex_direction: FlexDirection::Row,
                justify_content: JustifyContent::SpaceBetween,
                align_items: AlignItems::Center,
                column_gap: Val::Px(8.0),
                ..default()
            },
            Pickable::IGNORE,
            ChildOf(card),
        ))
        .id();
    theme::spawn_label(commands, title, ui, language, name, 16.0, accent);
    theme::spawn_label(commands, title, ui, language, ">", 14.0, palette::GOLD);

    if !values.is_empty() {
        let line = commands
            .spawn((
                Node {
                    width: Val::Percent(100.0),
                    flex_direction: FlexDirection::Row,
                    flex_wrap: FlexWrap::Wrap,
                    column_gap: Val::Px(10.0),
                    row_gap: Val::Px(2.0),
                    ..default()
                },
                Pickable::IGNORE,
                ChildOf(card),
            ))
            .id();

        for (key, value) in values {
            let label = format!("{} {value}", ui.get(language, key));
            theme::spawn_label(commands, line, ui, language, label, 14.0, palette::MUTED);
        }
    }

    theme::add_hover(commands, card, palette::CHIP_BG, palette::CHIP_HOVER);
    attach_reveal(commands, card, target);

    card
}

/// Placeholder text for an empty list.
pub fn spawn_muted_translation(
    commands: &mut Commands,
    parent: Entity,
    ui: &UiConfig,
    language: Language,
    key: &'static str,
) -> Entity {
    theme::spawn_translation(commands, parent, ui, language, key, 15.0, palette::MUTED)
}

/// Attaches a click that selects `target` and reveals it in the tree.
pub fn attach_reveal(commands: &mut Commands, entity: Entity, target: GlossaryNode) {
    commands.entity(entity).observe(
        move |mut click: On<PointerClick>, mut state: ResMut<GlossaryState>| {
            click.propagate(false);
            state.reveal(target.clone());
        },
    );
}
