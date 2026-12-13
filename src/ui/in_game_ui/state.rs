//! Marker components and small resources shared by the in-game HUD modules.

use bevy::prelude::*;
/// Marker for the persistent left codex sidebar. Its content is a static
/// glossary and does not depend on the current game phase.
#[derive(Component)]
pub struct HudSidebar;

/// Container with one row per player in the relations overlay.
#[derive(Component)]
pub struct RelationsBody;

/// Text value of one of the top-bar resource pills.
#[derive(Component, Clone, Copy, PartialEq, Eq)]
pub enum ResourceKind {
    Gold,
    Food,
    Science,
}

/// Small `+N` income label shown next to a top-bar resource value.
#[derive(Component, Clone, Copy, PartialEq, Eq)]
pub struct ResourceIncomeKind(pub ResourceKind);

/// Fill node of the mana bar.
#[derive(Component)]
pub struct ManaFill;

/// `current / maximum` text of the mana bar.
#[derive(Component)]
pub struct ManaValueText;

/// Chip that says whose turn it is right now.
#[derive(Component)]
pub struct TurnStatusText;

/// Own-unit navigation button in the combat bar.
#[derive(Component, Clone, Copy)]
pub enum ArmyNav {
    First,
    Previous,
    Next,
    Last,
}

/// Local (not yet simulated) combat planning state.
#[derive(Resource, Default)]
pub struct CombatUiState {
    /// `0` — basic attack, `1..=3` — unit abilities.
    pub armed_skill: u8,
}
