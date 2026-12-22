use bevy::picking::Pickable;
use bevy::prelude::*;

use super::animation::panel_pose;
use super::components::{CommandLayout, CommandSlot, SkillsPanel, SlotClick, SlotKind, SlotStrike};
use super::{COMBAT_SLOT_COUNT, EMPTY_SLOT_BG};
use crate::game::game_logic_plugin::action::rules::spawn_rules::SPAWN_SLOTS;
use crate::ui::in_game_ui::state::CombatUiState;
use crate::ui::in_game_ui::theme;
use crate::world::events::action_messages::Action;
use crate::world::game_resources::data::building::BuildingType;

/// Width of the skills panel inside the right-hand row (the rest is the
/// end-turn button).
const PANEL_WIDTH: f32 = 76.0;
/// Width of the layouts inside the panel. Tuned so slots keep their old size.
const COMBAT_LAYOUT_WIDTH: f32 = 79.0;
const HELPER_LAYOUT_WIDTH: f32 = 82.0;
/// Share of the layout width taken by one skill or spawn slot.
const SLOT_WIDTH: f32 = 21.0;

/// The strike spans the slot diagonal (√2 of its width); the extra part is
/// shifted left so the line stays centred on the square.
const STRIKE_SPAN: f32 = 141.421_36;
const STRIKE_LEFT: f32 = -20.710_678;
const STRIKE_THICKNESS: f32 = 2.0;

/// Buildings offered to a builder, in display order. The unique building is a
/// placeholder until the race-specific architecture exists.
const BUILDINGS: [BuildingType; 6] = [
    BuildingType::House,
    BuildingType::MediumBuilding,
    BuildingType::LargeBuilding,
    BuildingType::RallyPoint,
    BuildingType::ResearchCenter,
    BuildingType::UniqueRaceBuilding,
];

pub(crate) fn spawn_command_panel(commands: &mut Commands, parent: Entity) {
    let panel = spawn_skills_panel(commands, parent);
    spawn_combat_layout(commands, panel);
    spawn_helper_layout(commands, panel);
    spawn_building_layout(commands, panel);
}

/// Starts hidden (`Display::None`, pushed down); `animate_skills_panel` slides
/// it in once something is selected.
fn spawn_skills_panel(commands: &mut Commands, parent: Entity) -> Entity {
    commands
        .spawn((
            SkillsPanel::default(),
            Node {
                width: Val::Percent(PANEL_WIDTH),
                height: Val::Percent(100.0),
                padding: UiRect::all(Val::Px(10.0)),
                border: UiRect::all(Val::Px(1.0)),
                border_radius: BorderRadius::all(Val::Px(12.0)),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                display: Display::None,
                ..default()
            },
            panel_pose(0.0),
            BackgroundColor(theme::PANEL_BG),
            BorderColor::all(theme::BORDER),
            Pickable::default(),
            ChildOf(parent),
        ))
        .id()
}

fn spawn_layout(
    commands: &mut Commands,
    parent: Entity,
    layout: CommandLayout,
    width: f32,
) -> Entity {
    let display = if layout == CommandLayout::default() {
        Display::Flex
    } else {
        Display::None
    };
    commands
        .spawn((
            layout,
            Node {
                width: Val::Percent(width),
                height: Val::Percent(90.0),
                flex_direction: FlexDirection::Row,
                justify_content: JustifyContent::SpaceBetween,
                align_items: AlignItems::Center,
                display,
                ..default()
            },
            Pickable::IGNORE,
            ChildOf(parent),
        ))
        .id()
}

fn spawn_combat_layout(commands: &mut Commands, parent: Entity) {
    let layout = spawn_layout(commands, parent, CommandLayout::Combat, COMBAT_LAYOUT_WIDTH);
    for skill in 0..COMBAT_SLOT_COUNT as u8 {
        spawn_slot(commands, layout, SlotKind::Skill(skill), row_slot_node());
    }
}

/// Cities show one spawn button per [`SPAWN_SLOTS`] entry. Availability is
/// decided by the building's type and level in `sync_command_buttons`.
fn spawn_building_layout(commands: &mut Commands, parent: Entity) {
    let layout = spawn_layout(
        commands,
        parent,
        CommandLayout::Building,
        COMBAT_LAYOUT_WIDTH,
    );
    for &unit_type in &SPAWN_SLOTS {
        spawn_slot(
            commands,
            layout,
            SlotKind::Spawn(unit_type),
            row_slot_node(),
        );
    }
}

