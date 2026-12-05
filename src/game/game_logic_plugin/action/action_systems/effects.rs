//! Runtime timeline for buffs and debuffs.
//!
//! Active effects are stored directly in a unit's `Buffs` / `Debuffs`
//! component. Every entry keeps its own timeline:
//!
//! ```text
//! cast ──delay(turns_offset)──► activate ──duration──► deactivate/remove
//! ```
//!
//! * while `turns_offset > 0` the effect is pending and does nothing;
//! * when it reaches `0` the initial stat change is applied once;
//! * `duration` is then decremented every `update_world` call while per-turn
//!   effects (damage/heal over time) run;
//! * when it reaches `0` the initial stat change is reverted and the entry is
//!   dropped.
//!
//! The stat changes are applied to the unit's *live* `CombatBasicStats` /
//! `CurrentHp`, never to the static ability definitions in the config.
//!
//! Movement modifiers are handled separately in `update_world`: movement points
//! are reset at the start of a turn, so the net modifier of all active movement
//! effects is applied after the reset.

use crate::world::game_resources::data::buffs_and_debuffs::{Buff, Debuff, Debuffs};
use crate::world::game_resources::data::unit::{CombatBasicStats, CurrentHp};

/// Mutable view of the unit fields an effect can change.
pub struct EffectTarget<'a> {
    pub stats: &'a mut CombatBasicStats,
    pub hp: &'a mut CurrentHp,
}

impl<'a> EffectTarget<'a> {
    pub fn new(stats: &'a mut CombatBasicStats, hp: &'a mut CurrentHp) -> Self {
        Self { stats, hp }
    }

    /// Applies the one-time part of a buff (its initial stat change).
    pub fn apply_buff(&mut self, buff: &Buff, debuffs: &mut Debuffs) {
        match buff {
            Buff::Cleanse => {
                // Revert every already-applied debuff before dropping them.
                for debuff in &debuffs.0 {
                    if debuff.turns_offset() == 0 {
                        self.revert_debuff(debuff);
                    }
                }
                debuffs.0.clear();
            }
            Buff::Heal {
                health,
                duration: 0,
                ..
            } => {
                self.hp.0 = self.hp.0.saturating_add(*health).min(self.stats.health);
            }
            Buff::DamageBuff { damage, .. } => {
                self.stats.attack = self.stats.attack.saturating_add(*damage);
            }
            Buff::DefenseBuff { defense, .. } => {
                self.stats.defense = self.stats.defense.saturating_add(*defense);
            }
            Buff::HealthBuff { health, .. } => {
                self.stats.health = self.stats.health.saturating_add(*health);
                self.hp.0 = self.hp.0.saturating_add(*health);
            }
            // Movement is applied by the reset pass; reflection/summon/
            // vulnerability are status flags for other systems.
            _ => {}
        }
    }

    /// Per-turn effect while active (heal over time).
    pub fn tick_buff(&mut self, buff: &Buff) {
        if let Buff::Heal {
            health, duration, ..
        } = buff
            && *duration > 0
        {
            self.hp.0 = self.hp.0.saturating_add(*health).min(self.stats.health);
        }
    }

    /// Reverts the initial stat change when the effect expires.
    pub fn revert_buff(&mut self, buff: &Buff) {
        match buff {
            Buff::DamageBuff { damage, .. } => {
                self.stats.attack = self.stats.attack.saturating_sub(*damage);
            }
            Buff::DefenseBuff { defense, .. } => {
                self.stats.defense = self.stats.defense.saturating_sub(*defense);
            }
            Buff::HealthBuff { health, .. } => {
                self.stats.health = self.stats.health.saturating_sub(*health);
                self.hp.0 = self.hp.0.min(self.stats.health);
            }
            _ => {}
        }
    }

    /// Applies a debuff once, when it activates.
    pub fn apply_debuff(&mut self, debuff: &Debuff) {
        match debuff {
            Debuff::DamageDebuff { attack, .. } => {
                self.stats.attack = self.stats.attack.saturating_sub(*attack);
            }
            Debuff::DefenseDebuff { defense, .. } => {
                self.stats.defense = self.stats.defense.saturating_sub(*defense);
            }
            Debuff::HealthDebuff { health, .. } => {
                self.stats.health = self.stats.health.saturating_sub(*health);
                self.hp.0 = self.hp.0.min(self.stats.health);
            }
            Debuff::RangeDebuff { range, .. } => {
                self.stats.range = self.stats.range.saturating_sub(*range);
            }
            _ => {}
        }
    }

    /// Per-turn effect while active (damage over time).
    pub fn tick_debuff(&mut self, debuff: &Debuff) {
        match debuff {
            Debuff::SustainedDamage { damage, .. } => {
                self.hp.0 = self.hp.0.saturating_sub(*damage);
            }
            Debuff::Parasite { health, .. } => {
                self.hp.0 = self.hp.0.saturating_sub(*health);
            }
            _ => {}
        }
    }

