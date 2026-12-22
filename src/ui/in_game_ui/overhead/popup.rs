//! Centered modals opened from the overhead menu.
//!
//! Both modals are rebuilt from state: [`sync_popup`] despawns the previous
//! `PopupRoot` and spawns a fresh one whenever [`OverheadUiState`] changes. The
//! info modal reads live ECS data through [`InfoContext`], while the
//! confirmation modal only forwards an [`Action`] after the player confirms.

use bevy::picking::Pickable;
use bevy::prelude::*;
use bevy_persistent::Persistent;

use crate::app::AppState;
use crate::ui::in_game_ui::theme;
use crate::world::components::Gold;
use crate::world::events::action_messages::{Action, Clear};
use crate::world::game_configs::UiConfig;
use crate::world::settings::SettingsConfig;
use crate::world::ui_and_graphic_resources::in_game_ui::overhead_state::{
    OverheadAction, OverheadPopup, OverheadUiState, SelectedTarget,
};
use crate::world::ui_and_graphic_resources::localization::Language;

use super::info::{InfoContext, spawn_info_body};

/// Marker of a modal root. There is at most one at a time.
#[derive(Component)]
pub(crate) struct PopupRoot;

/// What a button of a modal does.
#[derive(Component, Clone, Copy)]
enum PopupButton {
    Close,
    Cancel,
    Confirm,
}

/// Rebuilds the centered modal whenever the popup state changes.
pub(crate) fn sync_popup(
    mut commands: Commands,
    state: Res<OverheadUiState>,
    existing: Query<Entity, With<PopupRoot>>,
    settings: Res<Persistent<SettingsConfig>>,
    info: InfoContext,
) {
    if !state.is_changed() {
        return;
    }

    for entity in &existing {
        commands.entity(entity).despawn();
    }

    let Some(popup) = state.popup else {
        return;
    };

    let ui = info.ui();
    let language = settings.language;

    match popup {
        OverheadPopup::Info { target } => {
            spawn_info_popup(&mut commands, &info, ui, language, target);
        }
        OverheadPopup::Confirm { action, target } => {
            spawn_confirm_popup(&mut commands, &info, ui, language, action, target);
        }
    }
}

fn spawn_info_popup(
    commands: &mut Commands,
    info: &InfoContext,
    ui: &UiConfig,
    language: Language,
    target: SelectedTarget,
) {
    let Some(snapshot) = info.snapshot(target, language) else {
        return;
    };

    let overlay = spawn_overlay(commands);
    let panel = spawn_panel(commands, overlay, 460.0);

    spawn_info_body(commands, panel, ui, language, &snapshot);

    let footer = spawn_footer(commands, panel);
    spawn_popup_button(
        commands,
        footer,
        ui,
        language,
        PopupButton::Close,
        "close",
        theme::BUTTON_BG,
        theme::BUTTON_BG_HOVER,
        theme::TEXT,
    );
}

fn spawn_confirm_popup(
    commands: &mut Commands,
    info: &InfoContext,
    ui: &UiConfig,
    language: Language,
    action: OverheadAction,
    target: SelectedTarget,
) {
    let overlay = spawn_overlay(commands);
    let panel = spawn_panel(commands, overlay, 400.0);

    theme::spawn_label(
        commands,
        panel,
        ui,
        language,
        ui.get(language, action_key(action)),
        23.0,
        theme::GOLD_TEXT,
    );

    theme::spawn_label(
        commands,
        panel,
        ui,
        language,
        info.target_title(target, language),
        17.0,
        theme::TEXT,
    );

    theme::spawn_wrapped_translation(
        commands,
        panel,
        ui,
        language,
        confirm_key(action),
        15.0,
        theme::MUTED,
    );

    if action == OverheadAction::Upgrade
        && let Some(cost) = info.upgrade_cost(target)
    {
        spawn_cost_row(commands, panel, ui, language, cost);
    }

    spawn_divider(commands, panel);

    let footer = spawn_footer(commands, panel);
    spawn_popup_button(
        commands,
        footer,
        ui,
        language,
        PopupButton::Cancel,
        "overhead_cancel",
        theme::BUTTON_BG,
        theme::BUTTON_BG_HOVER,
        theme::TEXT,
    );

    let (background, hover, ink) = match action {
        OverheadAction::Delete => (theme::PRIMARY_BG, theme::PRIMARY_BG_HOVER, theme::TEXT),
        _ => (
            theme::HIGHLIGHT_BG,
            theme::BUTTON_BG_HOVER,
            theme::GOLD_TEXT,
        ),
    };
    spawn_popup_button(
        commands,
        footer,
        ui,
        language,
        PopupButton::Confirm,
        action_key(action),
        background,
        hover,
        ink,
    );
}

fn spawn_overlay(commands: &mut Commands) -> Entity {
    commands
        .spawn((
            PopupRoot,
            Node {
                position_type: PositionType::Absolute,
                top: Val::Px(0.0),
                left: Val::Px(0.0),
                right: Val::Px(0.0),
                bottom: Val::Px(0.0),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            },
            BackgroundColor(theme::OVERLAY_BG),
            Pickable::default(),
            GlobalZIndex(40),
            DespawnOnExit(AppState::InGameRenderer),
        ))
        .id()
}