/// Builders get one large gather button and a 3×2 grid of building buttons.
fn spawn_helper_layout(commands: &mut Commands, parent: Entity) {
    let layout = spawn_layout(commands, parent, CommandLayout::Helper, HELPER_LAYOUT_WIDTH);

    spawn_slot(commands, layout, SlotKind::Gather, square_slot_node(8.0));

    let grid = commands
        .spawn((
            Node {
                width: Val::Percent(58.0),
                height: Val::Percent(100.0),
                flex_direction: FlexDirection::Column,
                justify_content: JustifyContent::SpaceBetween,
                ..default()
            },
            Pickable::IGNORE,
            ChildOf(layout),
        ))
        .id();

    for buildings in BUILDINGS.chunks(3) {
        let row = commands
            .spawn((
                Node {
                    width: Val::Percent(100.0),
                    height: Val::Percent(47.0),
                    flex_direction: FlexDirection::Row,
                    justify_content: JustifyContent::SpaceBetween,
                    ..default()
                },
                Pickable::IGNORE,
                ChildOf(grid),
            ))
            .id();

        for &building in buildings {
            spawn_slot(
                commands,
                row,
                SlotKind::Build(building),
                square_slot_node(6.0),
            );
        }
    }
}

/// Slot sized by the width of its row (skills and spawn buttons).
fn row_slot_node() -> Node {
    Node {
        width: Val::Percent(SLOT_WIDTH),
        aspect_ratio: Some(1.0),
        border: UiRect::all(Val::Px(2.0)),
        border_radius: BorderRadius::all(Val::Px(7.0)),
        overflow: Overflow::clip(),
        ..default()
    }
}

/// Slot sized by the height of its container (builder buttons).
fn square_slot_node(radius: f32) -> Node {
    Node {
        height: Val::Percent(100.0),
        aspect_ratio: Some(1.0),
        border: UiRect::all(Val::Px(2.0)),
        border_radius: BorderRadius::all(Val::Px(radius)),
        overflow: Overflow::clip(),
        ..default()
    }
}

fn spawn_slot(commands: &mut Commands, parent: Entity, kind: SlotKind, node: Node) {
    let slot = commands
        .spawn((
            node,
            ImageNode::default(),
            BackgroundColor(EMPTY_SLOT_BG),
            BorderColor::all(theme::BORDER_SOFT),
            Pickable::default(),
            ChildOf(parent),
        ))
        .id();

    let strike = spawn_strike(commands, slot);

    commands
        .entity(slot)
        .insert(CommandSlot {
            kind,
            strike,
            click: None,
        })
        .observe(on_slot_click);
}

fn spawn_strike(commands: &mut Commands, parent: Entity) -> Entity {
    commands
        .spawn((
            SlotStrike,
            Node {
                display: Display::None,
                position_type: PositionType::Absolute,
                left: Val::Percent(STRIKE_LEFT),
                top: Val::Percent(50.0),
                width: Val::Percent(STRIKE_SPAN),
                height: Val::Px(STRIKE_THICKNESS),
                ..default()
            },
            BackgroundColor(theme::ENEMY),
            UiTransform::from_rotation(Rot2::FRAC_PI_4),
            Pickable::IGNORE,
            ChildOf(parent),
        ))
        .id()
}

/// One observer for every slot: what happens is decided by `CommandSlot::click`,
/// which `sync_command_buttons` keeps up to date. Combat skill slots arm a skill,
/// builder buttons act on the tile the builder stands on, city buttons hire.
fn on_slot_click(
    mut click: On<PointerClick>,
    slots: Query<&CommandSlot>,
    mut combat_ui: ResMut<CombatUiState>,
    mut actions: MessageWriter<Action>,
) {
    click.propagate(false);
    let Ok(slot) = slots.get(click.entity) else {
        return;
    };
    match slot.click {
        Some(SlotClick::ArmSkill(skill)) => combat_ui.armed_skill = skill,
        Some(SlotClick::Gather(pos)) => {
            actions.write(Action::Gather { resource_pos: pos });
        }
        Some(SlotClick::Build(pos, building_type)) => {
            actions.write(Action::Build {
                builder_pos: pos,
                building_pos: pos,
                building_type,
            });
        }
        Some(SlotClick::Spawn(city_pos, unit_type)) => {
            actions.write(Action::SpawnUnit {
                city_pos,
                unit_type,
            });
        }
        None => {}
    }
}
