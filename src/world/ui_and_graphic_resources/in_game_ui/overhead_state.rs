//! Shared state for the overhead action menu above the selected map layer.
//!
//! The menu itself is spawned and animated by `ui::in_game_ui::overhead`, but
//! the action set and the popup state live here because other systems may read
//! them too (for example a future hotkey router that opens the same popup).
//!
//! # Extending the menu
//!
//! 1. Add a variant to [`OverheadAction`].
//! 2. Put it into one of the ordered slices below (order is left-to-right on
//!    screen).
//! 3. Add its glyph / colour in `ui::in_game_ui::overhead::buttons`.
//!
//! Layers that should show no menu at all use an empty slice.

use bevy::prelude::{IVec2, Resource};

use crate::world::components::TileLayer;

/// One circle of the overhead menu.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum OverheadAction {
    Info,
    Upgrade,
    Delete,
}

impl OverheadAction {
    /// Action that must be confirmed before it is sent to the game logic.
    pub fn needs_confirmation(self) -> bool {
        matches!(self, Self::Upgrade | Self::Delete)
    }
}

/// The layer currently pointed at by the map selection.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct SelectedTarget {
    pub pos: IVec2,
    pub layer: TileLayer,
}

/// A centered modal opened from the overhead menu.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum OverheadPopup {
    /// Destructive / paid action waiting for a confirmation click.
    Confirm {
        action: OverheadAction,
        target: SelectedTarget,
    },
    /// Live information about the selected layer, read from the ECS.
    Info { target: SelectedTarget },
}

/// Popup currently shown in the center of the screen.
#[derive(Resource, Default, Debug)]
pub struct OverheadUiState {
    pub popup: Option<OverheadPopup>,
}

impl OverheadUiState {
    /// Closes any open modal.
    pub fn close(&mut self) {
        self.popup = None;
    }
}

// ---------------------------------------------------------------------------
// Per-layer action order
// ---------------------------------------------------------------------------

/// Unit: delete, info, upgrade (left to right).
pub const UNIT_ACTIONS: &[OverheadAction] = &[
    OverheadAction::Delete,
    OverheadAction::Info,
    OverheadAction::Upgrade,
];

/// Helper: delete, info. Helpers cannot level up, so they have no upgrade.
pub const HELPER_ACTIONS: &[OverheadAction] = &[OverheadAction::Delete, OverheadAction::Info];

/// Anything the local player does not own: info only.
pub const INFO_ONLY_ACTIONS: &[OverheadAction] = &[OverheadAction::Info];

/// Building: delete, info, upgrade (left to right).
pub const BUILDING_ACTIONS: &[OverheadAction] = &[
    OverheadAction::Delete,
    OverheadAction::Info,
    OverheadAction::Upgrade,
];

/// Resource: only info, centered.
pub const RESOURCE_ACTIONS: &[OverheadAction] = &[OverheadAction::Info];

/// Terrain: only info, centered.
pub const TERRAIN_ACTIONS: &[OverheadAction] = &[OverheadAction::Info];

/// Fog never gets an overhead menu.
pub const FOG_ACTIONS: &[OverheadAction] = &[];

/// Ordered actions shown above `layer`.
///
/// Change the constants above to reorder buttons or add/remove actions for a
/// layer; the UI picks the order up automatically.
pub fn actions_for(layer: TileLayer) -> &'static [OverheadAction] {
    match layer {
        TileLayer::Unit => UNIT_ACTIONS,
        TileLayer::Building => BUILDING_ACTIONS,
        TileLayer::Resource => RESOURCE_ACTIONS,
        TileLayer::Terrain => TERRAIN_ACTIONS,
        TileLayer::Fog => FOG_ACTIONS,
    }
}

/// Ordered actions for the selected target.
///
/// Foreign entities only expose info, and helper units skip the upgrade circle
/// because they cannot level up.
pub fn actions_for_target(
    layer: TileLayer,
    owned: bool,
    is_helper: bool,
) -> &'static [OverheadAction] {
    if !owned {
        INFO_ONLY_ACTIONS
    } else if is_helper && matches!(layer, TileLayer::Unit) {
        HELPER_ACTIONS
    } else {
        actions_for(layer)
    }
}
