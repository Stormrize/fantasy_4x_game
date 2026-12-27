use bevy::math::IVec2;

use crate::game::game_logic_plugin::action::action_systems::ActionCtx;
use crate::world::components::GameMode;
use crate::world::components::TileLayer;
use crate::world::game_resources::data::building::BuildingType;
use crate::world::grid::tile;

/// deletes a building or a unit of the current player.
pub fn delete_entity(ctx: &mut ActionCtx, pos: IVec2, layer: TileLayer) {
    let Some((x, y)) = tile(pos, ctx.terrain.size) else {
        return;
    };
    match layer {
        TileLayer::Building => delete_building(ctx, x, y),
        TileLayer::Unit => delete_unit(ctx, x, y),
        _ => {}
    }
}

fn delete_building(ctx: &mut ActionCtx, x: usize, y: usize) {
    let Some(entity) = ctx.buildings_map.get(x, y) else {
        return;
    };
    let Ok((id, _, building_type, _, _)) = ctx.buildings.get(entity) else {
        return;
    };

    if matches!(building_type, BuildingType::Capital) {
        return;
    }

    let Some(current_player) = ctx.turn_manager.current_player else {
        return;
    };
    if *id != current_player.id {
        return;
    }

    if matches!(ctx.turn_manager.game_mode, GameMode::Online) {
        // TODO: send http request
    }

    ctx.commands.entity(entity).despawn();

    ctx.buildings_map.set(x, y, None);
}

fn delete_unit(ctx: &mut ActionCtx, x: usize, y: usize) {
    let Some(entity) = ctx.units_map.get(x, y) else {
        return;
    };
    let Ok(id) = ctx.all_units.get(entity) else {
        return;
    };
    let Some(current_player) = ctx.turn_manager.current_player else {
        return;
    };
    if *id != current_player.id {
        return;
    }
    if matches!(ctx.turn_manager.game_mode, GameMode::Online) {
        // TODO: send http request
    }

    ctx.commands.entity(entity).despawn();
    ctx.units_map.set(x, y, None);
}
