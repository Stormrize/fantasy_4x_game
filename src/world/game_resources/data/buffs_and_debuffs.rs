use std::hash::{Hash, Hasher};
use std::mem::discriminant;

use bevy::prelude::Component;
use serde::Deserialize;

#[allow(unused)]
#[allow(clippy::enum_variant_names)]
#[derive(Debug, Deserialize, Clone)]
pub enum Buff {
    Heal {
        health: u16,
        duration: u16,
        turns_offset: u16,
    },
    Cleanse,
    DamageBuff {
        damage: u16,
        duration: u16,
        turns_offset: u16,
    },
    DefenseBuff {
        defense: u16,
        duration: u16,
        turns_offset: u16,
    },
    HealthBuff {
        health: u16,
        duration: u16,
        turns_offset: u16,
    },
    MovementBuff {
        movement_points: u16,
        duration: u16,
        turns_offset: u16,
    },
    DamageReflection {
        damage: u16,
        duration: u16,
        turns_offset: u16,
    },
    Summon {
        attack: u8,
        defense: u8,
        health: u8,
        range: u8,
        movement_points: u8,
        duration: u8,
    },
    VulnerabilityBuff {
        duration: u16,
        turns_offset: u16,
    },
}

/// Buff definitions from unit abilities (and legacy storage on buildings/helpers).
#[derive(Component, Deserialize, Debug, Default, Clone)]
pub struct Buffs(pub Vec<Buff>);

impl Buff {
    /// Turns to wait before the effect activates (`turns_offset`).
    pub fn turns_offset(&self) -> u16 {
        match self {
            Buff::Heal { turns_offset, .. }
            | Buff::DamageBuff { turns_offset, .. }
            | Buff::DefenseBuff { turns_offset, .. }
            | Buff::HealthBuff { turns_offset, .. }
            | Buff::MovementBuff { turns_offset, .. }
            | Buff::DamageReflection { turns_offset, .. }
            | Buff::VulnerabilityBuff { turns_offset, .. } => *turns_offset,
            Buff::Cleanse | Buff::Summon { .. } => 0,
        }
    }

    /// How many turns the effect stays active after activation.
    pub fn duration(&self) -> u16 {
        match self {
            Buff::Heal { duration, .. }
            | Buff::DamageBuff { duration, .. }
            | Buff::DefenseBuff { duration, .. }
            | Buff::HealthBuff { duration, .. }
            | Buff::MovementBuff { duration, .. }
            | Buff::DamageReflection { duration, .. }
            | Buff::VulnerabilityBuff { duration, .. } => *duration,
            Buff::Cleanse => 0,
            Buff::Summon { duration, .. } => *duration as u16,
        }
    }

    /// Effects that are applied once and leave no running timer.
    pub fn is_instant(&self) -> bool {
        matches!(self, Buff::Cleanse) || matches!(self, Buff::Heal { duration: 0, .. })
    }
}

#[allow(unused)]
#[allow(clippy::enum_variant_names)]
#[derive(Deserialize, Debug, Clone)]
pub enum Debuff {
    SustainedDamage {
        damage: u16,
        duration: u16,
        turns_offset: u16, // after how many turns skill is going to be used
    },
    Stun {
        duration: u16, // cant do anything
        turns_offset: u16,
    },
    Freeze {
        duration: u16,
        turns_offset: u16,
    },
    Root {
        duration: u16, // cant walk
        turns_offset: u16,
    },
    Silence {
        duration: u16, // cant use skills
        turns_offset: u16,
    },
    Parasite {
        // less hp every turn
        health: u16,
        duration: u16,
        turns_offset: u16,
    },
    DamageDebuff {
        // less hp
        attack: u16,
        duration: u16,
        turns_offset: u16,
    },
    DefenseDebuff {
        // less defense
        defense: u16,
        duration: u16,
        turns_offset: u16,
    },
    IgnoreDefense,
    HealthDebuff {
        // less health
        health: u16,
        duration: u16,
        turns_offset: u16,
    },
    Slowdown {
        // less movement points
        movement_points: u16,
        duration: u16,
        turns_offset: u16,
    },
    RangeDebuff {
        range: u16,
        duration: u16,
        turns_offset: u16,
    },
}

/// Debuff definitions from unit abilities (and legacy storage on buildings/helpers).
#[derive(Component, Deserialize, Debug, Default, Clone)]
pub struct Debuffs(pub Vec<Debuff>);

impl Debuff {
    /// Turns to wait before the effect activates (`turns_offset`).
    pub fn turns_offset(&self) -> u16 {
        match self {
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
            | Debuff::RangeDebuff { turns_offset, .. } => *turns_offset,
            Debuff::IgnoreDefense => 0,
        }
    }

    /// How many turns the effect stays active after activation.
    pub fn duration(&self) -> u16 {
        match self {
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
            | Debuff::RangeDebuff { duration, .. } => *duration,
            Debuff::IgnoreDefense => 0,
        }
    }
}

/// A buff variant used as a codex entry.
///
/// The codex documents effect kinds, not the concrete values a skill applies.
/// Equality and hashing therefore compare the variant with
/// [`std::mem::discriminant`]; adding a new [`Buff`] variant needs no changes
/// here.
#[derive(Clone, Debug)]
pub struct BuffId(Buff);

impl BuffId {
    pub fn new(buff: &Buff) -> Self {
        Self(buff.clone())
    }

    pub fn buff(&self) -> &Buff {
        &self.0
    }
}

impl PartialEq for BuffId {
    fn eq(&self, other: &Self) -> bool {
        discriminant(&self.0) == discriminant(&other.0)
    }
}

impl Eq for BuffId {}

impl Hash for BuffId {
    fn hash<H: Hasher>(&self, state: &mut H) {
        discriminant(&self.0).hash(state);
    }
}

/// A debuff variant used as a codex entry. See [`BuffId`].
#[derive(Clone, Debug)]
pub struct DebuffId(Debuff);

impl DebuffId {
    pub fn new(debuff: &Debuff) -> Self {
        Self(debuff.clone())
    }

    pub fn debuff(&self) -> &Debuff {
        &self.0
    }
}

impl PartialEq for DebuffId {
    fn eq(&self, other: &Self) -> bool {
        discriminant(&self.0) == discriminant(&other.0)
    }
}

impl Eq for DebuffId {}

impl Hash for DebuffId {
    fn hash<H: Hasher>(&self, state: &mut H) {
        discriminant(&self.0).hash(state);
    }
}
