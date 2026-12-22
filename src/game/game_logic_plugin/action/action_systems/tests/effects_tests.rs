use crate::game::game_logic_plugin::action::action_systems::effects::{
    EffectTarget, advance_buff, advance_debuff,
};
use crate::world::game_resources::data::buffs_and_debuffs::{Buff, Debuff, Debuffs};
use crate::world::game_resources::data::unit::{CombatBasicStats, CurrentHp};

fn stats() -> CombatBasicStats {
    CombatBasicStats {
        health: 100,
        defense: 10,
        attack: 10,
        range: 2,
    }
}

#[test]
fn damage_and_defense_buffs_apply_and_revert() {
    let mut stats = stats();
    let mut hp = CurrentHp(100);
    let mut debuffs = Debuffs::default();
    let attack_buff = Buff::DamageBuff {
        damage: 4,
        duration: 2,
        turns_offset: 0,
    };
    let defense_buff = Buff::DefenseBuff {
        defense: 3,
        duration: 2,
        turns_offset: 0,
    };

    {
        let mut target = EffectTarget::new(&mut stats, &mut hp);
        target.apply_buff(&attack_buff, &mut debuffs);
        target.apply_buff(&defense_buff, &mut debuffs);
    }
    assert_eq!(stats.attack, 14);
    assert_eq!(stats.defense, 13);

    {
        let mut target = EffectTarget::new(&mut stats, &mut hp);
        target.revert_buff(&attack_buff);
        target.revert_buff(&defense_buff);
    }
    assert_eq!(stats.attack, 10);
    assert_eq!(stats.defense, 10);
}

#[test]
fn health_buff_adds_health_and_current_hp_then_reverts() {
    let mut stats = stats();
    let mut hp = CurrentHp(100);
    let mut debuffs = Debuffs::default();
    let buff = Buff::HealthBuff {
        health: 20,
        duration: 2,
        turns_offset: 0,
    };

    {
        let mut target = EffectTarget::new(&mut stats, &mut hp);
        target.apply_buff(&buff, &mut debuffs);
    }
    assert_eq!(stats.health, 120);
    assert_eq!(hp.0, 120);

    {
        let mut target = EffectTarget::new(&mut stats, &mut hp);
        target.revert_buff(&buff);
    }
    assert_eq!(stats.health, 100);
    assert_eq!(hp.0, 100);
}

#[test]
fn debuffs_apply_and_revert_stats() {
    let mut stats = stats();
    let mut hp = CurrentHp(100);
    let debuffs = [
        Debuff::DamageDebuff {
            attack: 3,
            duration: 2,
            turns_offset: 0,
        },
        Debuff::DefenseDebuff {
            defense: 4,
            duration: 2,
            turns_offset: 0,
        },
        Debuff::RangeDebuff {
            range: 1,
            duration: 2,
            turns_offset: 0,
        },
    ];

    {
        let mut target = EffectTarget::new(&mut stats, &mut hp);
        for debuff in &debuffs {
            target.apply_debuff(debuff);
        }
    }
    assert_eq!(stats.attack, 7);
    assert_eq!(stats.defense, 6);
    assert_eq!(stats.range, 1);

    {
        let mut target = EffectTarget::new(&mut stats, &mut hp);
        for debuff in &debuffs {
            target.revert_debuff(debuff);
        }
    }
    assert_eq!(stats.attack, 10);
    assert_eq!(stats.defense, 10);
    assert_eq!(stats.range, 2);
}

#[test]
fn health_debuff_reduces_max_and_clamps_current_hp() {
    let mut stats = stats();
    let mut hp = CurrentHp(100);
    let debuff = Debuff::HealthDebuff {
        health: 20,
        duration: 2,
        turns_offset: 0,
    };

    {
        let mut target = EffectTarget::new(&mut stats, &mut hp);
        target.apply_debuff(&debuff);
    }
    assert_eq!(stats.health, 80);
    assert_eq!(hp.0, 80);

    {
        let mut target = EffectTarget::new(&mut stats, &mut hp);
        target.revert_debuff(&debuff);
    }
    assert_eq!(stats.health, 100);
    assert_eq!(hp.0, 80);
}

#[test]
fn cleanse_reverts_applied_debuffs_and_clears_entries() {
    let mut stats = stats();
    let mut hp = CurrentHp(100);
    let mut debuffs = Debuffs(vec![
        Debuff::DamageDebuff {
            attack: 2,
            duration: 2,
            turns_offset: 0,
        },
        Debuff::DefenseDebuff {
            defense: 3,
            duration: 2,
            turns_offset: 0,
        },
        // Pending debuff is dropped without applying/reverting anything.
        Debuff::DefenseDebuff {
            defense: 5,
            duration: 2,
            turns_offset: 1,
        },
    ]);

    {
        let mut target = EffectTarget::new(&mut stats, &mut hp);
        for debuff in &debuffs.0 {
            if debuff.turns_offset() == 0 {
                target.apply_debuff(debuff);
            }
        }
    }
    assert_eq!(stats.attack, 8);
    assert_eq!(stats.defense, 7);

    {
        let mut target = EffectTarget::new(&mut stats, &mut hp);
        target.apply_buff(&Buff::Cleanse, &mut debuffs);
    }
    assert_eq!(stats.attack, 10);
    assert_eq!(stats.defense, 10);
    assert!(debuffs.0.is_empty());
}

