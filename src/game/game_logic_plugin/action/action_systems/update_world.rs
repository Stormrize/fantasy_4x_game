//! World upkeep after a complete turn round.
//!
//! A round — every player acting once, followed by combat simulation — is
//! resolved in a single pass, so upkeep is applied to *all* players together
//! instead of one player at a time:
//!
//! * movement points are reset and re-applied with movement effects;
//! * ability cooldowns tick down;
//! * buffs/debuffs advance (and may damage or despawn units);
//! * income and mana are collected.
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

/// Round upkeep for every player.
pub fn update_world(ctx: &mut ActionCtx) {
    // Timers first: an effect that expires now should not keep modifying the
    // unit during this round's reset.
    advance_units(ctx);

    // Movement is rebuilt from the maximum plus the net movement effect, so
    // movement buffs/debuffs survive the reset.
    reset_movement_points(ctx);
    apply_movement_modifiers(ctx);

    // Economy.
    collect_income(ctx);
}

fn reset_movement_points(ctx: &mut ActionCtx) {
    for (_, _, max, mut movement) in ctx.movers.iter_mut() {
        movement.0 = max.0;
    }
}

fn apply_movement_modifiers(ctx: &mut ActionCtx) {
    for (entity, _, max, mut movement) in ctx.movers.iter_mut() {
        let Ok((.., buffs, debuffs, _)) = ctx.combat_units.get(entity) else {
            continue;
        };

        let mut bonus: i32 = 0;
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

        movement.0 = (max.0 as i32 + bonus).max(0) as u16;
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

fn collect_income(ctx: &mut ActionCtx) {
    for data in ctx.players.0.iter_mut() {
        let player = player_of(&ctx.config, data.id);
        let multiplier = AiProfile::income_multiplier_for(&ctx.config, player);

        let mut gold: u32 = 0;
        let mut food: u32 = 0;
        let mut science: u32 = 0;
        let mut maintenance: u32 = 0;

        for slot in &ctx.buildings_map.map {
            let Some(entity) = *slot else { continue };
            let Ok((building_id, _, _, level, levels)) = ctx.buildings.get(entity) else {
                continue;
            };
            if *building_id != data.id {
                continue;
            }
            let stats = levels.stats(*level);
            gold += stats.gold() as u32;
            food += stats.food() as u32;
            science += stats.science() as u32;
            maintenance += stats.maintenance() as u32;
        }

        gold = ((gold as f32) * multiplier).round() as u32;
        food = ((food as f32) * multiplier).round() as u32;
        science = ((science as f32) * multiplier).round() as u32;

        if matches!(ctx.turn_manager.game_mode, GameMode::Online) {
            // TODO: send http request
        }

        data.gold = data
            .gold
            .saturating_add(gold.saturating_sub(maintenance) as Gold);
        data.food = data.food.saturating_add(food as Food);
        data.science = data.science.saturating_add(science as Science);
        data.current_mana = data
            .current_mana
            .saturating_add(MANA_REGENERATION)
            .min(data.maximum_mana);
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
