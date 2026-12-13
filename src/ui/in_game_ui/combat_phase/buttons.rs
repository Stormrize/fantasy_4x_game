//! Buttons used by the combat command bar.

use bevy::picking::Pickable;
use bevy::prelude::*;

use crate::io::startup_loading::localization_loader_plugin::Language;
use crate::ui::in_game_ui::theme;
use crate::world::game_configs::UiConfig;

/// A wide, easy-to-hit button. `label` is a localization key (literals such as
/// `"|<"` resolve to themselves), so the text follows language changes.
///
/// The caller attaches the click behavior.
pub(super) fn spawn_combat_button(
    commands: &mut Commands,
    parent: Entity,
    ui: &UiConfig,
    language: Language,
    label: &'static str,
) -> Entity {
    let button = commands
        .spawn((
            Node {
                height: Val::Percent(60.0),
                aspect_ratio: Some(1.0),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                border: UiRect::all(Val::Px(1.0)),
                border_radius: BorderRadius::all(Val::Px(8.0)),
                ..default()
            },
            BackgroundColor(theme::BUTTON_BG),
            BorderColor::all(theme::BORDER_SOFT),
            Pickable::default(),
            ChildOf(parent),
        ))
        .id();

    theme::spawn_translation(commands, button, ui, language, label, 20.0, theme::TEXT);
    theme::add_hover(commands, button, theme::BUTTON_BG, theme::BUTTON_BG_HOVER);

    button
}
