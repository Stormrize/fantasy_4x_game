//! Icon slots for tree rows and detail headers.
//!
//! A slot shows the real game icon when the race manifest provides one and a
//! coloured placeholder otherwise. The placeholder keeps the layout stable, so
//! real icons and idle animations can be dropped in later without moving
//! anything around.

use bevy::picking::Pickable;
use bevy::prelude::*;

use super::palette;

/// Marks every icon rendered by the codex. Reserved for future idle/hover
/// animations.
#[derive(Component)]
pub struct GlossaryIcon;

/// Spawns a square icon. When `image` is `None`, a tinted placeholder dot is
/// drawn instead.
pub fn spawn_icon_slot(
    commands: &mut Commands,
    parent: Entity,
    image: Option<Handle<Image>>,
    accent: Color,
    size: f32,
) -> Entity {
    let slot = commands
        .spawn((
            GlossaryIcon,
            Node {
                width: Val::Px(size),
                height: Val::Px(size),
                min_width: Val::Px(size),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                border: UiRect::all(Val::Px(1.0)),
                border_radius: BorderRadius::all(Val::Px(size * 0.18)),
                overflow: Overflow::clip(),
                ..default()
            },
            BackgroundColor(palette::ICON_BG),
            BorderColor::all(palette::BORDER_SOFT),
            Pickable::IGNORE,
            ChildOf(parent),
        ))
        .id();

    if let Some(image) = image {
        commands
            .entity(slot)
            .insert(ImageNode { image, ..default() });
    } else {
        commands.spawn((
            Node {
                width: Val::Px(size * 0.34),
                height: Val::Px(size * 0.34),
                border_radius: BorderRadius::MAX,
                ..default()
            },
            BackgroundColor(accent),
            Pickable::IGNORE,
            ChildOf(slot),
        ));
    }

    slot
}
