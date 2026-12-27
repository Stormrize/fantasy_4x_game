//! World upkeep after a complete turn round.
//!
//! A round — every player acting once, followed by combat simulation — is
//! resolved in a single pass, so upkeep is applied to *all* players together
//! instead of one player at a time:
//!
//! * movement points are reset and re-applied with movement effects;
//! * ability cooldowns tick down;
//! * buffs/debuffs advance (and may damage or despawn units);
//! * income, unit food upkeep and mana are collected.
//!
//! It runs through `Action::UpdateWorld`, which the combat resolver enqueues
//! once after the round's `Action::Attack` messages have been applied.

use crate::game::game_logic_plugin::action::action_systems::ActionCtx;
use crate::game::game_logic_plugin::action::action_systems::effects::{
    EffectTarget, advance_buff, advance_debuff,
};
use crate::game::game_logic_plugin::ai::profile::AiProfile;
use crate::world::components::{Food, GameMode, Gold, Id, PlayerType, Science};
use crate::world::game_configs::{GameLogicConfig, Player};
use crate::world::game_resources::data::buffs_and_debuffs::{Buff, Debuff};
use crate::world::game_resources::data::building::BuildingEffect;
use crate::world::game_resources::data::unit::HELPER_FOOD_UPKEEP;

/// Round upkeep for every player.
pub fn update_world(ctx: &mut ActionCtx) {
    // Timers first: an effect that expires now should not keep modifying the
    // unit during this round's reset.
    advance_units(ctx);

    // Movement is rebuilt from the maximum plus the net movement effect, so
    // movement buffs/debuffs survive the reset.
    reset_movement_points(ctx);
    apply_movement_modifiers(ctx);

    // Economy and support buildings.
    collect_income(ctx);
    heal_units(ctx);
}

fn reset_movement_points(ctx: &mut ActionCtx) {
    for (_, _, max, mut movement) in ctx.movers.iter_mut() {
        movement.0 = max.0;
    }
}

fn apply_movement_modifiers(ctx: &mut ActionCtx) {
    let size = ctx.units_map.size;
    for (entity, id, max, mut movement) in ctx.movers.iter_mut() {
        let mut bonus: i32 = 0;
        if let Ok((_, _, _, _, _, _, buffs, debuffs, _)) = ctx.combat_units.get(entity) {
            for entry in &buffs.0 {
                if entry.turns_offset() == 0
                    && let Buff::MovementBuff {
                        movement_points, ..
                    } = entry
                {
                    bonus += i32::from(*movement_points);
                }
            }
            for entry in &debuffs.0 {
                if entry.turns_offset() == 0
                    && let Debuff::Slowdown {
                        movement_points, ..
                    } = entry
                {
                    bonus -= i32::from(*movement_points);
                }
            }
        }

        // Road grants +1 movement to a unit standing on its own road tile.
        let mut road_bonus: i32 = 0;
        if let Some(index) = ctx
            .units_map
            .map
            .iter()
            .position(|slot| *slot == Some(entity))
        {
            let (row, col) = (index / size, index % size);
            if let Some(building) = ctx.buildings_map.get(row, col)
                && let Ok((owner, _, _, level, levels)) = ctx.buildings.get(building)
                && *owner == *id
                && let BuildingEffect::Road { movement_bonus } = levels.stats(*level).effect()
            {
                road_bonus = i32::from(movement_bonus);
            }
        }

        movement.0 = (max.0 as i32 + bonus + road_bonus).max(0) as u16;
    }
}

fn advance_units(ctx: &mut ActionCtx) {
    for (
        entity,
        _id,
        _level,
        mut stats,
        mut hp,
        mut abilities,
        mut active_buffs,
        mut active_debuffs,
        _cost,
    ) in ctx.combat_units.iter_mut()
    {
        // Cooldowns tick once per round.
        for ability in &mut abilities.0 {
            ability.cool_down_turns = ability.cool_down_turns.saturating_sub(1);
        }

        // Advance buffs/debuffs in a scope so the borrow of `hp` ends before
        // the death check below.
        let dead = {
            let mut target = EffectTarget::new(&mut stats, &mut hp);

            let buffs = std::mem::take(&mut active_buffs.0);
            for mut entry in buffs {
                if advance_buff(&mut target, &mut entry, &mut active_debuffs) {
                    active_buffs.0.push(entry);
                }
            }

            let debuffs = std::mem::take(&mut active_debuffs.0);
            for mut entry in debuffs {
                if advance_debuff(&mut target, &mut entry) {
                    active_debuffs.0.push(entry);
                }
            }

            target.hp.0 == 0
        };

        // Damage-over-time can kill a unit.
        if dead {
            if let Some(index) = ctx
                .units_map
                .map
                .iter()
                .position(|slot| *slot == Some(entity))
            {
                ctx.units_map.map[index] = None;
            }
            ctx.commands.entity(entity).despawn();
        }
    }
}

/// Total effects of all of the player's buildings for the round.
#[derive(Default, Clone, Copy)]
struct BuildingTotals {
    gold: u32,
    food: u32,
    science: u32,
    maintenance: u32,
    max_mana: u16,
    mana_regen: u16,
    mana_per_kill: u16,
    heal: u16,
}

