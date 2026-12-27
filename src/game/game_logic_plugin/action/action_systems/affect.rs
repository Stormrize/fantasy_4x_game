//! Effect application: attacks, skills, buffs and debuffs.
//!
//! This is the only place that changes live unit characteristics:
//!
//! * `CurrentHp` — damage and healing;
//! * `CombatBasicStats` — attack/defense/max health/range changes;
//! * `Buffs` / `Debuffs` — active effects with `turns_offset`/`duration`;
//! * `LevelAbilities` — remaining cooldown of a used ability.
//!
//! The unit's `LevelAbilities` is a per-unit clone of the static ability
//! definitions. Its descriptive fields (damage, mana cost, range, area) stay
//! untouched, while `cool_down_turns` holds the live remaining cooldown. The
//! configured cooldown length itself is read from `GameLogicConfig::units_data`.
//! Damage and cooldown/mana validation happen here. Buff/debuff stat changes are
//! also applied here when their `turns_offset` is zero; delayed effects are put
//! on the target's timeline and applied later by `update_world`.

use bevy::math::IVec2;
use bevy::prelude::Entity;

use crate::game::game_logic_plugin::action::action_systems::ActionCtx;
use crate::game::game_logic_plugin::action::action_systems::effects::EffectTarget;
use crate::world::components::{Id, PlayerRace};
use crate::world::events::action_messages::Clear;
use crate::world::events::render_action_messages::RenderAttackEntity;
use crate::world::game_resources::data::buffs_and_debuffs::{Buff, Debuff};
use crate::world::game_resources::data::building::BuildingEffect;
use crate::world::game_resources::data::unit::{
    CombatBasicStats, UniqueLevelAbility, UnitLevel, UnitType,
};
use crate::world::grid::tile;

/// Hex distance between two tiles.
fn distance(a: IVec2, b: IVec2) -> u16 {
    crate::world::hex::distance(a, b)
}

/// Read-only snapshot of the attacker, taken before the target is borrowed.
struct AttackerSnapshot {
    owner: Id,
    level: UnitLevel,
    stats: CombatBasicStats,
    abilities: Vec<UniqueLevelAbility>,
}

impl AttackerSnapshot {
    /// Remaining cooldown stored on this unit's ability (0 = ready).
    fn cooldown(&self, ability_index: usize) -> u16 {
        self.abilities
            .get(ability_index)
            .map_or(0, |ability| ability.cool_down_turns)
    }
}

