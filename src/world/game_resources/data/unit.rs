use bevy::prelude::{Asset, Bundle, Component, TypePath};
use serde::Deserialize;
use smol_str::SmolStr;

use crate::world::components::{Cost, Food, Gold, Id, Mana, PlayerRace, Science};
use crate::world::game_resources::data::buffs_and_debuffs::{Buffs, Debuffs};

#[derive(Component, Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum UnitLevel {
    #[default]
    Beginner = 0,
    Master = 1,
    Holy = 2,
}

impl UnitLevel {
    pub const ALL: [UnitLevel; 3] = [UnitLevel::Beginner, UnitLevel::Master, UnitLevel::Holy];

    pub fn next(&self) -> Option<UnitLevel> {
        match self {
            Self::Beginner => Some(Self::Master),
            Self::Master => Some(Self::Holy),
            Self::Holy => None,
        }
    }
}

#[derive(Component, Deserialize, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum UnitType {
    Support,
    DamageDealer,
    Skill,
    Helper,
}

impl UnitType {
    pub const ALL: [UnitType; 4] = [
        UnitType::DamageDealer,
        UnitType::Support,
        UnitType::Skill,
        UnitType::Helper,
    ];

    pub fn index(&self) -> usize {
        use UnitType::*;
        match self {
            DamageDealer => 0,
            Support => 1,
            Skill => 2,
            Helper => 3,
        }
    }

    /// Shared unit archetype icon, relative to `assets/`.
    pub fn icon_path(&self) -> &'static str {
        use UnitType::*;
        match self {
            DamageDealer => "core/shared/icons/dd.png",
            Support => "core/shared/icons/support.png",
            Skill => "core/shared/icons/skill.png",
            Helper => "core/shared/icons/helper.png",
        }
    }

    /// Science needed to unlock this unit level. Helpers are free and always
    /// available; combat archetypes scale with the level.
    pub fn unlock_science(&self, level: UnitLevel) -> Science {
        use UnitType::*;
        let base: Science = match self {
            DamageDealer => 10,
            Support => 12,
            Skill => 14,
            Helper => 0,
        };
        if base == 0 {
            0
        } else {
            base.saturating_mul(level as u16 + 1)
        }
    }
}

//----------------------------------------//

#[derive(Component, Deserialize, Debug, Clone, Copy)]
pub struct CombatBasicStats {
    pub health: u16,
    pub defense: u16,
    pub attack: u16,
    pub range: u16,
}

#[derive(Deserialize, Debug, Clone)]
pub struct UniqueLevelAbility {
    pub name: SmolStr,
    pub buffs: Buffs,
    pub debuffs: Debuffs,
    pub mana_amount_needs: Mana,
    pub damage: u16,
    pub cool_down_turns: u16,
    pub range: u8,
    pub area: u8,
}

#[derive(Component, Deserialize, Debug, Clone)]
pub struct LevelAbilities(pub Vec<UniqueLevelAbility>);

#[derive(Component, Deserialize, Debug, Clone)]
pub struct MovementPoints(pub u16);

/// Максимальные очки движения юнита. Восстанавливаются в начале хода игрока,
/// которому принадлежит юнит.
#[derive(Component, Debug, Clone, Copy)]
pub struct MovementPointsMax(pub u16);

#[derive(Component, Deserialize, Debug, Clone)]
pub struct FieldOfView(pub u16);

#[derive(Component, Deserialize, Debug, Clone)]
pub struct LevelCost(pub Vec<Cost>);

impl LevelCost {
    pub fn level_cost(&self, level: UnitLevel) -> Option<Cost> {
        self.0.get(level as usize).cloned()
    }
}

#[derive(Component, Deserialize, Debug, Clone)]
pub struct CurrentHp(pub u16);

/// Полный набор данных юнитов одной расы. Читается из RON-ассета
/// (`units_data.ron`) при стартовой загрузке.
#[derive(Asset, TypePath, Deserialize, Debug, Clone)]
pub struct UnitsData(pub [CombatUnitData; 3]);

impl UnitsData {
    /// How many levels (and ability nodes) `unit_type` has for this race.
    /// Returns `0` for the builder, which is stored outside `UnitsData`.
    pub fn level_count(&self, unit_type: UnitType) -> usize {
        self.0
            .get(unit_type.index())
            .map(|data| {
                data.unique_level_abilities
                    .0
                    .len()
                    .clamp(1, UnitLevel::ALL.len())
            })
            .unwrap_or(0)
    }
}

#[derive(Bundle, Deserialize, Debug, Clone)]
pub struct CombatUnitData {
    pub unit_type: UnitType,
    pub level_economy: LevelCost,
    pub current_hp: CurrentHp,
    pub basic_stats: CombatBasicStats,
    pub movement_points: MovementPoints,
    pub field_of_view: FieldOfView,
    pub unique_level_abilities: LevelAbilities,
}

#[derive(Bundle, Debug, Clone)]
pub struct CombatUnit {
    pub player_id: Id,
    pub player_race: PlayerRace,
    pub level: UnitLevel,
    pub unit_data: CombatUnitData, // read from config
    pub active_buffs: Buffs,
    pub active_debuffs: Debuffs,
}

//----------------------------------------//

#[derive(Component, Debug, Clone)]
pub struct HelperBasicStats {
    pub health: u16,
    pub defense: u16,
    pub build_gather_points: u8,
}

/// Цена найма юнита (у строителя — в городе).
#[derive(Component, Debug, Clone, Copy)]
pub struct UnitCost(pub Gold);

#[derive(Bundle, Debug, Clone)]
pub struct HelperData {
    pub unit_type: UnitType,
    pub basic_stats: HelperBasicStats,
    pub movement_points: MovementPoints,
    pub field_of_view: FieldOfView,
    pub unit_cost: UnitCost,
}

/// Food upkeep of a builder per round.
pub const HELPER_FOOD_UPKEEP: Food = 5;

pub const HELPER: HelperData = HelperData {
    unit_type: UnitType::Helper,
    basic_stats: HelperBasicStats {
        health: 1,
        defense: 0,
        build_gather_points: 3,
    },
    movement_points: MovementPoints(2),
    field_of_view: FieldOfView(2),
    unit_cost: UnitCost(10),
};

#[derive(Bundle, Debug, Clone)]
pub struct Helper {
    pub player_id: Id,
    pub player_race: PlayerRace,
    pub unit_data: HelperData,
    pub active_buffs: Buffs,
    pub active_debuffs: Debuffs,
}
