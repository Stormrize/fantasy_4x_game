use bevy::math::IVec2;

use crate::game::game_logic_plugin::action::action_systems::ActionCtx;
use crate::game::game_logic_plugin::ai::profile::AiProfile;
use crate::world::components::{Food, GameMode, Gold, Science};
use crate::world::events::render_action_messages::RenderGatherEntity;
use crate::world::game_resources::data::resource::CommonKind;
use crate::world::grid::tile;

/// A helper standing on a resource tile picks it up.
pub fn gather_entity(ctx: &mut ActionCtx, pos: IVec2) {
    let Some((x, y)) = tile(pos, ctx.resource_map.size) else {
        return;
    };
    let Some(gatherer) = ctx.units_map.get(x, y) else {
        return;
    };
    let Ok((helper_id, _, mut stats)) = ctx.helpers.get_mut(gatherer) else {
        return;
    };
    let helper_id = *helper_id;
    if stats.build_gather_points == 0 {
        return;
    }
    let Some(current_player) = ctx.turn_manager.current_player else {
        return;
    };
    if helper_id != current_player.id {
        return;
    }

    let Some(resource) = ctx.resource_map.get(x, y).cloned() else {
        return;
    };
    // Resources can only be taken by their owner.
    if resource.owner_id != Some(helper_id) {
        return;
    }
    let multiplier = AiProfile::income_multiplier_for(&ctx.config, current_player);
    let Some(player) = ctx.players.0.iter_mut().find(|p| p.id == helper_id) else {
        return;
    };

    let amount = ((resource.amount as f32) * multiplier).round() as u32;
    match resource.kind {
        CommonKind::Gold => {
            if matches!(ctx.turn_manager.game_mode, GameMode::Online) {
                // TODO: send http request
            }

            player.gold = player.gold.saturating_add(amount as Gold)
        }
        CommonKind::Food => {
            if matches!(ctx.turn_manager.game_mode, GameMode::Online) {
                // TODO: send http request
            }

            player.food = player.food.saturating_add(amount as Food)
        }
        CommonKind::Science => {
            if matches!(ctx.turn_manager.game_mode, GameMode::Online) {
                // TODO: send http request
            }

            player.science = player.science.saturating_add(amount as Science)
        }
    }

    ctx.resource_map.set(x, y, None);
    ctx.render_gather
        .write(RenderGatherEntity { entity: gatherer });
    stats.build_gather_points -= 1;
    if stats.build_gather_points == 0 {
        ctx.units_map.set(x, y, None);
        ctx.commands.entity(gatherer).despawn();
    }
}
