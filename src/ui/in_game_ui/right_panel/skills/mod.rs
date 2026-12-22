//! Command icons for the current selection.
//!
//! The skills panel is only on screen while something usable is selected, and
//! slides in/out when that changes. While open it shows one of three layouts:
//!
//! - Combat units: four skill slots, always visible. A slot holding a skill the
//!   unit has not learned yet is dimmed and crossed out; an empty slot is a grey
//!   frame.
//! - Builders: one large gather button plus six building buttons. A button that
//!   the builder cannot use right now is dimmed and crossed out.
//! - City buildings: four spawn buttons, one per unit archetype.
//!
//! Module map:
//!
//! - `components`   markers and slot state
//! - `selection`    what the map selection points at, and which layout it needs
//! - `availability` rules mirroring `gather_entity` / `build_entity` / `spawn_unit`
//! - `view`         turns the selection into one [`view::SlotView`] per slot
//! - `spawn`        builds the UI tree and the click observer
//! - `sync`         `update_command_layout` (on selection change) and `sync_command_buttons` (icons, every frame while open)
//! - `animation`    slide in / out

mod animation;
mod availability;
mod components;
mod selection;
mod spawn;
mod sync;
mod view;

pub(crate) use animation::animate_skills_panel;
pub(crate) use spawn::spawn_command_panel;
pub(crate) use sync::{sync_command_buttons, update_command_layout};

use bevy::ecs::system::SystemParam;
use bevy::prelude::*;

use crate::world::components::AlreadySelectedTile;
use crate::world::components::Id;
use crate::world::game_configs::{GameLogicConfig, Players, UiConfig};
use crate::world::game_resources::building_map::BuildingMap;
use crate::world::game_resources::data::building::{BuildingLevel, BuildingType};
use crate::world::game_resources::resource_map::ResourceMap;
use crate::world::game_resources::terrain_map::TerrainMap;
use crate::world::game_resources::unit_map::UnitsMap;

/// Combat units get the basic attack plus up to three abilities.
const COMBAT_SLOT_COUNT: usize = 4;

/// Background of a slot that cannot be used right now.
const EMPTY_SLOT_BG: Color = Color::srgba(0.20, 0.20, 0.20, 0.55);
/// Tint of a usable icon.
const ICON_TINT: Color = Color::srgb(0.721, 0.525, 0.04);
/// Tint of a disabled icon.
const LOCKED_TINT: Color = Color::srgba(0.32, 0.32, 0.32, 0.55);

/// Resources shared by the command-panel systems.
#[derive(SystemParam)]
pub(crate) struct CommandContext<'w, 's> {
    map: Res<'w, AlreadySelectedTile>,
    units_map: Res<'w, UnitsMap>,
    config: Res<'w, GameLogicConfig>,
    races: Res<'w, UiConfig>,
    terrain: Res<'w, TerrainMap>,
    buildings_map: Res<'w, BuildingMap>,
    resources_map: Res<'w, ResourceMap>,
    players: Res<'w, Players>,
    building_levels: Query<'w, 's, (&'static Id, &'static BuildingType, &'static BuildingLevel)>,
}
