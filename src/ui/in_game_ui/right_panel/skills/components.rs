use bevy::prelude::*;

use crate::world::game_resources::data::building::BuildingType;
use crate::world::game_resources::data::unit::UnitType;

/// Which of the command layouts is on screen.
#[derive(Component, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) enum CommandLayout {
    #[default]
    Combat,
    Helper,
    Building,
}

/// The animated container of all command layouts.
///
/// `layout` is kept while the panel slides out, so the content does not change
/// under the animation.
#[derive(Component, Default)]
pub(crate) struct SkillsPanel {
    pub(super) layout: CommandLayout,
    /// Whether the panel should be on screen.
    pub(super) open: bool,
    /// Animation progress: 0 = hidden, 1 = fully shown.
    pub(super) progress: f32,
}

/// What a slot stands for. The slot is fixed to this for its whole life, only
/// its availability changes.
#[derive(Clone, Copy, PartialEq)]
pub(crate) enum SlotKind {
    /// `0` is the basic attack, `1..` are the unit abilities.
    Skill(u8),
    Gather,
    Build(BuildingType),
    /// Fixed to a unit type; buildings only toggle availability, never the order.
    Spawn(UnitType),
}

/// What a click on a slot does right now. Written by `sync_command_buttons`.
#[derive(Clone, Copy, PartialEq)]
pub(crate) enum SlotClick {
    ArmSkill(u8),
    Gather(IVec2),
    Build(IVec2, BuildingType),
    Spawn(IVec2, UnitType),
}

/// One button of any layout.
#[derive(Component)]
pub(crate) struct CommandSlot {
    pub(super) kind: SlotKind,
    /// The diagonal strike child of this slot.
    pub(super) strike: Entity,
    /// `None` while the slot is not usable.
    pub(super) click: Option<SlotClick>,
}

/// Diagonal strike drawn over a slot that cannot be used.
#[derive(Component)]
pub(crate) struct SlotStrike;
