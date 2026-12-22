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
    Unit = 3,
    Fog = 4,
}

#[derive(Default, Debug, Clone)]
pub struct TileContent {
    pub biome: bool,
    pub unit: bool,
    pub building: bool,
    pub resource: bool,
    pub fog: bool,
}

impl TileContent {
    pub fn from_world(biome: bool, unit: bool, building: bool, resource: bool, fog: bool) -> Self {
        Self {
            biome,
            unit,
            building,
            resource,
            fog,
        }
    }

    pub fn get_top_layer(&self) -> TileLayer {
        if self.fog {
            TileLayer::Fog
        } else if self.unit {
            TileLayer::Unit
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
    Tiny = 11,
    Small = 16,
    #[default]
    Medium = 24,
    Big = 36,
    Large = 50,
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
