//! Mini-boss archetypes and their static signatures.
//!
//! Three archetypes are described in `design/building_tree.md`:
//! * [`BossType::Attacker`] — frequent strong directional attacks and self
//!   attack buffs, enraged at low health;
//! * [`BossType::Tanky`] — huge health pool, damage-over-time debuffs,
//!   heal-over-time and weak area attacks;
//! * [`BossType::Mana`] — simple linear attacks and a devastating area
//!   ultimate with a long cooldown that stuns the boss afterwards.

use bevy::prelude::{Bundle, Component};
use serde::{Deserialize, Serialize};
use smol_str::SmolStr;

use crate::world::components::{Id, PlayerRace};
use crate::world::game_resources::data::buffs_and_debuffs::{Buff, Buffs, Debuff, Debuffs};
use crate::world::game_resources::data::resource::{CommonKind, RareKind};
use crate::world::game_resources::data::unit::{CombatBasicStats, CurrentHp};

#[derive(Component, Deserialize, Serialize, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum BossType {
    Attacker,
    Tanky,
    Mana,
}

impl BossType {
    pub const ALL: [BossType; 3] = [BossType::Attacker, BossType::Tanky, BossType::Mana];

    /// Model path for this boss, relative to `assets/`.
    pub fn model_path(&self) -> &'static str {
        use BossType::*;
        match self {
            Attacker => "models/bosses/ravager.glb#Scene0",
            Tanky => "models/bosses/bloated_horror.glb#Scene0",
            Mana => "models/bosses/arcane_colossus.glb#Scene0",
        }
    }

    /// Preview icon path for this boss, relative to `assets/`.
    #[allow(dead_code)]
    pub fn icon_path(&self) -> &'static str {
        use BossType::*;
        match self {
            Attacker => "models/bosses/ravager.png",
            Tanky => "models/bosses/bloated_horror.png",
            Mana => "models/bosses/arcane_colossus.png",
        }
    }
}

/// Shape of a boss attack on the hex grid.
#[derive(Deserialize, Serialize, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum AttackPattern {
    /// One target tile.
    Single,
    /// A straight line from the boss.
    Line,
    /// Diagonal lines from the boss.
    Diagonal,
    /// Lines along the two grid axes (the sides).
    Sides,
    /// Rays in every direction (a star).
    Star,
    /// Every tile within `area` around the target.
    Area,
}

/// Shape of the basic attack. Damage and range live in [`BossData::stats`].
#[allow(dead_code)]
#[derive(Debug, Clone)]
pub struct BossBasicAttack {
    pub pattern: AttackPattern,
    pub area: u8,
    pub debuffs: Debuffs,
}

/// A special boss ability.
#[allow(dead_code)]
#[derive(Debug, Clone)]
pub struct BossAbility {
    pub name: SmolStr,
    pub damage: u16,
    pub range: u8,
    pub area: u8,
    pub cool_down_turns: u16,
    pub pattern: AttackPattern,
    /// Buffs applied to the caster or its allies (self-buffs, heal over time).
    pub buffs: Buffs,
    /// Debuffs applied to enemies hit by the ability.
    pub debuffs: Debuffs,
    /// Debuffs applied to the caster after the ability resolves
    /// (for example the post-ultimate stun).
    pub self_debuffs: Debuffs,
}

/// One-shot reaction when the boss health reaches a threshold.
#[allow(dead_code)]
#[derive(Debug, Clone)]
pub struct BossTrigger {
    /// Triggers when the boss health is at or below this percentage (1..=100).
    pub health_percent: u8,
    pub buffs: Buffs,
    pub debuffs: Debuffs,
}

/// Resource dropped by a defeated boss.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BossReward {
    Common(CommonKind),
    Rare(RareKind),
}

/// Static boss signature. Build one with [`BossData::from_type`].
#[allow(dead_code)]
#[derive(Component, Debug, Clone)]
pub struct BossData {
    pub boss_type: BossType,
    pub name: SmolStr,
    pub stats: CombatBasicStats,
    pub movement_points: u16,
    pub field_of_view: u16,
    pub basic_attack: BossBasicAttack,
    pub abilities: Vec<BossAbility>,
    pub trigger: Option<BossTrigger>,
    pub rewards: Vec<BossReward>,
}

impl BossData {
    pub fn from_type(boss_type: BossType) -> Self {
        match boss_type {
            BossType::Attacker => attacker_boss(),
            BossType::Tanky => tanky_boss(),
            BossType::Mana => mana_boss(),
        }
    }
}

/// ECS entity bundle for a spawned boss.
#[derive(Bundle, Debug, Clone)]
pub struct Boss {
    pub id: Id,
    pub player_race: PlayerRace,
    pub boss_type: BossType,
    pub boss_data: BossData,
    pub current_hp: CurrentHp,
    pub active_buffs: Buffs,
    pub active_debuffs: Debuffs,
}