    /// Reverts the initial stat change when the effect expires.
    pub fn revert_debuff(&mut self, debuff: &Debuff) {
        match debuff {
            Debuff::DamageDebuff { attack, .. } => {
                self.stats.attack = self.stats.attack.saturating_add(*attack);
            }
            Debuff::DefenseDebuff { defense, .. } => {
                self.stats.defense = self.stats.defense.saturating_add(*defense);
            }
            Debuff::HealthDebuff { health, .. } => {
                self.stats.health = self.stats.health.saturating_add(*health);
            }
            Debuff::RangeDebuff { range, .. } => {
                self.stats.range = self.stats.range.saturating_add(*range);
            }
            _ => {}
        }
    }
}

/// What an [`advance_buff`]/[`advance_debuff`] step should do this turn.
enum Stage {
    /// Still waiting for the delay to run out.
    Waiting,
    /// The delay just expired: apply the one-time change now.
    Activating,
    /// Already applied: run per-turn effects and tick the duration.
    Active,
}

/// `turns_offset` of a buff as a mutable field, if the variant tracks a delay.
fn buff_offset_mut(buff: &mut Buff) -> Option<&mut u16> {
    match buff {
        Buff::Heal { turns_offset, .. }
        | Buff::DamageBuff { turns_offset, .. }
        | Buff::DefenseBuff { turns_offset, .. }
        | Buff::HealthBuff { turns_offset, .. }
        | Buff::MovementBuff { turns_offset, .. }
        | Buff::DamageReflection { turns_offset, .. }
        | Buff::VulnerabilityBuff { turns_offset, .. } => Some(turns_offset),
        Buff::Cleanse | Buff::Summon { .. } => None,
    }
}

/// `duration` of a buff as a mutable field, if the variant tracks it.
fn buff_duration_mut(buff: &mut Buff) -> Option<&mut u16> {
    match buff {
        Buff::Heal { duration, .. }
        | Buff::DamageBuff { duration, .. }
        | Buff::DefenseBuff { duration, .. }
        | Buff::HealthBuff { duration, .. }
        | Buff::MovementBuff { duration, .. }
        | Buff::DamageReflection { duration, .. }
        | Buff::VulnerabilityBuff { duration, .. } => Some(duration),
        Buff::Cleanse | Buff::Summon { .. } => None,
    }
}

fn debuff_offset_mut(debuff: &mut Debuff) -> Option<&mut u16> {
    match debuff {
        Debuff::SustainedDamage { turns_offset, .. }
        | Debuff::Stun { turns_offset, .. }
        | Debuff::Freeze { turns_offset, .. }
        | Debuff::Root { turns_offset, .. }
        | Debuff::Silence { turns_offset, .. }
        | Debuff::Parasite { turns_offset, .. }
        | Debuff::DamageDebuff { turns_offset, .. }
        | Debuff::DefenseDebuff { turns_offset, .. }
        | Debuff::HealthDebuff { turns_offset, .. }
        | Debuff::Slowdown { turns_offset, .. }
        | Debuff::RangeDebuff { turns_offset, .. } => Some(turns_offset),
        Debuff::IgnoreDefense => None,
    }
}

fn debuff_duration_mut(debuff: &mut Debuff) -> Option<&mut u16> {
    match debuff {
        Debuff::SustainedDamage { duration, .. }
        | Debuff::Stun { duration, .. }
        | Debuff::Freeze { duration, .. }
        | Debuff::Root { duration, .. }
        | Debuff::Silence { duration, .. }
        | Debuff::Parasite { duration, .. }
        | Debuff::DamageDebuff { duration, .. }
        | Debuff::DefenseDebuff { duration, .. }
        | Debuff::HealthDebuff { duration, .. }
        | Debuff::Slowdown { duration, .. }
        | Debuff::RangeDebuff { duration, .. } => Some(duration),
        Debuff::IgnoreDefense => None,
    }
}

/// Advances one buff timeline entry. Returns `true` if it should stay.
pub fn advance_buff(target: &mut EffectTarget, buff: &mut Buff, debuffs: &mut Debuffs) -> bool {
    let stage = match buff_offset_mut(buff) {
        // No timeline (Cleanse/Summon): resolve once and leave the list.
        None => {
            target.apply_buff(buff, debuffs);
            return false;
        }
        Some(offset) => {
            if *offset > 0 {
                *offset -= 1;
                if *offset > 0 {
                    Stage::Waiting
                } else {
                    Stage::Activating
                }
            } else {
                Stage::Active
            }
        }
    };

    match stage {
        Stage::Waiting => true,
        Stage::Activating => {
            target.apply_buff(buff, debuffs);
            // Instant effects are finished after their single application;
            // persistent ones stay so they can tick and be reverted later.
            !buff.is_instant()
        }
        Stage::Active => {
            target.tick_buff(buff);
            if buff.duration() == 0 {
                target.revert_buff(buff);
                return false;
            }
            let Some(duration) = buff_duration_mut(buff) else {
                target.revert_buff(buff);
                return false;
            };
            *duration -= 1;
            if *duration == 0 {
                target.revert_buff(buff);
                return false;
            }
            true
        }
    }
}

