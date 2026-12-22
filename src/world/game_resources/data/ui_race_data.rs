use bevy::asset::Handle;
use bevy::image::Image;
use smol_str::SmolStr;

use crate::world::game_resources::data::building::BuildingType;
use crate::world::game_resources::data::unit::UnitType;

#[derive(Debug, Clone)]
pub struct UiRaceData {
    pub id: SmolStr,
    pub description: String,
    pub ui_icon: Handle<Image>,
    pub visual_path: String,
    pub unit_data_path: String,
    pub building_data_path: String,

    // skills icons
    pub damage_dealer_icons: Vec<Handle<Image>>,
    pub support_icons: Vec<Handle<Image>>,
    pub skill_icons: Vec<Handle<Image>>,

    // gather icon
    pub helper_gather: Handle<Image>,

    // build icons
    pub house: Handle<Image>,
    pub medium_building: Handle<Image>,
    pub large_building: Handle<Image>,
    pub spawning_building: Handle<Image>,
    pub research_center: Handle<Image>,
    pub unique_building: Handle<Image>,
    // unit icons
    pub dd_icon: Handle<Image>,
    pub support_icon: Handle<Image>,
    pub skill_icon: Handle<Image>,
    pub helper_icon: Handle<Image>,
}

impl UiRaceData {
    /// Icon for skill `index`, where `0` is the basic attack and `1..` are the
    /// unit abilities. Returns `None` when the manifest has fewer icons.
    pub fn skill_image(&self, unit_type: UnitType, index: usize) -> Option<Handle<Image>> {
        match unit_type {
            UnitType::DamageDealer => self.damage_dealer_icons.get(index),
            UnitType::Support => self.support_icons.get(index),
            UnitType::Skill => self.skill_icons.get(index),
            // Builders use the gather / building icons instead of skill slots.
            UnitType::Helper => None,
        }
        .cloned()
    }

    pub fn helper_gather_image(&self) -> Handle<Image> {
        self.helper_gather.clone()
    }

    /// Icon of a unit archetype, used by the building spawn buttons.
    pub fn unit_image(&self, unit_type: UnitType) -> Handle<Image> {
        match unit_type {
            UnitType::DamageDealer => self.dd_icon.clone(),
            UnitType::Support => self.support_icon.clone(),
            UnitType::Skill => self.skill_icon.clone(),
            UnitType::Helper => self.helper_icon.clone(),
        }
    }

    /// Icon for a building the selected builder can construct.
    pub fn building_image(&self, building_type: BuildingType) -> Option<Handle<Image>> {
        let image = match building_type {
            BuildingType::House => &self.house,
            BuildingType::MediumBuilding => &self.medium_building,
            BuildingType::LargeBuilding => &self.large_building,
            BuildingType::ResearchCenter => &self.research_center,
            BuildingType::UniqueRaceBuilding => &self.unique_building,
            BuildingType::Capital | BuildingType::CapturedCity | BuildingType::BarbarianCity => {
                return None;
            }
            // New branches reuse the closest existing icons for now.
            BuildingType::Watchtower
            | BuildingType::Beacon
            | BuildingType::DarkIdol
            | BuildingType::ProtectionTotem
            | BuildingType::Ward => &self.large_building,
            BuildingType::Road
            | BuildingType::Bridge
            | BuildingType::TeleportGate
            | BuildingType::Fortification
            | BuildingType::Wall => &self.house,
            BuildingType::FieldCamp
            | BuildingType::Mine
            | BuildingType::RallyPoint
            | BuildingType::Forge => &self.spawning_building,
            BuildingType::ManaSource
            | BuildingType::ManaAccumulator
            | BuildingType::SoulCollector
            | BuildingType::Infirmary
            | BuildingType::ManaShield => &self.research_center,
        };
        Some(image.clone())
    }
}
