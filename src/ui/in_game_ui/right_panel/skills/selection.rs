use bevy::prelude::*;

use super::CommandContext;
use super::components::CommandLayout;
use crate::game::game_logic_plugin::action::rules::spawn_rules::hireable_units;
use crate::world::components::TileLayer;
use crate::world::components::{Id, PlayerRace};
use crate::world::game_resources::building_map::BuildingMap;
use crate::world::game_resources::data::building::{BuildingLevel, BuildingType};
use crate::world::game_resources::data::unit::{
    HelperBasicStats, LevelAbilities, UnitLevel, UnitType,
};
use crate::world::game_resources::unit_map::UnitsMap;
use crate::world::grid::tile;

pub(super) type SelectedUnitQuery<'w, 's> = Query<
    'w,
    's,
    (
        &'static Id,
        &'static PlayerRace,
        &'static UnitType,
        Option<&'static UnitLevel>,
        Option<&'static LevelAbilities>,
        Option<&'static HelperBasicStats>,
    ),
>;

/// The building at the active selection, used to decide what it can hire.
pub(super) type BuildingQuery<'w, 's> = Query<
    'w,
    's,
    (
        &'static Id,
        &'static PlayerRace,
        &'static BuildingType,
        &'static BuildingLevel,
    ),
>;

/// What the active selection points at.
#[derive(Clone, Copy)]
pub(super) enum Selection {
    Unit(Entity),
    Building(Entity),
}

/// Resolves the tile selected on the map. The command panel follows it; the
/// codex sidebar's inspected cell is independent.
pub(super) fn selection_at(ctx: &CommandContext<'_, '_>) -> Option<(Selection, IVec2)> {
    let pos = ctx.map.pos?;
    let layer = ctx.map.layer?;
    match layer {
        TileLayer::Unit => unit_at(&ctx.units_map, pos).map(|e| (Selection::Unit(e), pos)),
        TileLayer::Building => {
            building_at(&ctx.buildings_map, pos).map(|e| (Selection::Building(e), pos))
        }
        _ => None,
    }
}

/// Layout the current selection needs, or `None` when the panel has nothing to
/// show (nothing selected, a unit or building that does not belong to the local
/// player, or a building without hire commands for the player).
pub(super) fn layout_for_selection(
    ctx: &CommandContext<'_, '_>,
    units: &SelectedUnitQuery,
    buildings: &BuildingQuery,
) -> Option<CommandLayout> {
    let (selection, _) = selection_at(ctx)?;
    match selection {
        Selection::Unit(entity) => {
            let (id, _, kind, ..) = units.get(entity).ok()?;
            // Enemy units have no commands for the local player.
            if *id != ctx.config.player.id {
                return None;
            }
            Some(if matches!(kind, UnitType::Helper) {
                CommandLayout::Helper
            } else {
                CommandLayout::Combat
            })
        }
        Selection::Building(entity) => {
            let (id, _, kind, _) = buildings.get(entity).ok()?;
            // Enemy buildings have no hire commands for the local player.
            let hireable = *id == ctx.config.player.id && !hireable_units(*kind).is_empty();
            hireable.then_some(CommandLayout::Building)
        }
    }
}

fn unit_at(units_map: &UnitsMap, pos: IVec2) -> Option<Entity> {
    let (x, y) = tile(pos, units_map.size)?;
    units_map.get(x, y)
}

fn building_at(buildings_map: &BuildingMap, pos: IVec2) -> Option<Entity> {
    let (x, y) = tile(pos, buildings_map.size)?;
    buildings_map.get(x, y)
}