impl Boss {
    pub fn new(id: Id, player_race: PlayerRace, boss_type: BossType) -> Self {
        let boss_data = BossData::from_type(boss_type);
        let current_hp = CurrentHp(boss_data.stats.health);
        Self {
            id,
            player_race,
            boss_type,
            boss_data,
            current_hp,
            active_buffs: Buffs::default(),
            active_debuffs: Debuffs::default(),
        }
    }
}

fn basic_attack(pattern: AttackPattern, area: u8, debuffs: Vec<Debuff>) -> BossBasicAttack {
    BossBasicAttack {
        pattern,
        area,
        debuffs: Debuffs(debuffs),
    }
}

#[allow(clippy::too_many_arguments)]
fn ability(
    name: &str,
    damage: u16,
    range: u8,
    area: u8,
    pattern: AttackPattern,
    cool_down_turns: u16,
    buffs: Vec<Buff>,
    debuffs: Vec<Debuff>,
    self_debuffs: Vec<Debuff>,
) -> BossAbility {
    BossAbility {
        name: SmolStr::from(name),
        damage,
        range,
        area,
        cool_down_turns,
        pattern,
        buffs: Buffs(buffs),
        debuffs: Debuffs(debuffs),
        self_debuffs: Debuffs(self_debuffs),
    }
}

fn attacker_boss() -> BossData {
    BossData {
        boss_type: BossType::Attacker,
        name: SmolStr::from("Ravager"),
        stats: CombatBasicStats {
            health: 520,
            defense: 25,
            attack: 45,
            range: 2,
        },
        movement_points: 3,
        field_of_view: 3,
        basic_attack: basic_attack(AttackPattern::Single, 0, vec![]),
        abilities: vec![
            ability(
                "Diagonal Cleave",
                55,
                2,
                0,
                AttackPattern::Diagonal,
                1,
                vec![],
                vec![],
                vec![],
            ),
            ability(
                "Side Sweep",
                55,
                2,
                0,
                AttackPattern::Sides,
                1,
                vec![],
                vec![],
                vec![],
            ),
            ability(
                "Star Flurry",
                45,
                2,
                0,
                AttackPattern::Star,
                2,
                vec![],
                vec![],
                vec![],
            ),
            ability(
                "Battle Rage",
                0,
                0,
                0,
                AttackPattern::Single,
                3,
                vec![Buff::DamageBuff {
                    damage: 20,
                    duration: 2,
                    turns_offset: 0,
                }],
                vec![],
                vec![],
            ),
        ],
        trigger: Some(BossTrigger {
            health_percent: 30,
            buffs: Buffs(vec![Buff::DamageBuff {
                damage: 25,
                duration: 3,
                turns_offset: 0,
            }]),
            debuffs: Debuffs::default(),
        }),
        rewards: vec![
            BossReward::Rare(RareKind::AttackScroll),
            BossReward::Rare(RareKind::RevealScroll),
        ],
    }
}

fn tanky_boss() -> BossData {
    BossData {
        boss_type: BossType::Tanky,
        name: SmolStr::from("Bloated Horror"),
        stats: CombatBasicStats {
            health: 1200,
            defense: 55,
            attack: 20,
            range: 2,
        },
        movement_points: 2,
        field_of_view: 3,
        basic_attack: basic_attack(
            AttackPattern::Area,
            1,
            vec![Debuff::SustainedDamage {
                damage: 10,
                duration: 3,
                turns_offset: 0,
            }],
        ),
        abilities: vec![
            ability(
                "Rotting Miasma",
                10,
                2,
                2,
                AttackPattern::Area,
                2,
                vec![],
                vec![Debuff::SustainedDamage {
                    damage: 15,
                    duration: 3,
                    turns_offset: 0,
                }],
                vec![],
            ),
            ability(
                "Regeneration",
                0,
                0,
                0,
                AttackPattern::Single,
                3,
                vec![Buff::Heal {
                    health: 60,
                    duration: 3,
                    turns_offset: 0,
                }],
                vec![],
                vec![],
            ),
        ],
        trigger: Some(BossTrigger {
            health_percent: 30,
            buffs: Buffs(vec![Buff::Heal {
                health: 80,
                duration: 3,
                turns_offset: 0,
            }]),
            debuffs: Debuffs::default(),
        }),
        rewards: vec![
            BossReward::Common(CommonKind::Food),
            BossReward::Common(CommonKind::Gold),
        ],
    }
}

