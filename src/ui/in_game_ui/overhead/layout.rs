//! Screen-space geometry of the overhead menu.
//!
//! The root is a fixed-size, transparent box. Every action circle is absolutely
//! positioned inside it, so the arc is pure layout and does not depend on the
//! number of children. To tune the arc, edit the constants below — nothing else
//! has to change.

use bevy::picking::Pickable;
use bevy::prelude::*;

use crate::app::AppState;
use crate::world::components::TileLayer;

use super::menu::{OverheadMenu, OverheadMenuRoot};

/// Width of the transparent root. Wide enough for three circles.
pub(super) const MENU_WIDTH: f32 = 220.0;
/// Height of the transparent root. Side buttons sit lower than the center one.
pub(super) const MENU_HEIGHT: f32 = 92.0;
/// Diameter of one action circle.
pub(super) const BUTTON_SIZE: f32 = 44.0;
/// Distance from the top of the root to the center button.
pub(super) const BUTTON_TOP: f32 = 8.0;
/// Horizontal distance between circle centers.
pub(super) const ACTION_SPACING: f32 = 58.0;
/// How much lower the outer circles sit above the center (the arc depth).
pub(super) const ARC_DEPTH: f32 = 16.0;
/// Gap between the bottom of the menu and the selected layer.
pub(super) const OVERHEAD_GAP: f32 = 10.0;

/// How far a circle rises while popping in, in percent of its own height.
pub(super) const POP_RISE_PERCENT: f32 = 45.0;
/// Delay between two neighbouring circles starting their pop.
pub(super) const POP_STAGGER_SECS: f32 = 0.07;
/// Duration of one circle's pop.
pub(super) const POP_DURATION_SECS: f32 = 0.24;

/// Spawns the single menu root. Buttons are spawned/despawned by
/// [`super::menu::sync_overhead_menu`] when the selection changes.
pub(crate) fn spawn_overhead_ui(commands: &mut Commands) {
    commands.spawn((
        OverheadMenuRoot,
        OverheadMenu::default(),
        Node {
            position_type: PositionType::Absolute,
            left: Val::Px(0.0),
            top: Val::Px(0.0),
            width: Val::Px(MENU_WIDTH),
            height: Val::Px(MENU_HEIGHT),
            display: Display::None,
            ..default()
        },
        Pickable::IGNORE,
        GlobalZIndex(20),
        DespawnOnExit(AppState::InGameRenderer),
    ));
}

/// Center offset of circle `index` in a row of `count` circles.
///
/// `x` is horizontal, `y` grows downwards. The center circle is highest, the
/// outer ones drop by [`ARC_DEPTH`], which makes a shallow arch above the tile.
pub(super) fn arc_offset(index: usize, count: usize) -> Vec2 {
    let center = (count as f32 - 1.0) * 0.5;
    let offset = index as f32 - center;
    let x = offset * ACTION_SPACING;

    let y = if count > 1 && center > 0.0 {
        ARC_DEPTH * (offset / center).powi(2)
    } else {
        0.0
    };

    Vec2::new(x, y)
}

/// World-space height of the anchor point above the tile center.
///
/// The models are scaled differently per layer, so each layer gets its own
/// multiplier. Tweak these values if an action menu sits too low or too high.
pub(super) fn head_height(layer: TileLayer, tile_size: f32) -> f32 {
    let factor = match layer {
        TileLayer::Terrain => 0.15,
        TileLayer::Resource => 0.45,
        TileLayer::Building => 0.90,
        TileLayer::Unit => 1.10,
        TileLayer::Fog => 0.0,
    };
    tile_size * factor
}