/// Advances one debuff timeline entry. Returns `true` if it should stay.
pub fn advance_debuff(target: &mut EffectTarget, debuff: &mut Debuff) -> bool {
    let stage = match debuff_offset_mut(debuff) {
        None => {
            target.apply_debuff(debuff);
            return false;
        }
        Some(offset) => {
            if *offset > 0 {
                *offset -= 1;
                if *offset > 0 {
                    Stage::Waiting
                } else {
                    Stage::Activating
                }
            } else {
                Stage::Active
            }
        }
    };

    match stage {
        Stage::Waiting => true,
        Stage::Activating => {
            target.apply_debuff(debuff);
            // Keep the entry so its duration is ticked and its stat change is
            // reverted when it expires.
            true
        }
        Stage::Active => {
            target.tick_debuff(debuff);
            if debuff.duration() == 0 {
                target.revert_debuff(debuff);
                return false;
            }
            let Some(duration) = debuff_duration_mut(debuff) else {
                target.revert_debuff(debuff);
                return false;
            };
            *duration -= 1;
            if *duration == 0 {
                target.revert_debuff(debuff);
                return false;
            }
            true
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::game_resources::data::buffs_and_debuffs::{Buff, Debuff, Debuffs};

    fn stats() -> CombatBasicStats {
        CombatBasicStats {
            health: 100,
            defense: 10,
            attack: 10,
            range: 1,
        }
    }

    #[test]
    fn delayed_debuff_starts_after_offset_and_ticks_duration() {
        let mut stats = stats();
        let mut hp = CurrentHp(100);
        let mut entry = Debuff::SustainedDamage {
            damage: 10,
            duration: 2,
            turns_offset: 2,
        };

        {
            let mut target = EffectTarget::new(&mut stats, &mut hp);
            // Two turns of delay: no damage yet.
            assert!(advance_debuff(&mut target, &mut entry));
            assert!(advance_debuff(&mut target, &mut entry));
        }
        assert_eq!(hp.0, 100);

        // Two active turns: 10 damage each.
        {
            let mut target = EffectTarget::new(&mut stats, &mut hp);
            assert!(advance_debuff(&mut target, &mut entry));
            assert!(!advance_debuff(&mut target, &mut entry));
        }

        assert_eq!(hp.0, 80);
    }

    #[test]
    fn periodic_heal_ticks_duration_times() {
        let mut stats = stats();
        let mut hp = CurrentHp(50);
        let mut debuffs = Debuffs::default();
        // Already activated (delay 0), two active turns remain.
        let mut entry = Buff::Heal {
            health: 10,
            duration: 2,
            turns_offset: 0,
        };

        {
            let mut target = EffectTarget::new(&mut stats, &mut hp);
            assert!(advance_buff(&mut target, &mut entry, &mut debuffs));
            assert!(!advance_buff(&mut target, &mut entry, &mut debuffs));
        }

        assert_eq!(hp.0, 70);
    }

    #[test]
    fn delayed_instant_heal_applies_once() {
        let mut stats = stats();
        let mut hp = CurrentHp(50);
        let mut debuffs = Debuffs::default();
        let mut entry = Buff::Heal {
            health: 20,
            duration: 0,
            turns_offset: 1,
        };

        {
            let mut target = EffectTarget::new(&mut stats, &mut hp);
            assert!(!advance_buff(&mut target, &mut entry, &mut debuffs));
        }

        assert_eq!(hp.0, 70);
    }

    #[test]
    fn persistent_buff_is_reverted_when_it_expires() {
        let mut stats = stats();
        let mut hp = CurrentHp(100);
        let mut debuffs = Debuffs::default();
        let mut entry = Buff::DefenseBuff {
            defense: 15,
            duration: 1,
            turns_offset: 0,
        };

        {
            let mut target = EffectTarget::new(&mut stats, &mut hp);
            target.apply_buff(&entry, &mut debuffs);
        }
        assert_eq!(stats.defense, 25);

        {
            let mut target = EffectTarget::new(&mut stats, &mut hp);
            assert!(!advance_buff(&mut target, &mut entry, &mut debuffs));
        }

        assert_eq!(stats.defense, 10);
    }
}
