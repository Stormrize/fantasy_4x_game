use bevy::prelude::*;

use super::CommandContext;
use super::components::SlotKind;
use crate::game::game_logic_plugin::action::rules::spawn_rules::{
    discounted_cost, hire_level, spawn_discount_percent,
};
use crate::world::components::{Gold, Id, PlayerRace};
use crate::world::game_resources::data::biome::BiomeType;
use crate::world::game_resources::data::building::{
    BuildingData, BuildingLevel, BuildingPlacement, BuildingType,
};
use crate::world::game_resources::data::resource::ResourceType;
use crate::world::game_resources::data::unit::{HELPER, UnitType};
use crate::world::grid::tile;
use crate::world::rules::biome_matches;

/// `skill == 0` is the always-available basic action; `1..` maps to the unit's
/// abilities, of which a unit knows one more per level.
pub(super) fn skill_unlocked(skill: usize, unlocked_abilities: usize) -> bool {
    skill == 0 || skill - 1 < unlocked_abilities
}

/// Whether a builder can use a gather/build slot from the tile it stands on.
/// The unit has to belong to the local player, exactly like the checks in
/// `gather_entity` and `build_entity` do with `current_player`.
pub(super) fn helper_action_available(
    ctx: &CommandContext<'_, '_>,
    pos: Option<IVec2>,
    unit_id: Option<Id>,
    charges: u8,
    kind: SlotKind,
) -> bool {
    let Some(pos) = pos else {
        return false;
    };
    let Some(player_id) = unit_id.filter(|id| *id == ctx.config.player.id) else {
        return false;
    };
    match kind {
        SlotKind::Gather => can_gather(ctx, pos, player_id, charges),
        SlotKind::Build(building) => can_build(ctx, pos, player_id, building, charges),
        _ => false,
    }
}

/// Mirrors `gather_entity`: the helper needs a charge left, and a common
/// resource can only be taken by the player that owns it. Rare resources are
/// free for anyone to pick up.
fn can_gather(ctx: &CommandContext<'_, '_>, pos: IVec2, player_id: Id, charges: u8) -> bool {
    if charges == 0 {
        return false;
    }
    let Some((x, y)) = tile(pos, ctx.resources_map.size) else {
        return false;
    };
    match ctx.resources_map.get(x, y) {
        None => false,
        Some(ResourceType::Rare(_)) => true,
        Some(ResourceType::Common(common)) => common.owner_id == Some(player_id),
    }
}

/// Mirrors the checks in `build_entity`: charges, biome ownership, matching
/// biome, empty tile and gold.
fn can_build(
    ctx: &CommandContext<'_, '_>,
    pos: IVec2,
    player_id: Id,
    building: BuildingType,
    charges: u8,
) -> bool {
    if charges == 0 {
        return false;
    }
    let Some((x, y)) = tile(pos, ctx.terrain.size) else {
        return false;
    };
    let biome = ctx.terrain.get_biome(x, y);

    match building.placement() {
        BuildingPlacement::ExistingOwnBuilding => {
            if ctx.buildings_map.is_some(x, y) {
                // Fortification is placed on an existing building.
            } else {
                return false;
            }
        }
        BuildingPlacement::Void => {
            if biome.is_some_and(|b| b.biome_type != BiomeType::Ground)
                || ctx.buildings_map.is_some(x, y)
            {
                return false;
            }
            let touches_own =
                crate::world::hex::neighbors(x, y, ctx.terrain.size).any(|(nx, ny)| {
                    ctx.terrain
                        .get_biome(nx, ny)
                        .is_some_and(|b| b.id == player_id)
                });
            if !touches_own {
                return false;
            }
        }
        _ => {
            let Some(biome) = biome else {
                return false;
            };
            // A builder may only build inside a biome it owns.
            if biome.id != player_id || ctx.buildings_map.is_some(x, y) {
                return false;
            }
            // The unique building has no per-race data yet, so it is offered everywhere.
            if matches!(building, BuildingType::UniqueRaceBuilding) {
                return true;
            }
            if !biome_matches(building, biome.biome_type) {
                return false;
            }
        }
    }

    let Some(data) = BuildingData::from_type(building) else {
        return false;
    };
    player_gold(ctx, player_id) >= data.build_cost()
}

/// Whether the selected building can hire `unit_type` right now.
///
/// Mirrors the checks in `spawn_unit`: the building must offer the unit type,
/// and the local player must afford it at the level the building produces.
pub(super) fn spawn_available(
    ctx: &CommandContext<'_, '_>,
    building: Option<(BuildingType, BuildingLevel)>,
    race: Option<&PlayerRace>,
    unit_type: UnitType,
) -> bool {
    let (Some((kind, level)), Some(race)) = (building, race) else {
        return false;
    };
    let Some(unit_level) = hire_level(kind, level, unit_type) else {
        return false;
    };
    let discount = spawn_discount_for(ctx, ctx.config.player.id);
    let cost = match unit_type {
        UnitType::Helper => discounted_cost(HELPER.unit_cost.0, discount),
        _ => {
            let Some(units_data) = ctx.config.units_data.get(race) else {
                return false;
            };
            let Some(data) = units_data.0.get(unit_type.index()) else {
                return false;
            };
            let Some(cost) = data.level_economy.level_cost(unit_level) else {
                return false;
            };
            discounted_cost(cost.new_level_cost, discount)
        }
    };
    player_gold(ctx, ctx.config.player.id) >= cost
}

fn spawn_discount_for(ctx: &CommandContext<'_, '_>, player_id: Id) -> u16 {
    let mut total = 0u16;
    for slot in &ctx.buildings_map.map {
        let Some(entity) = *slot else { continue };
        let Ok((owner, building_type, level)) = ctx.building_levels.get(entity) else {
            continue;
        };
        if *owner != player_id {
            continue;
        }
        total = total.saturating_add(spawn_discount_percent(*building_type, *level));
    }
    total.min(100)
}

fn player_gold(ctx: &CommandContext<'_, '_>, player_id: Id) -> Gold {
    ctx.players
        .0
        .iter()
        .find(|player| player.id == player_id)
        .map(|player| player.gold)
        .unwrap_or(0)
}
