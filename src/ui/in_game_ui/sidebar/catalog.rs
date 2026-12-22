//! Static reads of the game data for the codex.
//!
//! Everything here is derived from [`UiConfig`] (which already owns the units
//! and buildings loaded from RON) and from the plain data modules. No ECS
//! world, map or player state is touched.

use std::collections::HashSet;
use std::mem::discriminant;

use crate::world::components::PlayerRace;
use crate::world::game_configs::UiConfig;
use crate::world::game_resources::data::buffs_and_debuffs::{Buff, Debuff};
use crate::world::game_resources::data::building::{
    BuildingData, BuildingType, EYE_AND_WILL_BUILDINGS, PATH_BUILDINGS, SUPPORT_BUILDINGS,
    WAR_BUILDINGS,
};
use crate::world::game_resources::data::ui_race_data::UiRaceData;
use crate::world::game_resources::data::unit::{
    CombatUnitData, UniqueLevelAbility, UnitLevel, UnitType, UnitsData,
};

/// Races shown first, in the order the design document lists them.
const PREFERRED_RACE_ORDER: [&str; 3] = ["FireMages", "StoneMages", "WaterMages"];

/// The barbarian faction is an AI-only race with no content of its own, so it
/// is not part of the codex.
const HIDDEN_RACES: [&str; 1] = ["Barbarian"];

/// Base buildings shared by every race, in display order.
pub const COMMON_BUILDINGS: [BuildingType; 7] = [
    BuildingType::Capital,
    BuildingType::CapturedCity,
    BuildingType::BarbarianCity,
    BuildingType::House,
    BuildingType::MediumBuilding,
    BuildingType::LargeBuilding,
    BuildingType::ResearchCenter,
];

/// Unit archetypes shown under `Units`, in display order.
pub const UNIT_TYPES: [UnitType; 4] = [
    UnitType::DamageDealer,
    UnitType::Support,
    UnitType::Skill,
    UnitType::Helper,
];

/// Combat archetypes stored in [`UnitsData`].
pub const COMBAT_UNIT_TYPES: [UnitType; 3] =
    [UnitType::DamageDealer, UnitType::Support, UnitType::Skill];

/// All races in a stable display order.
pub fn ordered_races(ui: &UiConfig) -> Vec<PlayerRace> {
    let mut races: Vec<PlayerRace> = ui
        .races_data
        .keys()
        .filter(|race| !HIDDEN_RACES.contains(&race.0.as_str()))
        .cloned()
        .collect();

    races.sort_by(|a, b| {
        let rank = |id: &str| {
            PREFERRED_RACE_ORDER
                .iter()
                .position(|preferred| *preferred == id)
                .unwrap_or(PREFERRED_RACE_ORDER.len())
        };
        rank(&a.0).cmp(&rank(&b.0)).then_with(|| a.0.cmp(&b.0))
    });

    races
}

/// Everything the codex needs to know about one race.
pub struct RaceView<'a> {
    pub ui_data: Option<&'a UiRaceData>,
    pub units: Option<&'a UnitsData>,
    buildings: Option<&'a crate::world::game_resources::data::building::BuildingsData>,
}

impl<'a> RaceView<'a> {
    pub fn new(ui: &'a UiConfig, race: &PlayerRace) -> Self {
        Self {
            ui_data: ui.races_data.get(race),
            units: ui.units_data_of(race),
            buildings: ui.buildings_data_of(race),
        }
    }

