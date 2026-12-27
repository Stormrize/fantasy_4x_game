//! Rules for hiring units in city buildings.
//!
//! Both the command panel and the spawn action read this module, so the
//! buttons shown as usable can never disagree with what the action allows.
//! To change what a building offers, edit [`hireable_units`] or
//! [`spawn_level`]; the UI layout and the action pick the change up
//! automatically.

use crate::world::components::Gold;
use crate::world::game_resources::data::building::{
    BuildingData, BuildingEffect, BuildingLevel, BuildingType,
};
use crate::world::game_resources::data::unit::{UnitLevel, UnitType};

/// Unit types shown in the building command layout, in display order.
///
/// Every building draws the same slots; whether a slot is usable is decided by
/// [`hireable_units`]. Add a unit type here to give it a slot everywhere.
pub const SPAWN_SLOTS: [UnitType; 4] = [
    UnitType::DamageDealer,
    UnitType::Support,
    UnitType::Skill,
    UnitType::Helper,
];

/// Unit types `kind` can hire. An empty slice means the building has no spawn
/// commands at all.
///
/// The capital is the primary spawner and can hire every archetype; captured
/// cities only hire builders. `RallyPoint` is an extra spawner away from the
/// capital (or additional capacity).
pub fn hireable_units(kind: BuildingType) -> &'static [UnitType] {
    match kind {
        BuildingType::Capital | BuildingType::RallyPoint => &SPAWN_SLOTS,
        BuildingType::CapturedCity => &[UnitType::Helper],
        _ => &[],
    }
}

/// Level of the combat units a `kind` building at `level` produces.
pub fn spawn_level(kind: BuildingType, level: BuildingLevel) -> Option<UnitLevel> {
    match kind {
        BuildingType::Capital | BuildingType::RallyPoint => Some(match level {
            BuildingLevel::Standard => UnitLevel::Beginner,
            BuildingLevel::Advanced => UnitLevel::Master,
            BuildingLevel::Complex => UnitLevel::Holy,
        }),
        _ => None,
    }
}

/// Unit hire discount granted by the building (Forge) at this level.
pub fn spawn_discount_percent(kind: BuildingType, level: BuildingLevel) -> u16 {
    let Some(data) = BuildingData::from_type(kind) else {
        return 0;
    };
    match data.stats(level).effect() {
        BuildingEffect::SpawnDiscount { percent } => percent.min(100),
        _ => 0,
    }
}

/// Hire cost after the percentage discount.
pub fn discounted_cost(cost: Gold, percent: u16) -> Gold {
    let discount = (u32::from(cost) * u32::from(percent.min(100)) / 100) as u16;
    cost.saturating_sub(discount)
}

/// The level `kind` hires `unit_type` at, or `None` when it cannot hire it.
///
/// Helpers have a single archetype, so they always come out as `Beginner`
/// regardless of the building level.
pub fn hire_level(
    kind: BuildingType,
    level: BuildingLevel,
    unit_type: UnitType,
) -> Option<UnitLevel> {
    if !hireable_units(kind).contains(&unit_type) {
        return None;
    }
    match unit_type {
        UnitType::Helper => Some(UnitLevel::Beginner),
        _ => spawn_level(kind, level),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn capital_hires_all_archetypes() {
        assert_eq!(hireable_units(BuildingType::Capital), &SPAWN_SLOTS);

        for unit in SPAWN_SLOTS {
            let hired = hire_level(BuildingType::Capital, BuildingLevel::Standard, unit);
            assert_eq!(hired, Some(UnitLevel::Beginner), "capital slot {unit:?}");
        }
    }

    #[test]
    fn capital_level_selects_unit_level() {
        let cases = [
            (BuildingLevel::Standard, UnitLevel::Beginner),
            (BuildingLevel::Advanced, UnitLevel::Master),
            (BuildingLevel::Complex, UnitLevel::Holy),
        ];

        for (building_level, unit_level) in cases {
            for unit in [UnitType::DamageDealer, UnitType::Support, UnitType::Skill] {
                let hired = hire_level(BuildingType::Capital, building_level, unit);
                assert!(
                    matches!(hired, Some(level) if level == unit_level),
                    "capital level {building_level:?} must hire {unit_level:?}"
                );
            }
        }
    }

    #[test]
    fn rally_point_level_selects_unit_level() {
        let cases = [
            (BuildingLevel::Standard, UnitLevel::Beginner),
            (BuildingLevel::Advanced, UnitLevel::Master),
            (BuildingLevel::Complex, UnitLevel::Holy),
        ];

        for (building_level, unit_level) in cases {
            for unit in [UnitType::DamageDealer, UnitType::Support, UnitType::Skill] {
                let hired = hire_level(BuildingType::RallyPoint, building_level, unit);
                assert!(matches!(hired, Some(level) if level as usize == unit_level as usize));
            }
            // The helper is level-less and always comes out as Beginner.
            assert!(matches!(
                hire_level(BuildingType::RallyPoint, building_level, UnitType::Helper),
                Some(UnitLevel::Beginner)
            ));
        }
    }

    #[test]
    fn ordinary_buildings_hire_nothing() {
        for building in [
            BuildingType::BarbarianCity,
            BuildingType::House,
            BuildingType::MediumBuilding,
            BuildingType::LargeBuilding,
            BuildingType::ResearchCenter,
            BuildingType::Watchtower,
            BuildingType::Beacon,
            BuildingType::DarkIdol,
            BuildingType::ProtectionTotem,
            BuildingType::Ward,
            BuildingType::Road,
            BuildingType::Bridge,
            BuildingType::TeleportGate,
            BuildingType::Fortification,
            BuildingType::Wall,
            BuildingType::FieldCamp,
            BuildingType::Mine,
            BuildingType::Forge,
            BuildingType::ManaSource,
            BuildingType::ManaAccumulator,
            BuildingType::SoulCollector,
            BuildingType::Infirmary,
            BuildingType::ManaShield,
        ] {
            assert!(hireable_units(building).is_empty());
        }
    }

    #[test]
    fn forge_discounts_spawn_cost() {
        let percent = spawn_discount_percent(BuildingType::Forge, BuildingLevel::Advanced);
        assert_eq!(percent, 20);
        assert_eq!(discounted_cost(50, percent), 40);
        assert_eq!(discounted_cost(10, 100), 0);
    }
}
