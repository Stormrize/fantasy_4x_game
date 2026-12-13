//! Outer codex panel: title, a single content area that shows either the tree
//! or the open entry, and the slide toggle.

use bevy::picking::Pickable;
use bevy::prelude::*;
use bevy::ui_widgets::ScrollArea;

use crate::app_state::AppState;
use crate::io::startup_loading::localization_loader_plugin::Language;
use crate::ui::in_game_ui::state::HudSidebar;
use crate::ui::in_game_ui::theme;
use crate::world::game_configs::UiConfig;
use crate::world::ui_and_graphic_resources::in_game_ui::glossary_state::GlossaryState;
use crate::world::ui_and_graphic_resources::in_game_ui::hud_ui_state::HudUiState;

use super::{detail, palette, state, tree};

/// Panel positions (percent of the screen width) for the slide animation.
const SIDEBAR_HIDDEN_LEFT: f32 = -30.0;
const SIDEBAR_OPEN_LEFT: f32 = 1.0;
const SIDEBAR_SLIDE_SPEED: f32 = 14.0;

/// Builds the whole codex once. Its content is static, so it is never rebuilt;
/// only the detail pane reacts to clicks.
pub(crate) fn spawn_sidebar(commands: &mut Commands, ui: &UiConfig, language: Language) {
    let state = GlossaryState::initial(ui.player_race.as_ref());
    let viewing_entry = state.selected.is_some();

    let panel = spawn_panel(commands);
    spawn_title(commands, panel, ui, language);
    spawn_divider(commands, panel);

    // One area at a time: the tree, or the open entry on top of it.
    let content = spawn_content(commands, panel);

    let tree_body = spawn_scroll(commands, content, !viewing_entry);
    commands.entity(tree_body).insert(state::TreeBody);
    tree::spawn_tree(commands, tree_body, ui, language, &state);

    let detail_view = spawn_detail_view(commands, content, ui, language, viewing_entry);
    let detail_body = spawn_scroll(commands, detail_view, true);
    detail::spawn_detail(commands, detail_body, ui, language, state.selected.as_ref());
    commands.entity(detail_body).insert(state::DetailBody {
        shown: state.selected.clone(),
    });

    commands.insert_resource(state);
    spawn_toggle_icon(commands, panel);
}

/// Shows the tree or the open entry, never both at once.
pub(crate) fn sync_sidebar_mode(
    state: Res<GlossaryState>,
    mut trees: Query<&mut Node, (With<state::TreeBody>, Without<state::DetailView>)>,
    mut details: Query<&mut Node, (With<state::DetailView>, Without<state::TreeBody>)>,
) {
    if !state.is_changed() {
        return;
    }

    let viewing_entry = state.selected.is_some();
    for mut node in &mut trees {
        node.display = view_display(!viewing_entry);
    }
    for mut node in &mut details {
        node.display = view_display(viewing_entry);
    }
}

/// Slides the sidebar panel in or out according to [`HudUiState::sidebar_open`].
pub(crate) fn animate_sidebar_visibility(
    time: Res<Time>,
    hud: Res<HudUiState>,
    mut sidebars: Query<&mut Node, With<HudSidebar>>,
) {
    let target = if hud.sidebar_open {
        SIDEBAR_OPEN_LEFT
    } else {
        SIDEBAR_HIDDEN_LEFT
    };
    let blend = (1.0 - (-SIDEBAR_SLIDE_SPEED * time.delta_secs()).exp()).clamp(0.0, 1.0);

    for mut node in &mut sidebars {
        let current = match node.left {
            Val::Percent(value) => value,
            _ => target,
        };
        if (current - target).abs() < 0.01 {
            continue;
        }
        node.left = Val::Percent(current + (target - current) * blend);
    }
}

fn spawn_panel(commands: &mut Commands) -> Entity {
    commands
        .spawn((
            HudSidebar,
            Node {
                position_type: PositionType::Absolute,
                top: Val::Percent(10.0),
                left: Val::Percent(SIDEBAR_HIDDEN_LEFT),
                bottom: Val::Percent(1.2),
                width: Val::Percent(27.0),
                flex_direction: FlexDirection::Column,
                padding: UiRect::all(Val::Px(10.0)),
                row_gap: Val::Px(6.0),
                border: UiRect::all(Val::Px(1.0)),
                border_radius: BorderRadius::all(Val::Px(10.0)),
                ..default()
            },
            BackgroundColor(palette::PANEL_BG),
            BorderColor::all(palette::BORDER),
            Pickable::default(),
            GlobalZIndex(10),
            DespawnOnExit(AppState::InGameRenderer),
        ))
        .id()
}

fn spawn_title(commands: &mut Commands, panel: Entity, ui: &UiConfig, language: Language) {
    let row = commands
        .spawn((
            Node {
                width: Val::Percent(100.0),
                flex_direction: FlexDirection::Row,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::SpaceBetween,
                padding: UiRect::axes(Val::Px(4.0), Val::Px(2.0)),
                ..default()
            },
            Pickable::IGNORE,
            ChildOf(panel),
        ))
        .id();

    theme::spawn_label(
        commands,
        row,
        ui,
        language,
        ui.get(language, "glossary_title"),
        22.0,
        palette::GOLD,
    );
}

fn spawn_divider(commands: &mut Commands, panel: Entity) {
    commands.spawn((
        Node {
            width: Val::Percent(100.0),
            height: Val::Px(1.0),
            ..default()
        },
        BackgroundColor(palette::DIVIDER),
        Pickable::IGNORE,
        ChildOf(panel),
    ));
}