    /// Combat unit data for an archetype, or `None` for the helper (which is a
    /// constant in `data::unit`).
    pub fn combat_unit(&self, unit_type: UnitType) -> Option<&'a CombatUnitData> {
        let units = self.units?;
        units.0.get(unit_type.index())
    }

    pub fn abilities(&self, unit_type: UnitType) -> &'a [UniqueLevelAbility] {
        self.combat_unit(unit_type)
            .map(|unit| unit.unique_level_abilities.0.as_slice())
            .unwrap_or(&[])
    }

    pub fn ability(&self, unit_type: UnitType, index: usize) -> Option<&'a UniqueLevelAbility> {
        self.abilities(unit_type).get(index)
    }

    /// Level of a building type, including the race-specific one loaded from
    /// the race asset. Common buildings come from the constants in
    /// `data::building`.
    pub fn building(&self, building_type: BuildingType) -> Option<BuildingData> {
        if building_type == BuildingType::UniqueRaceBuilding {
            self.buildings.and_then(|data| {
                data.0
                    .iter()
                    .find(|building| building.building_type == building_type)
                    .cloned()
            })
        } else {
            BuildingData::from_type(building_type)
        }
    }

    /// Building types available to this race: the shared ones plus the
    /// race-specific building when it is loaded.
    pub fn building_types(&self) -> Vec<BuildingType> {
        let mut types = COMMON_BUILDINGS.to_vec();
        types.extend(EYE_AND_WILL_BUILDINGS);
        types.extend(PATH_BUILDINGS);
        types.extend(WAR_BUILDINGS);
        types.extend(SUPPORT_BUILDINGS);
        if self.buildings.is_some_and(|data| {
            data.0
                .iter()
                .any(|b| b.building_type == BuildingType::UniqueRaceBuilding)
        }) {
            types.push(BuildingType::UniqueRaceBuilding);
        }
        types
    }

    /// Skills of this race that apply the same buff variant at any level.
    pub fn skills_using_buff(&self, buff: &Buff) -> Vec<(UnitType, usize)> {
        let mut found = Vec::new();
        for unit_type in COMBAT_UNIT_TYPES {
            for (index, ability) in self.abilities(unit_type).iter().enumerate() {
                if ability
                    .buffs
                    .0
                    .iter()
                    .any(|applied| discriminant(applied) == discriminant(buff))
                {
                    found.push((unit_type, index));
                }
            }
        }
        found
    }

    /// Skills of this race that apply the same debuff variant at any level.
    pub fn skills_using_debuff(&self, debuff: &Debuff) -> Vec<(UnitType, usize)> {
        let mut found = Vec::new();
        for unit_type in COMBAT_UNIT_TYPES {
            for (index, ability) in self.abilities(unit_type).iter().enumerate() {
                if ability
                    .debuffs
                    .0
                    .iter()
                    .any(|applied| discriminant(applied) == discriminant(debuff))
                {
                    found.push((unit_type, index));
                }
            }
        }
        found
    }
}

/// Every buff variant applied by any race's skills, in a stable order.
pub fn buff_entries(ui: &UiConfig) -> Vec<&Buff> {
    let mut seen = HashSet::new();
    let mut entries = Vec::new();
    for race in ordered_races(ui) {
        let Some(units) = ui.units_data_of(&race) else {
            continue;
        };
        for unit in &units.0 {
            for ability in &unit.unique_level_abilities.0 {
                for buff in &ability.buffs.0 {
                    if seen.insert(discriminant(buff)) {
                        entries.push(buff);
                    }
                }
            }
        }
    }
    entries
}

/// Every debuff variant applied by any race's skills, in a stable order.
pub fn debuff_entries(ui: &UiConfig) -> Vec<&Debuff> {
    let mut seen = HashSet::new();
    let mut entries = Vec::new();
    for race in ordered_races(ui) {
        let Some(units) = ui.units_data_of(&race) else {
            continue;
        };
        for unit in &units.0 {
            for ability in &unit.unique_level_abilities.0 {
                for debuff in &ability.debuffs.0 {
                    if seen.insert(discriminant(debuff)) {
                        entries.push(debuff);
                    }
                }
            }
        }
    }
    entries
}

/// Level at which an ability becomes available. Abilities unlock one per level.
pub fn ability_level(index: usize) -> UnitLevel {
    match index {
        0 => UnitLevel::Beginner,
        1 => UnitLevel::Master,
        _ => UnitLevel::Holy,
    }
}

/// Icon index of the `index`-th ability. Slot `0` is the basic attack, so
/// abilities start at `1`.
pub fn skill_icon_index(index: usize) -> usize {
    index + 1
}