fn mana_boss() -> BossData {
    BossData {
        boss_type: BossType::Mana,
        name: SmolStr::from("Arcane Colossus"),
        stats: CombatBasicStats {
            health: 750,
            defense: 35,
            attack: 35,
            range: 3,
        },
        movement_points: 2,
        field_of_view: 4,
        basic_attack: basic_attack(AttackPattern::Line, 0, vec![]),
        abilities: vec![
            ability(
                "Arcane Lance",
                50,
                3,
                0,
                AttackPattern::Line,
                1,
                vec![],
                vec![],
                vec![],
            ),
            ability(
                "Mana Cataclysm",
                170,
                4,
                2,
                AttackPattern::Area,
                8,
                vec![],
                vec![Debuff::Silence {
                    duration: 2,
                    turns_offset: 0,
                }],
                vec![Debuff::Stun {
                    duration: 2,
                    turns_offset: 0,
                }],
            ),
        ],
        trigger: None,
        rewards: vec![
            BossReward::Rare(RareKind::ManaScroll),
            BossReward::Rare(RareKind::HealScroll),
        ],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_boss_type_has_data() {
        for boss_type in BossType::ALL {
            let data = BossData::from_type(boss_type);
            assert_eq!(data.boss_type, boss_type);
            assert!(!data.name.is_empty());
            assert!(data.stats.health > 0);
            assert!(!data.rewards.is_empty());
        }
    }

    #[test]
    fn attacker_has_directional_attacks_self_buff_and_rage_trigger() {
        let data = BossData::from_type(BossType::Attacker);
        assert_eq!(data.basic_attack.pattern, AttackPattern::Single);
        for pattern in [
            AttackPattern::Diagonal,
            AttackPattern::Sides,
            AttackPattern::Star,
        ] {
            assert!(
                data.abilities.iter().any(|a| a.pattern == pattern),
                "missing {pattern:?} attack"
            );
        }
        assert!(data.abilities.iter().any(|ability| {
            ability
                .buffs
                .0
                .iter()
                .any(|buff| matches!(buff, Buff::DamageBuff { .. }))
        }));

        let trigger = data.trigger.expect("attacker rage trigger");
        assert_eq!(trigger.health_percent, 30);
        assert!(
            trigger
                .buffs
                .0
                .iter()
                .any(|buff| matches!(buff, Buff::DamageBuff { .. }))
        );

        assert_eq!(
            data.rewards,
            vec![
                BossReward::Rare(RareKind::AttackScroll),
                BossReward::Rare(RareKind::RevealScroll),
            ]
        );
    }

    #[test]
    fn tanky_has_high_health_dots_hots_and_area_attacks() {
        let data = BossData::from_type(BossType::Tanky);
        assert!(data.stats.health > BossData::from_type(BossType::Attacker).stats.health);
        assert_eq!(data.basic_attack.pattern, AttackPattern::Area);
        assert!(data.basic_attack.area > 0);
        assert!(
            data.basic_attack
                .debuffs
                .0
                .iter()
                .any(|debuff| matches!(debuff, Debuff::SustainedDamage { .. }))
        );
        assert!(data.abilities.iter().any(|ability| {
            ability
                .debuffs
                .0
                .iter()
                .any(|debuff| matches!(debuff, Debuff::SustainedDamage { .. }))
        }));
        assert!(data.abilities.iter().any(|ability| {
            ability
                .buffs
                .0
                .iter()
                .any(|buff| matches!(buff, Buff::Heal { duration, .. } if *duration > 0))
        }));

        let trigger = data.trigger.expect("tanky heal trigger");
        assert_eq!(trigger.health_percent, 30);
        assert!(
            trigger
                .buffs
                .0
                .iter()
                .any(|buff| matches!(buff, Buff::Heal { .. }))
        );

        assert_eq!(
            data.rewards,
            vec![
                BossReward::Common(CommonKind::Food),
                BossReward::Common(CommonKind::Gold),
            ]
        );
    }

    #[test]
    fn mana_has_no_trigger_and_long_cooldown_area_ultimate() {
        let data = BossData::from_type(BossType::Mana);
        assert!(data.trigger.is_none());
        assert_eq!(data.basic_attack.pattern, AttackPattern::Line);

        let ultimate = data
            .abilities
            .iter()
            .find(|ability| ability.pattern == AttackPattern::Area)
            .expect("area ultimate");
        assert!(ultimate.area > 0);
        assert!(ultimate.cool_down_turns >= 5);
        assert!(
            ultimate
                .debuffs
                .0
                .iter()
                .any(|debuff| matches!(debuff, Debuff::Silence { .. }))
        );
        assert!(
            ultimate
                .self_debuffs
                .0
                .iter()
                .any(|debuff| matches!(debuff, Debuff::Stun { duration: 2, .. }))
        );

        assert_eq!(
            data.rewards,
            vec![
                BossReward::Rare(RareKind::ManaScroll),
                BossReward::Rare(RareKind::HealScroll),
            ]
        );
    }
}
