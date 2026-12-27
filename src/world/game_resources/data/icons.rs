use bevy::asset::{Handle, UntypedHandle};
use bevy::image::Image;
use bevy::platform::collections::HashMap;

use crate::world::game_resources::data::boss::BossType;
use crate::world::game_resources::data::building::{BuildingBranch, BuildingType};
use crate::world::game_resources::data::resource::CommonKind;
use crate::world::game_resources::data::ui_race_data::UiRaceData;
use crate::world::game_resources::data::unit::UnitType;

pub const GATHER_ICON_PATH: &str = "core/shared/icons/gather.png";

/// UI icons shared by every race. Race-specific icons (portrait, skills,
/// capital and captured city) stay in [`UiRaceData`].
#[derive(Debug, Default, Clone)]
pub struct Icons {
    pub gather: Handle<Image>,
    pub units: HashMap<UnitType, Handle<Image>>,
    pub buildings: HashMap<BuildingType, Handle<Image>>,
    pub bosses: HashMap<BossType, Handle<Image>>,
    pub branches: HashMap<BuildingBranch, Handle<Image>>,
    pub resources: HashMap<CommonKind, Handle<Image>>,
}

impl Icons {
    pub fn gather_image(&self) -> Handle<Image> {
        self.gather.clone()
    }

    pub fn unit_image(&self, unit_type: UnitType) -> Option<Handle<Image>> {
        self.units.get(&unit_type).cloned()
    }

    pub fn boss_image(&self, boss_type: BossType) -> Option<Handle<Image>> {
        self.bosses.get(&boss_type).cloned()
    }

    /// Preview icon for a shared common resource.
    pub fn common_resource_image(&self, kind: CommonKind) -> Option<Handle<Image>> {
        self.resources.get(&kind).cloned()
    }

    /// Icon for a building-tree branch such as `Economy` or `War`.
    pub fn branch_image(&self, branch: BuildingBranch) -> Option<Handle<Image>> {
        self.branches.get(&branch).cloned()
    }

    /// Icon for `building_type`. `Capital` and `CapturedCity` are race-specific,
    /// so their icons come from `race_data`.
    pub fn building_image(
        &self,
        race_data: Option<&UiRaceData>,
        building_type: BuildingType,
    ) -> Option<Handle<Image>> {
        match building_type {
            BuildingType::Capital => race_data.map(|data| data.capital.clone()),
            BuildingType::CapturedCity => race_data.map(|data| data.captured_city.clone()),
            _ => self.buildings.get(&building_type).cloned(),
        }
    }

    pub fn handles(&self) -> impl Iterator<Item = UntypedHandle> + '_ {
        self.units
            .values()
            .chain(self.buildings.values())
            .chain(self.bosses.values())
            .chain(self.branches.values())
            .chain(self.resources.values())
            .chain(std::iter::once(&self.gather))
            .map(|handle| handle.clone().untyped())
    }
}
