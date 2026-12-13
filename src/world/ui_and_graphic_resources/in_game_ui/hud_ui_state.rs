use bevy::ecs::{component::Component, resource::Resource};

/// Root nodes whose visibility is driven by the game phase and overlay flags.
#[derive(Component, Clone, Copy, PartialEq, Eq)]
pub enum HudPart {
    EndTurn,
    CombatBar,
    CombatHelp,
    Burger,
    Relations,
}

/// Overlay flags controlled by the HUD buttons.
#[derive(Resource)]
pub struct HudUiState {
    pub burger_open: bool,
    pub relations_open: bool,
    pub combat_help_open: bool,
    /// Whether the left information sidebar is visible.
    pub sidebar_open: bool,
}

impl Default for HudUiState {
    fn default() -> Self {
        Self {
            burger_open: false,
            relations_open: false,
            combat_help_open: false,
            sidebar_open: true,
        }
    }
}