/// Applies one attack/skill from `unit_pos` to `target_pos`.
///
/// `skill_type == 0` is the basic attack; `1..=N` selects an ability from
/// `LevelAbilities` (only abilities unlocked by the unit level are allowed).
pub fn apply_attack(ctx: &mut ActionCtx, unit_pos: IVec2, target_pos: IVec2, skill_type: u8) {
    let size = ctx.terrain.size;
    let (Some((ux, uy)), Some((tx, ty))) = (tile(unit_pos, size), tile(target_pos, size)) else {
        return;
    };

    let (Some(attacker_entity), Some(target_entity)) =
        (ctx.units_map.get(ux, uy), ctx.units_map.get(tx, ty))
    else {
        return;
    };

    let Some(mut attacker) = read_attacker(ctx, attacker_entity) else {
        return;
    };
    let Some(target_owner) = ctx.all_units.get(target_entity).ok().copied() else {
        return;
    };
    let Some(target_defense) = read_defense(ctx, target_entity) else {
        return;
    };

    // Beacon (+attack) and Protection Totem (+defense) auras affect friendly units
    // within the building's radius.
    let (aura_attack, _) = aura_bonus(ctx, attacker.owner, unit_pos);
    attacker.stats.attack = attacker.stats.attack.saturating_add(aura_attack);
    let (_, aura_defense) = aura_bonus(ctx, target_owner, target_pos);
    let target_defense = target_defense.saturating_add(aura_defense);

    let is_ally = attacker.owner == target_owner;

    // Decide what the action does before touching the target.
    let mut damage: u16 = 0;
    let mut buffs: Vec<Buff> = Vec::new();
    let mut debuffs: Vec<Debuff> = Vec::new();

    if skill_type == 0 {
        // A basic attack can never target the attacker itself.
        if attacker_entity == target_entity {
            return;
        }
        if distance(unit_pos, target_pos) > attacker.stats.range {
            return;
        }
        if !is_ally {
            damage = attacker.stats.attack.saturating_sub(target_defense).max(1);
        }
    } else {
        let ability_index = skill_type as usize - 1;
        let available = (attacker.level as usize + 1).min(attacker.abilities.len());
        if ability_index >= available {
            return;
        }

        let ability = attacker.abilities[ability_index].clone();
        if distance(unit_pos, target_pos) > ability.range as u16 {
            return;
        }
        // Skill is not usable while it is cooling down.
        if attacker.cooldown(ability_index) > 0 {
            return;
        }

        // Skills cost global player mana.
        let Some(player) = ctx.players.0.iter_mut().find(|p| p.id == attacker.owner) else {
            return;
        };
        if player.current_mana < ability.mana_amount_needs {
            return;
        }
        player.current_mana -= ability.mana_amount_needs;

        // Put the skill on cooldown. The configured length is static data from
        // the race's unit config; the remaining turns are stored on this unit's
        // abilities (`cool_down_turns`) and ticked down by `update_world`.
        let max_cooldown = ctx
            .unit_meta
            .get(attacker_entity)
            .ok()
            .and_then(|(race, unit_type)| configured_cooldown(ctx, race, *unit_type, ability_index))
            .unwrap_or(0);
        if let Ok((.., mut abilities, _, _, _)) = ctx.combat_units.get_mut(attacker_entity)
            && let Some(stored) = abilities.0.get_mut(ability_index)
        {
            stored.cool_down_turns = max_cooldown;
        }

        let ignore_defense = ability
            .debuffs
            .0
            .iter()
            .any(|d| matches!(d, Debuff::IgnoreDefense));
        if ability.damage > 0 && !is_ally {
            let defense = if ignore_defense { 0 } else { target_defense };
            damage = ability.damage.saturating_sub(defense).max(1);
        }

        buffs = ability.buffs.0;
        debuffs = ability.debuffs.0;
    }

    // Damage.
    if damage > 0 && !is_ally && damage_target(ctx, target_entity, damage) {
        credit_kill(ctx, attacker.owner, target_owner);
        remove_unit(ctx, target_entity, tx, ty);
        ctx.clear.write(Clear);
        return;
    }

    // Buffs go to allies (including the caster), debuffs to enemies.
    let mut dead_after = false;
    if let Ok((.., mut stats, mut hp, _, mut active_buffs, mut active_debuffs, _)) =
        ctx.combat_units.get_mut(target_entity)
    {
        if is_ally {
            for buff in buffs {
                // Effects without a delay change the stats immediately.
                if buff.turns_offset() == 0 {
                    let mut target = EffectTarget::new(&mut stats, &mut hp);
                    target.apply_buff(&buff, &mut active_debuffs);

                    // Movement points are reset every turn, so an immediate
                    // movement buff is applied to the current value as well.
                    if let Buff::MovementBuff {
                        movement_points, ..
                    } = &buff
                        && let Ok((_, _, _, mut movement)) = ctx.movers.get_mut(target_entity)
                    {
                        movement.0 = movement.0.saturating_add(*movement_points);
                    }
                }

                // Instant effects that already resolved leave no timeline.
                if buff.turns_offset() > 0 || !buff.is_instant() {
                    active_buffs.0.push(buff);
                }
            }
        } else {
            for debuff in debuffs {
                // todo ignore defense just removes defense in update world, not computed
                // `IgnoreDefense` only affects the damage computation above.
                if matches!(debuff, Debuff::IgnoreDefense) {
                    continue;
                }

                if debuff.turns_offset() == 0 {
                    let mut target = EffectTarget::new(&mut stats, &mut hp);
                    target.apply_debuff(&debuff);

                    if let Debuff::Slowdown {
                        movement_points, ..
                    } = &debuff
                        && let Ok((_, _, _, mut movement)) = ctx.movers.get_mut(target_entity)
                    {
                        movement.0 = movement.0.saturating_sub(*movement_points);
                    }
                }

                active_debuffs.0.push(debuff);
            }
        }

        dead_after = hp.0 == 0;
    }

    if dead_after {
        credit_kill(ctx, attacker.owner, target_owner);
        remove_unit(ctx, target_entity, tx, ty);
    } else {
        ctx.render_attack.write(RenderAttackEntity {
            entity: target_entity,
        });
    }
    ctx.clear.write(Clear);
}

