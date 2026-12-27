use bevy::math::IVec2;

use crate::game::game_logic_plugin::action::action_systems::ActionCtx;
use crate::world::components::GameMode;
use crate::world::components::TileLayer;
use crate::world::events::render_action_messages::RenderBuildEntity;
use crate::world::grid::tile;

/// Upgrades a building or a unit of the current player, paying gold.
pub fn upgrade_entity(ctx: &mut ActionCtx, pos: IVec2, layer: TileLayer) {
    let Some((x, y)) = tile(pos, ctx.terrain.size) else {
        return;
    };
    match layer {
        TileLayer::Building => upgrade_building(ctx, x, y),
        TileLayer::Unit => upgrade_unit(ctx, x, y),
        _ => {}
    }
}

fn upgrade_building(ctx: &mut ActionCtx, x: usize, y: usize) {
    let Some(entity) = ctx.buildings_map.get(x, y) else {
        return;
    };
    let Ok((id, _, building_type, mut level, levels)) = ctx.buildings.get_mut(entity) else {
        return;
    };
    // Paths branch buildings have no upgrades.
    if !building_type.has_upgrades() {
        return;
    }
    let Some(current_player) = ctx.turn_manager.current_player else {
        return;
    };
    if *id != current_player.id {
        return;
    }
    let Some(next) = level.next() else {
        return;
    };
    let Some(cost) = levels.next_upgrade_cost(*level) else {
        return;
    };

    let Some(player) = ctx.players.0.iter_mut().find(|p| p.id == *id) else {
        return;
    };
    if player.gold < cost {
        return;
    }

    if matches!(ctx.turn_manager.game_mode, GameMode::Online) {
        // TODO: send http request
    }

    player.gold -= cost;

    *level = next;
    ctx.render_build.write(RenderBuildEntity { entity });
}

fn upgrade_unit(ctx: &mut ActionCtx, x: usize, y: usize) {
    let Some(entity) = ctx.units_map.get(x, y) else {
        return;
    };
    let Ok((_, id, mut level, .., level_cost)) = ctx.combat_units.get_mut(entity) else {
        return;
    };
    let Some(current_player) = ctx.turn_manager.current_player else {
        return;
    };
    if *id != current_player.id {
        return;
    }

    let Some(next) = level.next() else {
        return;
    };

    let Some(level_cost) = level_cost.level_cost(*level) else {
        return;
    };

    let cost = level_cost.new_level_cost;

    let Some(player) = ctx.players.0.iter_mut().find(|p| p.id == *id) else {
        return;
    };
    if player.gold < cost {
        return;
    }

    if matches!(ctx.turn_manager.game_mode, GameMode::Online) {
        // TODO: send http request
    }

    player.gold -= cost;

    *level = next;
}