fn spawn_panel(commands: &mut Commands, parent: Entity, width: f32) -> Entity {
    commands
        .spawn((
            Node {
                width: Val::Px(width),
                max_height: Val::Percent(82.0),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Stretch,
                row_gap: Val::Px(8.0),
                padding: UiRect::all(Val::Px(22.0)),
                border: UiRect::all(Val::Px(1.0)),
                border_radius: BorderRadius::all(Val::Px(12.0)),
                ..default()
            },
            BackgroundColor(theme::PANEL_BG),
            BorderColor::all(theme::BORDER),
            Pickable::default(),
            ChildOf(parent),
        ))
        .id()
}

fn spawn_footer(commands: &mut Commands, parent: Entity) -> Entity {
    commands
        .spawn((
            Node {
                width: Val::Percent(100.0),
                flex_direction: FlexDirection::Row,
                justify_content: JustifyContent::FlexEnd,
                align_items: AlignItems::Center,
                column_gap: Val::Px(10.0),
                margin: UiRect::top(Val::Px(4.0)),
                ..default()
            },
            Pickable::IGNORE,
            ChildOf(parent),
        ))
        .id()
}

#[allow(clippy::too_many_arguments)]
fn spawn_popup_button(
    commands: &mut Commands,
    parent: Entity,
    ui: &UiConfig,
    language: Language,
    kind: PopupButton,
    label_key: &'static str,
    background: Color,
    background_hover: Color,
    ink: Color,
) {
    let button = commands
        .spawn((
            kind,
            Node {
                min_width: Val::Px(104.0),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                padding: UiRect::axes(Val::Px(14.0), Val::Px(7.0)),
                border: UiRect::all(Val::Px(1.0)),
                border_radius: BorderRadius::all(Val::Px(6.0)),
                ..default()
            },
            BackgroundColor(background),
            BorderColor::all(theme::BORDER_SOFT),
            Pickable::default(),
            ChildOf(parent),
        ))
        .id();

    let text = theme::spawn_translation(commands, button, ui, language, label_key, 16.0, ink);
    commands.entity(text).insert(Pickable::IGNORE);

    theme::add_hover(commands, button, background, background_hover);
    commands.entity(button).observe(on_popup_button_click);
}

fn on_popup_button_click(
    mut click: On<PointerClick>,
    buttons: Query<&PopupButton>,
    mut state: ResMut<OverheadUiState>,
    mut actions: MessageWriter<Action>,
    mut clears: MessageWriter<Clear>,
) {
    click.propagate(false);

    let Ok(kind) = buttons.get(click.entity) else {
        return;
    };

    match *kind {
        PopupButton::Close | PopupButton::Cancel => state.close(),
        PopupButton::Confirm => {
            if let Some(OverheadPopup::Confirm { action, target }) = state.popup {
                match action {
                    OverheadAction::Delete => {
                        actions.write(Action::Delete {
                            entity_pos: target.pos,
                            layer: target.layer,
                        });
                        // The object is about to disappear; drop the selection so
                        // the overhead menu does not hover over an empty tile.
                        clears.write(Clear);
                    }
                    OverheadAction::Upgrade => {
                        actions.write(Action::Upgrade {
                            entity_pos: target.pos,
                            layer: target.layer,
                        });
                    }
                    OverheadAction::Info => {}
                }
            }
            state.close();
        }
    }
}

/// Label/value row showing what the pending upgrade will cost.
fn spawn_cost_row(
    commands: &mut Commands,
    parent: Entity,
    ui: &UiConfig,
    language: Language,
    cost: Gold,
) {
    let row = commands
        .spawn((
            Node {
                width: Val::Percent(100.0),
                flex_direction: FlexDirection::Row,
                justify_content: JustifyContent::SpaceBetween,
                align_items: AlignItems::Center,
                column_gap: Val::Px(12.0),
                ..default()
            },
            Pickable::IGNORE,
            ChildOf(parent),
        ))
        .id();

    let label = theme::spawn_translation(
        commands,
        row,
        ui,
        language,
        "stat_new_level_cost",
        15.0,
        theme::MUTED,
    );
    commands.entity(label).insert(Pickable::IGNORE);

    let value = theme::spawn_label(
        commands,
        row,
        ui,
        language,
        cost.to_string(),
        15.0,
        theme::GOLD_TEXT,
    );
    commands.entity(value).insert(Pickable::IGNORE);
}

fn spawn_divider(commands: &mut Commands, parent: Entity) {
    commands.spawn((
        Node {
            width: Val::Percent(100.0),
            height: Val::Px(1.0),
            ..default()
        },
        BackgroundColor(theme::BORDER_SOFT),
        Pickable::IGNORE,
        ChildOf(parent),
    ));
}

fn action_key(action: OverheadAction) -> &'static str {
    match action {
        OverheadAction::Info => "overhead_info",
        OverheadAction::Upgrade => "overhead_upgrade",
        OverheadAction::Delete => "overhead_delete",
    }
}

fn confirm_key(action: OverheadAction) -> &'static str {
    match action {
        OverheadAction::Delete => "overhead_delete_confirm",
        OverheadAction::Upgrade => "overhead_upgrade_confirm",
        OverheadAction::Info => "overhead_info",
    }
}
