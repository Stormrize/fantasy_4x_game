//! Builds one circular action button and handles clicks on it.
//!
//! Icons are placeholders for now: every circle shows a UI glyph on a coloured
//! background. When real art is ready, replace [`action_visual`] with a lookup
//! in `UiConfig` and spawn an `ImageNode` instead of the glyph — the click and
//! animation code does not change.

use bevy::picking::Pickable;
use bevy::prelude::*;

use crate::ui::in_game_ui::theme;
use crate::world::game_configs::UiConfig;
use crate::world::ui_and_graphic_resources::in_game_ui::overhead_state::{
    OverheadAction, OverheadPopup, OverheadUiState, SelectedTarget,
};
use crate::world::ui_and_graphic_resources::localization::Language;

use super::layout::{
    BUTTON_SIZE, BUTTON_TOP, MENU_WIDTH, POP_DURATION_SECS, POP_STAGGER_SECS, arc_offset,
};

/// A circle in the overhead menu, bound to the action it triggers.
#[derive(Component, Clone, Copy)]
pub(crate) struct OverheadActionButton {
    pub action: OverheadAction,
    pub target: SelectedTarget,
}

/// Drives the staggered pop animation of one circle.
#[derive(Component)]
pub(crate) struct OverheadButtonAnim {
    /// Seconds to wait before this circle starts appearing.
    pub delay: f32,
    /// How long the pop itself takes.
    pub duration: f32,
    /// Time accumulated since the button was spawned.
    pub elapsed: f32,
}

impl OverheadButtonAnim {
    fn new(index: usize) -> Self {
        Self {
            delay: index as f32 * POP_STAGGER_SECS,
            duration: POP_DURATION_SECS,
            elapsed: 0.0,
        }
    }
}

#[allow(clippy::too_many_arguments)]
pub(super) fn spawn_action_button(
    commands: &mut Commands,
    parent: Entity,
    ui: &UiConfig,
    language: Language,
    action: OverheadAction,
    target: SelectedTarget,
    index: usize,
    count: usize,
) {
    let offset = arc_offset(index, count);
    let visual = action_visual(action);

    let button = commands
        .spawn((
            OverheadActionButton { action, target },
            OverheadButtonAnim::new(index),
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(MENU_WIDTH * 0.5 + offset.x - BUTTON_SIZE * 0.5),
                top: Val::Px(BUTTON_TOP + offset.y),
                width: Val::Px(BUTTON_SIZE),
                height: Val::Px(BUTTON_SIZE),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                border: UiRect::all(Val::Px(2.0)),
                border_radius: BorderRadius::MAX,
                ..default()
            },
            UiTransform {
                scale: Vec2::ZERO,
                ..default()
            },
            Visibility::Hidden,
            BackgroundColor(visual.background),
            BorderColor::all(visual.border),
            Pickable::default(),
            ChildOf(parent),
        ))
        .id();

    let glyph = theme::spawn_label(
        commands,
        button,
        ui,
        language,
        visual.glyph,
        20.0,
        visual.ink,
    );
    // The glyph must never swallow the click meant for the circle.
    commands.entity(glyph).insert(Pickable::IGNORE);

    theme::add_hover(commands, button, visual.background, visual.background_hover);
    commands.entity(button).observe(on_action_click);
}

fn on_action_click(
    mut click: On<PointerClick>,
    buttons: Query<&OverheadActionButton>,
    mut state: ResMut<OverheadUiState>,
) {
    click.propagate(false);

    let Ok(button) = buttons.get(click.entity) else {
        return;
    };

    state.popup = Some(if button.action.needs_confirmation() {
        OverheadPopup::Confirm {
            action: button.action,
            target: button.target,
        }
    } else {
        OverheadPopup::Info {
            target: button.target,
        }
    });
}

/// Placeholder look of an action. Move colours and glyphs here when the menu
/// needs a different visual language.
struct ActionVisual {
    glyph: &'static str,
    background: Color,
    background_hover: Color,
    border: Color,
    ink: Color,
}

fn action_visual(action: OverheadAction) -> ActionVisual {
    match action {
        OverheadAction::Info => ActionVisual {
            glyph: "i",
            background: theme::SLOT_BG,
            background_hover: theme::BUTTON_BG_HOVER,
            border: theme::BORDER_SOFT,
            ink: theme::GOLD_TEXT,
        },
        OverheadAction::Upgrade => ActionVisual {
            glyph: "^",
            background: theme::BUTTON_BG,
            background_hover: theme::BUTTON_BG_HOVER,
            border: theme::BORDER,
            ink: theme::GOLD_TEXT,
        },
        OverheadAction::Delete => ActionVisual {
            glyph: "x",
            background: theme::PRIMARY_BG,
            background_hover: theme::PRIMARY_BG_HOVER,
            border: theme::BORDER,
            ink: theme::TEXT,
        },
    }
}
