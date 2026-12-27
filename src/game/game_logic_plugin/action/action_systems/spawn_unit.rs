use bevy::math::IVec2;

use crate::game::game_logic_plugin::action::action_systems::ActionCtx;
use crate::game::game_logic_plugin::action::action_systems::fog_update::fog_update;
use crate::game::game_logic_plugin::action::rules::spawn_rules::{
    discounted_cost, hire_level, spawn_discount_percent,
};
use crate::world::components::{GameMode, Id};
use crate::world::events::action_messages::RevealSource;
use crate::world::game_resources::building_map::BuildingMap;
use crate::world::game_resources::data::buffs_and_debuffs::{Buffs, Debuffs};
use crate::world::game_resources::data::unit::{
    CombatUnit, HELPER, Helper, MovementPointsMax, UnitType,
};
use crate::world::game_resources::terrain_map::TerrainMap;
use crate::world::game_resources::unit_map::UnitsMap;
use crate::world::grid::tile;

/// Hires a unit in the city at `pos`; it appears on a free adjacent tile.
pub fn spawn_unit(ctx: &mut ActionCtx, pos: IVec2, unit_type: UnitType) {
    let Some((x, y)) = tile(pos, ctx.terrain.size) else {
        return;
    };
    let Some(city) = ctx.buildings_map.get(x, y) else {
        return;
    };
    let (city_id, city_race, building_type, building_level, spawn_capacity) = {
        let Ok((city_id, city_race, building_type, building_level, levels)) =
            ctx.buildings.get(city)
        else {
            return;
        };
        (
            *city_id,
            city_race.clone(),
            *building_type,
            *building_level,
            levels.stats(*building_level).spawn_capacity(),
        )
    };
    let Some(current_player) = ctx.turn_manager.current_player else {
        return;
    };
    if city_id != current_player.id {
        return;
    }
    // The building decides whether it can hire this unit and at which level.
    let Some(level) = hire_level(building_type, building_level, unit_type) else {
        return;
    };
    let discount = spawn_discount_for(ctx, city_id);
    let Some((nx, ny)) = find_free_adjacent(&ctx.terrain, &ctx.units_map, &ctx.buildings_map, x, y)
    else {
        return;
    };
    let Some(player) = ctx.players.0.iter_mut().find(|p| p.id == city_id) else {
        return;
    };
    if !player.unit_level_unlocked(unit_type, level) {
        return;
    }

    match unit_type {
        // Helper: a single archetype, so its level is irrelevant.
        UnitType::Helper => {
            let cost = discounted_cost(HELPER.unit_cost.0, discount);
            if player.gold < cost {
                return;
            }

            if matches!(ctx.turn_manager.game_mode, GameMode::Online) {
                // TODO: send http request
            }

            player.gold -= cost;

            let entity = ctx
                .commands
                .spawn((
                    Helper {
                        player_id: city_id,
                        player_race: city_race.clone(),
                        unit_data: HELPER,
                        active_buffs: Buffs::default(),
                        active_debuffs: Debuffs::default(),
                    },
                    MovementPointsMax(HELPER.movement_points.0),
                ))
                .id();
            ctx.units_map.set(nx, ny, Some(entity));
            // ASSUMPTION: field name `field_of_view` (see questions).

            fog_update(
                ctx,
                IVec2::new(nx as i32, ny as i32),
                RevealSource::Unit,
                true,
            );
        }
        // Combat unit: only a spawning building offers these.
        unit_type => {
            if spawn_capacity == 0 {
                return;
            }
            let Some(units_data) = ctx.config.units_data.get(&city_race) else {
                return;
            };
            let data = &units_data.0[unit_type.index()];
            let Some(cost) = data.level_economy.level_cost(level) else {
                return;
            };
            let cost = discounted_cost(cost.new_level_cost, discount);
            if player.gold < cost {
                return;
            }

            if matches!(ctx.turn_manager.game_mode, GameMode::Online) {
                // TODO: send http request
            }

            player.gold -= cost;

            // Freshly hired units start with every ability ready, so the live
            // `cool_down_turns` is zeroed on this unit's copy of the abilities.
            let mut unit_data = data.clone();
            for ability in &mut unit_data.unique_level_abilities.0 {
                ability.cool_down_turns = 0;
            }

            let entity = ctx
                .commands
                .spawn((
                    CombatUnit {
                        player_id: city_id,
                        player_race: city_race.clone(),
                        level,
                        unit_data,
                        active_buffs: Buffs::default(),
                        active_debuffs: Debuffs::default(),
                    },
                    MovementPointsMax(data.movement_points.0),
                ))
                .id();
            ctx.units_map.set(nx, ny, Some(entity));
            fog_update(
                ctx,
                IVec2::new(nx as i32, ny as i32),
                RevealSource::Unit,
                true,
            );
        }
    }
}

/// Total hire discount from all of the player's Forges.
fn spawn_discount_for(ctx: &ActionCtx, player_id: Id) -> u16 {
    let mut total = 0u16;
    for slot in &ctx.buildings_map.map {
        let Some(entity) = *slot else { continue };
        let Ok((owner, _, building_type, level, _)) = ctx.buildings.get(entity) else {
            continue;
        };
        if *owner != player_id {
            continue;
        }
        total = total.saturating_add(spawn_discount_percent(*building_type, *level));
    }
    total.min(100)
}

fn find_free_adjacent(
    terrain: &TerrainMap,
    units_map: &UnitsMap,
    buildings_map: &BuildingMap,
    x: usize,
    y: usize,
) -> Option<(usize, usize)> {
    for (nx, ny) in crate::world::hex::neighbors(x, y, terrain.size) {
        if terrain.get_biome_type(nx, ny).is_none() {
            continue;
        }
        if units_map.is_some(nx, ny) || buildings_map.is_some(nx, ny) {
            continue;
        }
        return Some((nx, ny));
    }
    None
}
