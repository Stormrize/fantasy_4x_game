//! The big action button in the right-hand command panel.
//!
//! Outside combat it ends the turn; during combat planning it simulates the
//! planned round. The caption follows the phase.

use bevy::prelude::*;

use crate::game::events::action_messages::Action;
use crate::game::game_logic_plugin::combat::integration::ResolveCombat;
use crate::io::startup_loading::localization_loader_plugin::Language;
use crate::ui::in_game_ui::theme;
use crate::world::game_configs::GameLogicConfig;
use crate::world::game_configs::UiConfig;
use crate::world::turn_manager::TurnManager;
use crate::world::ui_and_graphic_resources::in_game_ui::hud_ui_state::HudPart;

/// Caption shown on the button; `sync_end_turn_caption` swaps them per phase.
#[derive(Component, Clone, Copy, PartialEq, Eq)]
pub(crate) enum EndTurnCaption {
    EndTurn,
    Simulate,
}

pub(super) fn spawn_end_turn_button(
    commands: &mut Commands,
    parent: Entity,
    ui: &UiConfig,
    language: Language,
    game_logic_config: &GameLogicConfig,
) {
    let next_turn = commands
        .spawn((
            HudPart::EndTurn,
            Node {
                width: Val::Auto,
                height: Val::Percent(90.0),
                aspect_ratio: Some(1.0),
                flex_direction: FlexDirection::Column,
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                border: UiRect::all(Val::Px(2.0)),
                border_radius: BorderRadius::MAX,
                ..default()
            },
            BackgroundColor(theme::PRIMARY_BG),
            BorderColor::all(theme::BORDER),
            Pickable::default(),
            ChildOf(parent),
        ))
        .id();

    theme::spawn_label(commands, next_turn, ui, language, ">", 26.0, theme::TEXT);
    spawn_caption(
        commands,
        next_turn,
        ui,
        language,
        EndTurnCaption::Simulate,
        "simulate_step",
    );
    spawn_caption(
        commands,
        next_turn,
        ui,
        language,
        EndTurnCaption::EndTurn,
        "end_turn",
    );

    theme::add_hover(
        commands,
        next_turn,
        theme::PRIMARY_BG,
        theme::PRIMARY_BG_HOVER,
    );

    let local_player = game_logic_config.player;
    commands.entity(next_turn).observe(
        move |mut click: On<PointerClick>,
              mut action: MessageWriter<Action>,
              mut resolve: MessageWriter<ResolveCombat>,
              turn_manager: Res<TurnManager>| {
            click.propagate(false);
            if turn_manager.phase.is_player() {
                action.write(Action::EndTurn {
                    player: local_player,
                });
            } else if turn_manager.phase.is_combat_planning() {
                resolve.write(ResolveCombat);
            }
        },
    );
}

fn spawn_caption(
    commands: &mut Commands,
    parent: Entity,
    ui: &UiConfig,
    language: Language,
    caption: EndTurnCaption,
    key: &'static str,
) {
    let text = theme::spawn_translation(commands, parent, ui, language, key, 8.0, theme::MUTED);
    let display = if caption == EndTurnCaption::Simulate {
        Display::None
    } else {
        Display::Flex
    };
    commands.entity(text).insert((
        caption,
        Node {
            display,
            ..default()
        },
    ));
}

/// Shows "next turn" outside combat and "simulate step" during combat.
pub(crate) fn sync_end_turn_caption(
    turn_manager: Res<TurnManager>,
    mut captions: Query<(&EndTurnCaption, &mut Node)>,
) {
    let in_combat = turn_manager.phase.is_combat();

    for (caption, mut node) in &mut captions {
        let visible = match caption {
            EndTurnCaption::EndTurn => !in_combat,
            EndTurnCaption::Simulate => in_combat,
        };
        let wanted = if visible {
            Display::Flex
        } else {
            Display::None
        };
        if node.display != wanted {
            node.display = wanted;
        }
    }
}
