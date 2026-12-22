//! The top half of the sidebar: a collapsible tree of races and their content.
//!
//! The tree is spawned once from the static data. Expanding a folder only
//! toggles the display of its pre-spawned body, so no world state is read and
//! the tree is never rebuilt.

use bevy::picking::Pickable;
use bevy::prelude::*;

use crate::ui::in_game_ui::theme;
use crate::world::components::PlayerRace;
use crate::world::game_configs::UiConfig;
use crate::world::game_resources::data::biome::BiomeType;
use crate::world::game_resources::data::buffs_and_debuffs::{BuffId, DebuffId};
use crate::world::game_resources::data::resource::{CommonKind, RareKind};
use crate::world::ui_and_graphic_resources::in_game_ui::glossary_state::{
    Category, Folder, GlossaryNode, GlossaryState, SubCategory,
};
use crate::world::ui_and_graphic_resources::localization::Language;

use super::catalog::{COMBAT_UNIT_TYPES, RaceView, UNIT_TYPES, skill_icon_index};
use super::icons::spawn_icon_slot;
use super::labels;
use super::palette;
use super::state::{FolderArrow, FolderBody, TreeRow};

/// Horizontal step between nesting levels.
const INDENT: f32 = 15.0;
/// Width reserved for the fold arrow so leaf icons line up with folder icons.
const ARROW_WIDTH: f32 = 14.0;

/// Spawns the whole race tree under `parent`.
pub fn spawn_tree(
    commands: &mut Commands,
    parent: Entity,
    ui: &UiConfig,
    language: Language,
    state: &GlossaryState,
) {
    for race in super::catalog::ordered_races(ui) {
        spawn_race(commands, parent, ui, language, &race, state);
    }
}

fn spawn_race(
    commands: &mut Commands,
    parent: Entity,
    ui: &UiConfig,
    language: Language,
    race: &PlayerRace,
    state: &GlossaryState,
) {
    let view = RaceView::new(ui, race);
    let node = GlossaryNode::Race(race.clone());
    let folder = Folder::Race(race.clone());
    let accent = labels::race_color(&race.0);

    let parts = spawn_folder(
        commands,
        parent,
        ui,
        language,
        node,
        folder,
        labels::race_display_name(&race.0),
        view.ui_data.map(|data| data.ui_icon.clone()),
        accent,
        0,
        state,
    );

    for category in Category::ALL {
        spawn_category(commands, parts.body, ui, language, race, category, state);
    }
}