#[test]
fn delayed_buff_waits_then_activates_and_expires() {
    let mut stats = stats();
    let mut hp = CurrentHp(100);
    let mut debuffs = Debuffs::default();
    let mut entry = Buff::DamageBuff {
        damage: 5,
        duration: 1,
        turns_offset: 2,
    };

    {
        let mut target = EffectTarget::new(&mut stats, &mut hp);
        assert!(advance_buff(&mut target, &mut entry, &mut debuffs));
    }
    assert_eq!(stats.attack, 10);
    {
        let mut target = EffectTarget::new(&mut stats, &mut hp);
        assert!(advance_buff(&mut target, &mut entry, &mut debuffs));
    }
    assert_eq!(stats.attack, 15);
    {
        let mut target = EffectTarget::new(&mut stats, &mut hp);
        assert!(!advance_buff(&mut target, &mut entry, &mut debuffs));
    }
    assert_eq!(stats.attack, 10);
}

#[test]
fn delayed_instant_heal_applies_on_activation_and_removes_entry() {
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
fn instant_cleanse_resolves_once_and_returns_false() {
    let mut stats = stats();
    let mut hp = CurrentHp(100);
    let mut debuffs = Debuffs(vec![Debuff::DamageDebuff {
        attack: 2,
        duration: 2,
        turns_offset: 0,
    }]);
    {
        let mut target = EffectTarget::new(&mut stats, &mut hp);
        target.apply_debuff(&debuffs.0[0]);
    }
    assert_eq!(stats.attack, 8);

    let mut cleanse = Buff::Cleanse;
    {
        let mut target = EffectTarget::new(&mut stats, &mut hp);
        assert!(!advance_buff(&mut target, &mut cleanse, &mut debuffs));
    }
    assert_eq!(stats.attack, 10);
    assert!(debuffs.0.is_empty());
}

#[test]
fn delayed_debuff_activates_and_expires() {
    let mut stats = stats();
    let mut hp = CurrentHp(100);
    let mut entry = Debuff::DamageDebuff {
        attack: 3,
        duration: 1,
        turns_offset: 1,
    };

    {
        let mut target = EffectTarget::new(&mut stats, &mut hp);
        assert!(advance_debuff(&mut target, &mut entry));
    }
    assert_eq!(stats.attack, 7);
    {
        let mut target = EffectTarget::new(&mut stats, &mut hp);
        assert!(!advance_debuff(&mut target, &mut entry));
    }
    assert_eq!(stats.attack, 10);
}

#[test]
fn sustained_damage_ticks_each_active_turn() {
    let mut stats = stats();
    let mut hp = CurrentHp(100);
    let mut entry = Debuff::SustainedDamage {
        damage: 12,
        duration: 2,
        turns_offset: 0,
    };

    {
        let mut target = EffectTarget::new(&mut stats, &mut hp);
        assert!(advance_debuff(&mut target, &mut entry));
    }
    assert_eq!(hp.0, 88);
    {
        let mut target = EffectTarget::new(&mut stats, &mut hp);
        assert!(!advance_debuff(&mut target, &mut entry));
    }
    assert_eq!(hp.0, 76);
}

#[test]
fn parasite_deals_damage_each_turn() {
    let mut stats = stats();
    let mut hp = CurrentHp(100);
    let mut entry = Debuff::Parasite {
        health: 7,
        duration: 2,
        turns_offset: 0,
    };

    {
        let mut target = EffectTarget::new(&mut stats, &mut hp);
        assert!(advance_debuff(&mut target, &mut entry));
        assert!(!advance_debuff(&mut target, &mut entry));
    }
    assert_eq!(hp.0, 86);
}

#[test]
fn periodic_heal_ticks_and_stops_at_max_health() {
    let mut stats = stats();
    let mut hp = CurrentHp(95);
    let mut debuffs = Debuffs::default();
    let mut entry = Buff::Heal {
        health: 10,
        duration: 2,
        turns_offset: 0,
    };

    {
        let mut target = EffectTarget::new(&mut stats, &mut hp);
        assert!(advance_buff(&mut target, &mut entry, &mut debuffs));
    }
    assert_eq!(hp.0, 100);
    {
        let mut target = EffectTarget::new(&mut stats, &mut hp);
        assert!(!advance_buff(&mut target, &mut entry, &mut debuffs));
    }
    assert_eq!(hp.0, 100);
}