fn building_totals(ctx: &ActionCtx, player_id: Id) -> BuildingTotals {
    let mut totals = BuildingTotals::default();
    for slot in &ctx.buildings_map.map {
        let Some(entity) = *slot else { continue };
        let Ok((building_id, _, _, level, levels)) = ctx.buildings.get(entity) else {
            continue;
        };
        if *building_id != player_id {
            continue;
        }
        let stats = levels.stats(*level);
        totals.gold += stats.gold() as u32;
        totals.food += stats.food() as u32;
        totals.science += stats.science() as u32;
        totals.maintenance += stats.maintenance() as u32;
        match stats.effect() {
            BuildingEffect::MaxMana { amount } => {
                totals.max_mana = totals.max_mana.saturating_add(amount);
            }
            BuildingEffect::ManaRegen { amount } => {
                totals.mana_regen = totals.mana_regen.saturating_add(amount);
            }
            BuildingEffect::SoulCollector { mana_per_kill } => {
                totals.mana_per_kill = totals.mana_per_kill.saturating_add(mana_per_kill);
            }
            BuildingEffect::Heal { health } => {
                totals.heal = totals.heal.saturating_add(health);
            }
            _ => {}
        }
    }
    totals
}

fn collect_income(ctx: &mut ActionCtx) {
    let player_ids: Vec<Id> = ctx.players.0.iter().map(|p| p.id).collect();
    let totals: Vec<(Id, BuildingTotals)> = player_ids
        .into_iter()
        .map(|id| (id, building_totals(ctx, id)))
        .collect();
    let upkeeps = unit_food_upkeep(ctx);

    for data in ctx.players.0.iter_mut() {
        let Some(totals) = totals
            .iter()
            .find(|(id, _)| *id == data.id)
            .map(|(_, totals)| *totals)
        else {
            continue;
        };
        let player = player_of(&ctx.config, data.id);
        let multiplier = AiProfile::income_multiplier_for(&ctx.config, player);

        let gold = ((totals.gold as f32) * multiplier).round() as u32;
        let food = ((totals.food as f32) * multiplier).round() as u32;
        let science = ((totals.science as f32) * multiplier).round() as u32;

        if matches!(ctx.turn_manager.game_mode, GameMode::Online) {
            // TODO: send http request
        }

        data.gold = data
            .gold
            .saturating_add(gold.saturating_sub(totals.maintenance) as Gold);
        let upkeep = upkeeps
            .iter()
            .find(|(id, _)| *id == data.id)
            .map(|(_, upkeep)| *upkeep)
            .unwrap_or(0);
        data.food = data
            .food
            .saturating_add(food as Food)
            .saturating_sub(upkeep.min(u32::from(Food::MAX)) as Food);
        data.science = data.science.saturating_add(science as Science);

        // Mana Source sets the maximum, Accumulator and Soul Collector add regen.
        data.maximum_mana = data.base_maximum_mana.saturating_add(totals.max_mana);
        let regen = MANA_REGENERATION
            .saturating_add(totals.mana_regen)
            .saturating_add(totals.mana_per_kill.saturating_mul(data.kills_this_round));
        data.current_mana = data
            .current_mana
            .saturating_add(regen)
            .min(data.maximum_mana);
        data.kills_this_round = 0;
    }
}

/// Food upkeep of the player's combat units and builders for the round, grouped by owner.
fn unit_food_upkeep(ctx: &mut ActionCtx) -> Vec<(Id, u32)> {
    let mut totals: Vec<(Id, u32)> = Vec::new();
    let mut add = |id: Id, food: u32| {
        if let Some((_, total)) = totals.iter_mut().find(|(owner, _)| *owner == id) {
            *total = total.saturating_add(food);
        } else {
            totals.push((id, food));
        }
    };
    for (_, id, level, _, _, _, _, _, level_cost) in ctx.combat_units.iter_mut() {
        let Some(cost) = level_cost.level_cost(*level) else {
            continue;
        };
        add(*id, u32::from(cost.maintenance));
    }
    for (id, _, _) in ctx.helpers.iter_mut() {
        add(*id, u32::from(HELPER_FOOD_UPKEEP));
    }
    totals
}

/// Infirmary heals the owner's combat units between turns.
fn heal_units(ctx: &mut ActionCtx) {
    let player_ids: Vec<Id> = ctx.players.0.iter().map(|p| p.id).collect();
    let heals: Vec<(Id, u16)> = player_ids
        .into_iter()
        .filter_map(|id| {
            let heal = building_totals(ctx, id).heal;
            (heal > 0).then_some((id, heal))
        })
        .collect();
    if heals.is_empty() {
        return;
    }

    for (_, id, _, stats, mut hp, ..) in ctx.combat_units.iter_mut() {
        if let Some((_, heal)) = heals.iter().find(|(pid, _)| pid == id) {
            hp.0 = hp.0.saturating_add(*heal).min(stats.health);
        }
    }
}

/// Resolve the configured [`Player`] (id + type) for a data row, falling back to
/// the local human when the id is not listed among the bots. The player type is
/// only needed for difficulty-based income modifiers.
fn player_of(config: &GameLogicConfig, id: Id) -> Player {
    config
        .players
        .iter()
        .copied()
        .find(|p| p.id == id)
        .unwrap_or(Player::new(id, PlayerType::Human))
}

/// mana regen per round
const MANA_REGENERATION: u16 = 10;