/// Container of an open entry: a fixed back button above the detail scroll.
fn spawn_detail_view(
    commands: &mut Commands,
    parent: Entity,
    ui: &UiConfig,
    language: Language,
    visible: bool,
) -> Entity {
    let view = commands
        .spawn((
            Node {
                width: Val::Percent(100.0),
                flex_grow: 1.0,
                flex_basis: Val::Px(0.0),
                min_height: Val::Px(0.0),
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(4.0),
                display: view_display(visible),
                ..default()
            },
            state::DetailView,
            Pickable::IGNORE,
            ChildOf(parent),
        ))
        .id();

    spawn_back_button(commands, view, ui, language);
    view
}

/// `‹ Back` row that closes the open entry and returns to the tree.
fn spawn_back_button(commands: &mut Commands, parent: Entity, ui: &UiConfig, language: Language) {
    let button = commands
        .spawn((
            Node {
                width: Val::Percent(100.0),
                flex_shrink: 0.0,
                flex_direction: FlexDirection::Row,
                align_items: AlignItems::Center,
                column_gap: Val::Px(6.0),
                padding: UiRect::axes(Val::Px(6.0), Val::Px(4.0)),
                border: UiRect::all(Val::Px(1.0)),
                border_radius: BorderRadius::all(Val::Px(5.0)),
                ..default()
            },
            BackgroundColor(palette::ROW_BG),
            BorderColor::all(palette::BORDER_SOFT),
            Pickable::default(),
            ChildOf(parent),
        ))
        .id();

    theme::spawn_label(commands, button, ui, language, "<", 16.0, palette::GOLD);
    theme::spawn_translation(
        commands,
        button,
        ui,
        language,
        "glossary_back",
        15.0,
        palette::TEXT,
    );

    theme::add_hover(commands, button, palette::ROW_BG, palette::ROW_HOVER);

    commands.entity(button).observe(
        |mut click: On<PointerClick>, mut state: ResMut<GlossaryState>| {
            click.propagate(false);
            state.selected = None;
        },
    );
}

fn spawn_content(commands: &mut Commands, panel: Entity) -> Entity {
    commands
        .spawn((
            Node {
                width: Val::Percent(100.0),
                flex_grow: 1.0,
                flex_basis: Val::Px(0.0),
                min_height: Val::Px(0.0),
                flex_direction: FlexDirection::Column,
                ..default()
            },
            Pickable::IGNORE,
            ChildOf(panel),
        ))
        .id()
}

fn spawn_scroll(commands: &mut Commands, parent: Entity, visible: bool) -> Entity {
    commands
        .spawn((
            ScrollArea,
            Node {
                width: Val::Percent(100.0),
                // Only one scroll area is displayed at a time, so it simply
                // fills whatever height its parent gives it.
                flex_basis: Val::Px(0.0),
                flex_grow: 1.0,
                flex_shrink: 1.0,
                min_height: Val::Px(0.0),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Stretch,
                row_gap: Val::Px(4.0),
                padding: UiRect::all(Val::Px(5.0)),
                border: UiRect::all(Val::Px(1.0)),
                border_radius: BorderRadius::all(Val::Px(6.0)),
                overflow: Overflow::scroll_y(),
                display: view_display(visible),
                ..default()
            },
            BackgroundColor(palette::PANEL_SOFT),
            BorderColor::all(palette::BORDER_SOFT),
            Pickable::default(),
            ChildOf(parent),
        ))
        .id()
}

fn view_display(visible: bool) -> Display {
    if visible {
        Display::Flex
    } else {
        Display::None
    }
}

/// Golden triangle handle attached to the right edge of the panel.
fn spawn_toggle_icon(commands: &mut Commands, panel: Entity) {
    let button = commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                left: Val::Percent(100.0),
                top: Val::Percent(45.0),
                width: Val::Px(16.0),
                height: Val::Px(42.0),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                border: UiRect::all(Val::Px(1.0)),
                border_radius: BorderRadius::all(Val::Px(4.0)),
                ..default()
            },
            BackgroundColor(palette::PANEL_SOFT),
            BorderColor::all(palette::BORDER),
            Pickable::default(),
            ChildOf(panel),
        ))
        .id();

    let clip = commands
        .spawn((
            Node {
                width: Val::Px(10.0),
                height: Val::Px(20.0),
                overflow: Overflow::clip(),
                ..default()
            },
            Pickable::IGNORE,
            ChildOf(button),
        ))
        .id();

    let side = 10.0 * std::f32::consts::SQRT_2;
    commands.spawn((
        Node {
            position_type: PositionType::Absolute,
            left: Val::Px(-side / 2.0),
            top: Val::Px(10.0 - side / 2.0),
            width: Val::Px(side),
            height: Val::Px(side),
            ..default()
        },
        BackgroundColor(palette::GOLD),
        UiTransform::from_rotation(Rot2::FRAC_PI_4),
        Pickable::IGNORE,
        ChildOf(clip),
    ));

    theme::add_hover(commands, button, palette::PANEL_SOFT, palette::ROW_HOVER);

    commands
        .entity(button)
        .observe(|mut click: On<PointerClick>, mut hud: ResMut<HudUiState>| {
            click.propagate(false);
            hud.sidebar_open = !hud.sidebar_open;
        });
}