fn spawn_category(
    commands: &mut Commands,
    parent: Entity,
    ui: &UiConfig,
    language: Language,
    race: &PlayerRace,
    category: Category,
    state: &GlossaryState,
) {
    let node = GlossaryNode::Category(race.clone(), category);
    let folder = Folder::Category(race.clone(), category);

    let parts = spawn_folder(
        commands,
        parent,
        ui,
        language,
        node,
        folder,
        labels::category_key(category),
        None,
        labels::category_accent(category),
        1,
        state,
    );

    let view = RaceView::new(ui, race);

    match category {
        Category::Buildings => {
            for building in view.building_types() {
                spawn_leaf(
                    commands,
                    parts.body,
                    ui,
                    language,
                    GlossaryNode::Building(race.clone(), building),
                    view.ui_data.and_then(|data| data.building_image(building)),
                    labels::building_key(building),
                    labels::category_accent(category),
                    2,
                    state,
                );
            }
        }
        Category::Skills => {
            for unit_type in COMBAT_UNIT_TYPES {
                for (index, ability) in view.abilities(unit_type).iter().enumerate() {
                    let icon = view
                        .ui_data
                        .and_then(|data| data.skill_image(unit_type, skill_icon_index(index)));
                    spawn_leaf(
                        commands,
                        parts.body,
                        ui,
                        language,
                        GlossaryNode::Skill(race.clone(), unit_type, index),
                        icon,
                        ability.name.to_string(),
                        labels::unit_accent(unit_type),
                        2,
                        state,
                    );
                }
            }
        }
        Category::Effects => {
            for sub in SubCategory::ALL {
                spawn_sub(
                    commands, parts.body, ui, language, race, category, sub, state,
                );
            }
        }
        Category::Resources => {
            for sub in SubCategory::RESOURCES {
                spawn_sub(
                    commands, parts.body, ui, language, race, category, sub, state,
                );
            }
        }
        Category::Terrain => {
            for terrain in BiomeType::TERRAIN_ENTRIES {
                spawn_leaf(
                    commands,
                    parts.body,
                    ui,
                    language,
                    GlossaryNode::Terrain(Some(race.clone()), terrain),
                    None,
                    labels::terrain_key(terrain),
                    labels::terrain_color(terrain),
                    2,
                    state,
                );
            }
        }
        Category::Units => {
            for unit_type in UNIT_TYPES {
                let icon = view.ui_data.map(|data| data.unit_image(unit_type));
                spawn_leaf(
                    commands,
                    parts.body,
                    ui,
                    language,
                    GlossaryNode::Unit(race.clone(), unit_type),
                    icon,
                    labels::unit_key(unit_type),
                    labels::unit_accent(unit_type),
                    2,
                    state,
                );
            }
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn spawn_sub(
    commands: &mut Commands,
    parent: Entity,
    ui: &UiConfig,
    language: Language,
    race: &PlayerRace,
    category: Category,
    sub: SubCategory,
    state: &GlossaryState,
) {
    let node = GlossaryNode::Sub(race.clone(), category, sub);
    let folder = Folder::Sub(race.clone(), category, sub);

    let parts = spawn_folder(
        commands,
        parent,
        ui,
        language,
        node,
        folder,
        labels::sub_key(sub),
        None,
        labels::sub_accent(sub),
        2,
        state,
    );

    match sub {
        SubCategory::Buffs => {
            for buff in super::catalog::buff_entries(ui) {
                spawn_leaf(
                    commands,
                    parts.body,
                    ui,
                    language,
                    GlossaryNode::Buff(race.clone(), BuffId::new(buff)),
                    None,
                    labels::buff_key(buff),
                    labels::buff_accent(buff),
                    3,
                    state,
                );
            }
        }
        SubCategory::Debuffs => {
            for debuff in super::catalog::debuff_entries(ui) {
                spawn_leaf(
                    commands,
                    parts.body,
                    ui,
                    language,
                    GlossaryNode::Debuff(race.clone(), DebuffId::new(debuff)),
                    None,
                    labels::debuff_key(debuff),
                    labels::debuff_accent(debuff),
                    3,
                    state,
                );
            }
        }
        SubCategory::Common => {
            for kind in CommonKind::ALL {
                spawn_leaf(
                    commands,
                    parts.body,
                    ui,
                    language,
                    GlossaryNode::CommonResource(race.clone(), kind),
                    None,
                    labels::common_key(kind),
                    labels::common_color(kind),
                    3,
                    state,
                );
            }
        }
        SubCategory::Rare => {
            for kind in RareKind::ALL {
                spawn_leaf(
                    commands,
                    parts.body,
                    ui,
                    language,
                    GlossaryNode::RareResource(race.clone(), kind),
                    None,
                    labels::rare_key(kind),
                    palette::GOLD,
                    3,
                    state,
                );
            }
        }
    }
}

// ---------------------------------------------------------------------------
// Rows
// ---------------------------------------------------------------------------

struct FolderParts {
    #[allow(dead_code)]
    header: Entity,
    body: Entity,
}

#[allow(clippy::too_many_arguments)]
fn spawn_folder(
    commands: &mut Commands,
    parent: Entity,
    ui: &UiConfig,
    language: Language,
    node: GlossaryNode,
    folder: Folder,
    title: impl Into<String>,
    icon: Option<Handle<Image>>,
    accent: Color,
    depth: usize,
    state: &GlossaryState,
) -> FolderParts {
    let wrapper = commands
        .spawn((
            Node {
                width: Val::Percent(100.0),
                flex_direction: FlexDirection::Column,
                ..default()
            },
            Pickable::IGNORE,
            ChildOf(parent),
        ))
        .id();

    let expanded = state.is_expanded(&folder);
    let selected = state.selected.as_ref() == Some(&node);
    let header = spawn_row_shell(commands, wrapper, &node, depth, selected);

    // Fold arrow, in a fixed-width box so rows do not shift when it flips.
    let arrow = theme::spawn_label(
        commands,
        header,
        ui,
        language,
        if expanded { "v" } else { ">" },
        14.0,
        palette::GOLD,
    );
    commands.entity(arrow).insert((
        Node {
            width: Val::Px(ARROW_WIDTH),
            ..default()
        },
        FolderArrow(folder.clone()),
    ));

    spawn_icon_slot(commands, header, icon, accent, 26.0);

    let text = commands
        .spawn((
            Node {
                flex_direction: FlexDirection::Column,
                flex_grow: 1.0,
                ..default()
            },
            Pickable::IGNORE,
            ChildOf(header),
        ))
        .id();
    theme::spawn_label(commands, text, ui, language, title, 17.0, palette::TEXT);

    let body = commands
        .spawn((
            Node {
                width: Val::Percent(100.0),
                flex_direction: FlexDirection::Column,
                display: if expanded {
                    Display::Flex
                } else {
                    Display::None
                },
                ..default()
            },
            FolderBody(folder.clone()),
            Pickable::IGNORE,
            ChildOf(wrapper),
        ))
        .id();

    attach_folder_interactions(commands, header, node, folder);

    FolderParts { header, body }
}

#[allow(clippy::too_many_arguments)]
fn spawn_leaf(
    commands: &mut Commands,
    parent: Entity,
    ui: &UiConfig,
    language: Language,
    node: GlossaryNode,
    icon: Option<Handle<Image>>,
    title: impl Into<String>,
    accent: Color,
    depth: usize,
    state: &GlossaryState,
) {
    let selected = state.selected.as_ref() == Some(&node);
    let row = spawn_row_shell(commands, parent, &node, depth, selected);

    // Align the leaf icon with the icons of folder rows above it.
    commands.spawn((
        Node {
            width: Val::Px(ARROW_WIDTH),
            ..default()
        },
        Pickable::IGNORE,
        ChildOf(row),
    ));

    spawn_icon_slot(commands, row, icon, accent, 24.0);

    let text = commands
        .spawn((
            Node {
                flex_direction: FlexDirection::Column,
                flex_grow: 1.0,
                ..default()
            },
            Pickable::IGNORE,
            ChildOf(row),
        ))
        .id();
    theme::spawn_label(commands, text, ui, language, title, 16.0, palette::TEXT);

    attach_leaf_interactions(commands, row, node);
}

fn spawn_row_shell(
    commands: &mut Commands,
    parent: Entity,
    node: &GlossaryNode,
    depth: usize,
    selected: bool,
) -> Entity {
    commands
        .spawn((
            Node {
                width: Val::Percent(100.0),
                flex_direction: FlexDirection::Row,
                align_items: AlignItems::Center,
                column_gap: Val::Px(8.0),
                padding: UiRect {
                    left: Val::Px(6.0 + depth as f32 * INDENT),
                    right: Val::Px(6.0),
                    top: Val::Px(4.0),
                    bottom: Val::Px(4.0),
                },
                border: UiRect::all(Val::Px(1.0)),
                border_radius: BorderRadius::all(Val::Px(5.0)),
                ..default()
            },
            BackgroundColor(palette::row_bg(selected)),
            BorderColor::all(if selected {
                palette::BORDER
            } else {
                palette::BORDER_SOFT
            }),
            Pickable::default(),
            TreeRow(node.clone()),
            ChildOf(parent),
        ))
        .id()
}

// ---------------------------------------------------------------------------
// Interactions
// ---------------------------------------------------------------------------

fn attach_folder_interactions(
    commands: &mut Commands,
    row: Entity,
    node: GlossaryNode,
    folder: Folder,
) {
    commands.entity(row).observe(
        move |mut click: On<PointerClick>, mut state: ResMut<GlossaryState>| {
            click.propagate(false);
            // Folders only fold/unfold; they never fill the detail pane.
            state.selected = None;
            state.toggle(folder.clone());
        },
    );
    attach_row_hover(commands, row, node);
}

fn attach_leaf_interactions(commands: &mut Commands, row: Entity, node: GlossaryNode) {
    let click_node = node.clone();
    commands.entity(row).observe(
        move |mut click: On<PointerClick>, mut state: ResMut<GlossaryState>| {
            click.propagate(false);
            state.reveal(click_node.clone());
        },
    );
    attach_row_hover(commands, row, node);
}

/// Hover colour that restores the correct background when the pointer leaves.
fn attach_row_hover(commands: &mut Commands, row: Entity, node: GlossaryNode) {
    commands.entity(row).observe(
        move |mut over: On<PointerEnter>, mut backgrounds: Query<&mut BackgroundColor>| {
            over.propagate(false);
            if let Ok(mut background) = backgrounds.get_mut(row) {
                background.0 = palette::ROW_HOVER;
            }
        },
    );

    commands.entity(row).observe(
        move |mut out: On<PointerLeave>,
              mut backgrounds: Query<&mut BackgroundColor>,
              state: Res<GlossaryState>| {
            out.propagate(false);
            let selected = state.selected.as_ref() == Some(&node);
            if let Ok(mut background) = backgrounds.get_mut(row) {
                background.0 = palette::row_bg(selected);
            }
        },
    );
}
