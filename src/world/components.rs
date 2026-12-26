use bevy::prelude::{Component, IVec2, Resource};
use serde::{Deserialize, Serialize};
use smol_str::SmolStr;

pub type Gold = u16;
pub type Food = u16;
pub type Science = u16;
pub type Mana = u16;

#[derive(Component, Serialize, Deserialize, Clone, Debug, Eq, PartialEq, Hash)]
pub struct PlayerRace(pub SmolStr);

impl PlayerRace {
    pub fn new(name: SmolStr) -> Self {
        Self(name)
    }
}

impl Default for PlayerRace {
    fn default() -> Self {
        Self(SmolStr::from(""))
    }
}

#[derive(
    Component, Deserialize, Serialize, Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord,
)]
pub struct Id(pub u16);

impl Default for Id {
    fn default() -> Self {
        Self(u16::MAX)
    }
}

impl Id {
    pub const BARBARIAN_RANGE: std::ops::Range<usize> = 100..400;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlayerType {
    Human,
    Bot,
}

#[derive(Debug, Clone, Copy)]
pub enum GameMode {
    Online,
    Offline,
}

/// Layer of a map cell, ordered from the bottom of the stack upwards.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum TileLayer {
    Terrain = 0,
    Resource = 1,
    Building = 2,
    Boss = 3,
    Unit = 4,
    Fog = 5,
}

#[derive(Default, Debug, Clone)]
pub struct TileContent {
    pub unit: bool,
    pub building: bool,
    pub boss: bool,
    pub resource: bool,
    pub fog: bool,
}

impl TileContent {
    pub fn from_world(unit: bool, building: bool, boss: bool, resource: bool, fog: bool) -> Self {
        Self {
            unit,
            building,
            boss,
            resource,
            fog,
        }
    }

    pub fn get_top_layer(&self) -> TileLayer {
        if self.fog {
            TileLayer::Fog
        } else if self.unit {
            TileLayer::Unit
        } else if self.boss {
            TileLayer::Boss
        } else if self.building {
            TileLayer::Building
        } else if self.resource {
            TileLayer::Resource
        } else {
            TileLayer::Terrain
        }
    }
}

#[derive(Resource, Default, Clone, Copy)]
pub struct AlreadySelectedTile {
    pub pos: Option<IVec2>,
    pub layer: Option<TileLayer>,
}

#[derive(Debug, Clone)]
pub struct JustSelectedTile {
    pub pos: IVec2,
    pub tile_content: TileContent,
}

#[derive(Component, Deserialize, Debug, Clone, Copy)]
pub struct Cost {
    pub new_level_cost: Gold,
    pub maintenance: Gold,
}

#[derive(Deserialize, Serialize, Debug, Default, Clone, Copy)]
#[repr(u8)]
pub enum MapSize {
    Tiny = 16,
    Small = 20,
    #[default]
    Medium = 24,
    Big = 28,
    Large = 32,
}

#[derive(Deserialize, Serialize, Clone, Copy, Debug, Default)]
#[allow(dead_code)]
#[repr(u8)]
pub enum MapShape {
    Round,
    #[default]
    Jagged,
}

#[derive(Serialize, Default, Debug, Clone, Copy, PartialEq)]
pub enum AiDifficulty {
    Easy,
    #[default]
    Normal,
    Hard,
    Crazy,
}

#[cfg(test)]
mod tile_content_tests {
    use super::*;

    #[test]
    fn top_layer_prefers_higher_layers() {
        let full = TileContent::from_world(true, true, true, true, true);
        assert_eq!(full.get_top_layer(), TileLayer::Fog);

        let no_fog = TileContent::from_world(true, true, true, true, false);
        assert_eq!(no_fog.get_top_layer(), TileLayer::Unit);
    }

    #[test]
    fn boss_sits_above_building_and_below_unit() {
        let boss_with_building = TileContent::from_world(false, true, true, true, false);
        assert_eq!(boss_with_building.get_top_layer(), TileLayer::Boss);

        let empty = TileContent::default();
        assert_eq!(empty.get_top_layer(), TileLayer::Terrain);
    }
}
