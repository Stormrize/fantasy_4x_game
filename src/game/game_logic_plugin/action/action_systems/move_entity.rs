use crate::game::game_logic_plugin::action::action_systems::ActionCtx;
use crate::game::game_logic_plugin::action::action_systems::fog_update::fog_update;
use crate::game::game_logic_plugin::action::rules::move_rules::{
    check_move_validity, is_players_unit,
};
use crate::world::components::{GameMode, Id};
use crate::world::events::action_messages::{Clear, RevealSource};
use crate::world::events::render_action_messages::RenderMoveEntity;
use crate::world::game_resources::data::building::{BuildingEffect, BuildingType};
use crate::world::grid::tile;
use bevy::math::IVec2;
use bevy::prelude::Entity;

/// Moves a unit from `from` to `to`, spending movement points.
pub fn move_entity(ctx: &mut ActionCtx, from: IVec2, to: IVec2) {
    let size = ctx.terrain.size;
    let (Some((fx, fy)), Some((tx, ty))) = (tile(from, size), tile(to, size)) else {
        return;
    };

    let Some(unit) = ctx.units_map.get(fx, fy) else {
        ctx.clear.write(Clear);
        return;
    };
    let (unit_id, remaining_points) = {
        let Ok((_, id, _, points)) = ctx.movers.get(unit) else {
            ctx.clear.write(Clear);
            return;
        };
        (*id, points.0)
    };

    if !ctx
        .turn_manager
        .current_player
        .is_some_and(|current| is_players_unit(unit_id, current))
    {
        println!("Not your race");
        ctx.clear.write(Clear);
        return;
    }

    // Gate: moving between two owned gates is instant and costs no
    // movement points. Requires a pair — both entry and exit tiles belong to the player.
    if is_own_gate_pair(ctx, unit_id, fx, fy, tx, ty) {
        if ctx.units_map.is_some(tx, ty) {
            ctx.clear.write(Clear);
            return;
        }
        if matches!(ctx.turn_manager.game_mode, GameMode::Online) {
            // TODO: send http request
        }

        ctx.units_map.set(fx, fy, None);
        ctx.units_map.set(tx, ty, Some(unit));
        ctx.render_move.write(RenderMoveEntity {
            entity: unit,
            current_pos: from,
            new_pos: to,
        });
        ctx.clear.write(Clear);
        fog_update(ctx, to, RevealSource::Unit, true);
        return;
    }

    // Wall blocks passage through the tile.
    if building_type_at(ctx, tx, ty).is_some_and(|kind| kind.is_wall()) {
        println!("Wall blocks move");
        ctx.clear.write(Clear);
        return;
    }

    let Some(cost) = check_move_validity(
        &ctx.cost_grid,
        &ctx.units_map,
        remaining_points,
        from,
        to,
        &ctx.fog_map,
    ) else {
        println!("Not valid move");
        ctx.clear.write(Clear);
        return;
    };

    if matches!(ctx.turn_manager.game_mode, GameMode::Online) {
        // TODO: send http request
    }

    if let Ok((_, _, _, mut points)) = ctx.movers.get_mut(unit) {
        points.0 -= cost;
    }
    ctx.units_map.set(fx, fy, None);
    ctx.units_map.set(tx, ty, Some(unit));
    ctx.render_move.write(RenderMoveEntity {
        entity: unit,
        current_pos: from,
        new_pos: to,
    });
    ctx.clear.write(Clear);

    // Reveal around the NEW tile (the old one is empty now).
    fog_update(ctx, to, RevealSource::Unit, true);

    // Mine triggers when an enemy unit enters it.
    trigger_mine(ctx, unit, unit_id, tx, ty);
}

fn building_type_at(ctx: &ActionCtx, x: usize, y: usize) -> Option<BuildingType> {
    let entity = ctx.buildings_map.get(x, y)?;
    let (_, _, building_type, ..) = ctx.buildings.get(entity).ok()?;
    Some(*building_type)
}

fn own_building_type_at(ctx: &ActionCtx, x: usize, y: usize, owner: Id) -> Option<BuildingType> {
    let entity = ctx.buildings_map.get(x, y)?;
    let (building_id, _, building_type, ..) = ctx.buildings.get(entity).ok()?;
    (*building_id == owner).then_some(*building_type)
}

fn is_own_gate_pair(
    ctx: &ActionCtx,
    unit_id: Id,
    fx: usize,
    fy: usize,
    tx: usize,
    ty: usize,
) -> bool {
    if (fx, fy) == (tx, ty) {
        return false;
    }
    own_building_type_at(ctx, fx, fy, unit_id).is_some_and(|kind| kind.is_teleport_gate())
        && own_building_type_at(ctx, tx, ty, unit_id).is_some_and(|kind| kind.is_teleport_gate())
}

fn trigger_mine(ctx: &mut ActionCtx, unit: Entity, unit_id: Id, tx: usize, ty: usize) {
    let Some(mine_entity) = ctx.buildings_map.get(tx, ty) else {
        return;
    };
    let damage = {
        let Ok((owner, _, building_type, level, levels)) = ctx.buildings.get(mine_entity) else {
            return;
        };
        if *owner == unit_id || !building_type.is_mine() {
            return;
        }
        let BuildingEffect::Trap { damage } = levels.stats(*level).effect() else {
            return;
        };
        damage
    };

    let killed = if let Ok((_, _, _, _, mut hp, _, _, _, _)) = ctx.combat_units.get_mut(unit) {
        hp.0 = hp.0.saturating_sub(damage);
        hp.0 == 0
    } else if let Ok((_, _, mut stats)) = ctx.helpers.get_mut(unit) {
        stats.health = stats.health.saturating_sub(damage);
        stats.health == 0
    } else {
        false
    };

    ctx.buildings_map.set(tx, ty, None);
    ctx.commands.entity(mine_entity).despawn();

    if killed {
        ctx.units_map.set(tx, ty, None);
        ctx.commands.entity(unit).despawn();
    }
}
