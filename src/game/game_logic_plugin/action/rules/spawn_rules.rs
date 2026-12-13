//! Rules for hiring units in city buildings.
//!
//! Both the command panel and the spawn action read this module, so the
//! buttons shown as usable can never disagree with what the action allows.
//! To change what a building offers, edit [`hireable_units`] or
//! [`spawn_level`]; the UI layout and the action pick the change up
//! automatically.

use crate::world::game_resources::data::building::{BuildingLevel, BuildingType};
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
pub fn hireable_units(kind: BuildingType) -> &'static [UnitType] {
    match kind {
        BuildingType::Capital | BuildingType::CapturedCity => &[UnitType::Helper],
        BuildingType::SpawningBuilding => &SPAWN_SLOTS,
        _ => &[],
    }
}

/// Level of the combat units a `kind` building at `level` produces.
pub fn spawn_level(kind: BuildingType, level: BuildingLevel) -> Option<UnitLevel> {
    match kind {
        BuildingType::SpawningBuilding => Some(match level {
            BuildingLevel::Standard => UnitLevel::Beginner,
            BuildingLevel::Advanced => UnitLevel::Master,
            BuildingLevel::Complex => UnitLevel::Holy,
        }),
        _ => None,
    }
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
    fn capital_hires_only_helpers() {
        assert_eq!(hireable_units(BuildingType::Capital), &[UnitType::Helper]);

        for unit in SPAWN_SLOTS {
            let hired = hire_level(BuildingType::Capital, BuildingLevel::Standard, unit);
            if unit == UnitType::Helper {
                assert!(matches!(hired, Some(UnitLevel::Beginner)));
            } else {
                assert!(hired.is_none());
            }
        }
    }

    #[test]
    fn spawning_building_level_selects_unit_level() {
        let cases = [
            (BuildingLevel::Standard, UnitLevel::Beginner),
            (BuildingLevel::Advanced, UnitLevel::Master),
            (BuildingLevel::Complex, UnitLevel::Holy),
        ];

        for (building_level, unit_level) in cases {
            for unit in [UnitType::DamageDealer, UnitType::Support, UnitType::Skill] {
                let hired = hire_level(BuildingType::SpawningBuilding, building_level, unit);
                assert!(matches!(hired, Some(level) if level as usize == unit_level as usize));
            }
            // The helper is level-less and always comes out as Beginner.
            assert!(matches!(
                hire_level(
                    BuildingType::SpawningBuilding,
                    building_level,
                    UnitType::Helper
                ),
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
            BuildingType::UniqueRaceBuilding,
        ] {
            assert!(hireable_units(building).is_empty());
        }
    }
}
