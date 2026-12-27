use bevy::math::IVec2;

use crate::game::game_logic_plugin::action::action_systems::ActionCtx;
use crate::game::game_logic_plugin::action::action_systems::fog_update::fog_update;
use crate::world::components::GameMode;
use crate::world::events::action_messages::RevealSource;
use crate::world::events::render_action_messages::RenderBuildEntity;
use crate::world::game_resources::data::buffs_and_debuffs::{Buffs, Debuffs};
use crate::world::game_resources::data::building::{
    Building, BuildingData, BuildingEffect, BuildingLevel, BuildingPlacement, BuildingType,
    Fortified,
};
use crate::world::grid::tile;
use crate::world::rules::biome_matches;

/// Maximum hex distance from the builder to a bridge target tile. A bridge is
/// the only building that can be placed away from the builder: it is built on
/// void while the builder stands on the adjacent land.
const BRIDGE_BUILD_RANGE: u16 = 1;

/// Builder on `builder_pos` builds `building_type` on `building_pos`, spending
/// one build charge and gold. Every building except a bridge must be placed on
/// the builder's own tile. `Fortification` strengthens the existing own
/// building on `building_pos` instead of creating a new one.
pub fn build_entity(
    ctx: &mut ActionCtx,
    builder_pos: IVec2,
    building_pos: IVec2,
    building_type: BuildingType,
) {
    let Some((bx, by)) = tile(builder_pos, ctx.terrain.size) else {
        return;
    };
    let Some(builder) = ctx.units_map.get(bx, by) else {
        return;
    };
    let Ok((id, race, helper_stats)) = ctx.helpers.get(builder) else {
        return;
    };
    let builder_id = *id;
    let charges = helper_stats.build_gather_points;
    let Some(current_player) = ctx.turn_manager.current_player else {
        return;
    };
    if builder_id != current_player.id || charges == 0 {
        return;
    }
    let Some(building_data) = BuildingData::from_type(building_type) else {
        return;
    };

    if matches!(building_type.placement(), BuildingPlacement::Void) {
        if crate::world::hex::distance(builder_pos, building_pos) > BRIDGE_BUILD_RANGE {
            return;
        }
    } else if building_pos != builder_pos {
        return;
    }

    let Some((x, y)) = tile(building_pos, ctx.terrain.size) else {
        return;
    };
    let biome = ctx.terrain.get_biome(x, y).cloned();

    if building_data.building_type == BuildingType::Fortification {
        fortify_existing_building(
            ctx,
            builder,
            (bx, by),
            (x, y),
            builder_id,
            charges,
            building_data,
        );
        return;
    }

    if ctx.buildings_map.is_some(x, y) {
        return;
    }

    let placement_ok = match building_type.placement() {
        BuildingPlacement::Void => {
            let is_void = biome.as_ref().is_none();
            let touches_own_land =
                crate::world::hex::neighbors(x, y, ctx.terrain.size).any(|(nx, ny)| {
                    ctx.terrain
                        .get_biome(nx, ny)
                        .is_some_and(|b| b.id == builder_id)
                });
            is_void && touches_own_land
        }
        BuildingPlacement::ExistingOwnBuilding => false,
        _ => biome
            .as_ref()
            .is_some_and(|b| b.id == builder_id && biome_matches(building_type, b.biome_type)),
    };
    if !placement_ok {
        return;
    }

    let cost = building_data.build_cost();
    let Some(player) = ctx.players.0.iter_mut().find(|p| p.id == builder_id) else {
        return;
    };
    if !player.building_unlocked(building_type) || player.gold < cost {
        return;
    }

    if matches!(ctx.turn_manager.game_mode, GameMode::Online) {
        // TODO: send http request
    }

    player.gold -= cost;

    let entity = ctx
        .commands
        .spawn(Building {
            id: builder_id,
            player_race: race.clone(),
            level: BuildingLevel::Standard,
            building_data,
            active_buffs: Buffs::default(),
            active_debuffs: Debuffs::default(),
        })
        .id();
    ctx.buildings_map.set(x, y, Some(entity));
    ctx.render_build.write(RenderBuildEntity { entity });

    spend_build_charge(ctx, builder, bx, by, charges);

    let full = matches!(
        building_type,
        BuildingType::Capital
            | BuildingType::BarbarianCity
            | BuildingType::CapturedCity
            | BuildingType::RallyPoint
            | BuildingType::FieldCamp
    );
    fog_update(ctx, building_pos, RevealSource::Building, full);
}

/// Fortification strengthens an existing building of the owner and spends one
/// builder charge. A building cannot be fortified twice.
#[allow(clippy::too_many_arguments)]
fn fortify_existing_building(
    ctx: &mut ActionCtx,
    builder: bevy::prelude::Entity,
    builder_xy: (usize, usize),
    building_xy: (usize, usize),
    builder_id: crate::world::components::Id,
    charges: u8,
    building_data: BuildingData,
) {
    let (bx, by) = builder_xy;
    let (x, y) = building_xy;
    let Some(target) = ctx.buildings_map.get(x, y) else {
        return;
    };
    let Ok((owner, _, target_type, _, _)) = ctx.buildings.get(target) else {
        return;
    };
    if *owner != builder_id || matches!(target_type, BuildingType::Fortification) {
        return;
    }
    if ctx.fortified.get(target).is_ok() {
        return;
    }
    let BuildingEffect::Fortify {
        health: health_bonus,
        defense: defense_bonus,
    } = building_data.stats(BuildingLevel::Standard).effect()
    else {
        return;
    };

    let cost = building_data.build_cost();
    let Some(player) = ctx.players.0.iter_mut().find(|p| p.id == builder_id) else {
        return;
    };
    if player.gold < cost {
        return;
    }

    if matches!(ctx.turn_manager.game_mode, GameMode::Online) {
        // TODO: send http request
    }

    player.gold -= cost;
    ctx.commands.entity(target).insert(Fortified {
        health_bonus,
        defense_bonus,
    });
    ctx.render_build.write(RenderBuildEntity { entity: target });
    spend_build_charge(ctx, builder, bx, by, charges);
}

fn spend_build_charge(
    ctx: &mut ActionCtx,
    builder: bevy::prelude::Entity,
    x: usize,
    y: usize,
    charges: u8,
) {
    let Ok((_, _, mut helper_stats)) = ctx.helpers.get_mut(builder) else {
        return;
    };
    helper_stats.build_gather_points = charges.saturating_sub(1);
    let exhausted = helper_stats.build_gather_points == 0;

    if exhausted {
        // The builder is used up and disappears.
        ctx.units_map.set(x, y, None);
        ctx.commands.entity(builder).despawn();
    }
}
