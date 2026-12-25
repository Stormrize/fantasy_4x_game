use bevy::asset::Handle;
use bevy::image::Image;
use smol_str::SmolStr;

use crate::world::game_resources::data::unit::UnitType;

#[derive(Debug, Clone)]
pub struct UiRaceData {
    pub id: SmolStr,
    pub description: String,
    pub ui_icon: Handle<Image>,
    pub visual_path: String,
    pub unit_data_path: String,
    pub building_data_path: String,

    // per-race city icons
    pub capital: Handle<Image>,
    pub captured_city: Handle<Image>,

    // skills icons
    pub damage_dealer_icons: Vec<Handle<Image>>,
    pub support_icons: Vec<Handle<Image>>,
    pub skill_icons: Vec<Handle<Image>>,
}

impl UiRaceData {
    /// Icon for skill `index`, where `0` is the basic attack and `1..` are the
    /// unit abilities. Returns `None` when the manifest has fewer icons.
    pub fn skill_image(&self, unit_type: UnitType, index: usize) -> Option<Handle<Image>> {
        match unit_type {
            UnitType::DamageDealer => self.damage_dealer_icons.get(index),
            UnitType::Support => self.support_icons.get(index),
            UnitType::Skill => self.skill_icons.get(index),
            // Builders use the shared gather / building icons instead of skill slots.
            UnitType::Helper => None,
        }
        .cloned()
    }
}