/// Total aura bonuses (attack, defense) for a unit owned by `owner` at `pos`.
fn aura_bonus(ctx: &ActionCtx, owner: Id, pos: IVec2) -> (u16, u16) {
    let mut attack = 0u16;
    let mut defense = 0u16;
    let size = ctx.buildings_map.size;
    for (index, slot) in ctx.buildings_map.map.iter().enumerate() {
        let Some(entity) = *slot else { continue };
        let Ok((building_id, _, _, level, levels)) = ctx.buildings.get(entity) else {
            continue;
        };
        if *building_id != owner {
            continue;
        }
        let BuildingEffect::Aura {
            attack: aura_attack,
            defense: aura_defense,
            radius,
        } = levels.stats(*level).effect()
        else {
            continue;
        };
        let building_pos = IVec2::new((index / size) as i32, (index % size) as i32);
        if distance(building_pos, pos) > radius {
            continue;
        }
        attack = attack.saturating_add(aura_attack);
        defense = defense.saturating_add(aura_defense);
    }
    (attack, defense)
}

/// Credits an enemy kill to the attacker's owner (for the Soul Collector).
fn credit_kill(ctx: &mut ActionCtx, killer: Id, victim: Id) {
    if killer == victim {
        return;
    }
    if let Some(player) = ctx.players.0.iter_mut().find(|p| p.id == killer) {
        player.kills_this_round = player.kills_this_round.saturating_add(1);
    }
}

fn read_attacker(ctx: &ActionCtx, entity: Entity) -> Option<AttackerSnapshot> {
    let Ok((_, owner, level, stats, _hp, abilities, _buffs, _debuffs, _cost)) =
        ctx.combat_units.get(entity)
    else {
        return None;
    };
    Some(AttackerSnapshot {
        owner: *owner,
        level: *level,
        stats: *stats,
        abilities: abilities.0.clone(),
    })
}

/// Configured cooldown length for an ability, read from the static race config.
fn configured_cooldown(
    ctx: &ActionCtx,
    race: &PlayerRace,
    unit_type: UnitType,
    ability_index: usize,
) -> Option<u16> {
    let units = ctx.config.units_data.get(race)?;
    let data = units.0.get(unit_type.index())?;
    data.unique_level_abilities
        .0
        .get(ability_index)
        .map(|ability| ability.cool_down_turns)
}

/// Defense of a combat unit or a builder (both can be attacked).
fn read_defense(ctx: &ActionCtx, entity: Entity) -> Option<u16> {
    if let Ok((_, _, _, stats, ..)) = ctx.combat_units.get(entity) {
        return Some(stats.defense);
    }
    if let Ok((.., stats)) = ctx.helpers.get(entity) {
        return Some(stats.defense);
    }
    None
}

/// Subtracts `damage` from the target and returns `true` when it died.
fn damage_target(ctx: &mut ActionCtx, entity: Entity, damage: u16) -> bool {
    if let Ok((_, _, _, _, mut hp, ..)) = ctx.combat_units.get_mut(entity) {
        hp.0 = hp.0.saturating_sub(damage);
        return hp.0 == 0;
    }
    if let Ok((_, _, mut stats)) = ctx.helpers.get_mut(entity) {
        stats.health = stats.health.saturating_sub(damage);
        return stats.health == 0;
    }
    false
}

fn remove_unit(ctx: &mut ActionCtx, entity: Entity, x: usize, y: usize) {
    ctx.units_map.set(x, y, None);
    ctx.render_attack.write(RenderAttackEntity { entity });
    ctx.commands.entity(entity).despawn();
}
