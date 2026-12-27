use crate::world::components::{Id, PlayerRace};
use serde::Deserialize;

// regular resources

#[derive(Deserialize, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum CommonKind {
    Food,    // small biome
    Gold,    // medium biome
    Science, // large biome
}

impl CommonKind {
    pub const ALL: [CommonKind; 3] = [CommonKind::Food, CommonKind::Gold, CommonKind::Science];

    pub fn index(self) -> usize {
        self as usize
    }

    pub fn amount_range(self) -> (u32, u32) {
        match self {
            CommonKind::Food => (4, 8),
            CommonKind::Gold => (4, 8),
            CommonKind::Science => (1, 3),
        }
    }

    /// Shared model path for this resource, relative to `assets/`.
    pub fn model_path(self) -> &'static str {
        match self {
            CommonKind::Food => "models/resources/food.glb#Scene0",
            CommonKind::Gold => "models/resources/gold.glb#Scene0",
            // Science is depicted as sharp mana crystals.
            CommonKind::Science => "models/resources/mana.glb#Scene0",
        }
    }

    /// Preview icon path, relative to `assets/`.
    pub fn icon_path(self) -> &'static str {
        match self {
            CommonKind::Food => "models/resources/previews/food.png",
            CommonKind::Gold => "models/resources/previews/gold.png",
            CommonKind::Science => "models/resources/previews/mana.png",
        }
    }

    /// Renderer scale that normalizes the shared model to the tile size.
    pub fn model_scale(self) -> f32 {
        match self {
            CommonKind::Food => 0.10,
            CommonKind::Gold => 0.07,
            CommonKind::Science => 0.085,
        }
    }
}

#[derive(Deserialize, Debug, Clone, PartialEq)]
pub struct CommonResource {
    pub kind: CommonKind,
    pub amount: u32,
    pub owner_id: Option<Id>,
    pub owner_race: PlayerRace,
}

// rare resources

#[allow(clippy::enum_variant_names)]
#[derive(Deserialize, Debug, Clone, Copy, PartialEq, Eq)]
pub enum RareKind {
    ManaScroll,   // + to mana
    HealScroll,   // heals all units
    AttackScroll, // + to all basic unit stats
    RevealScroll, // reveals terrain
}

impl RareKind {
    pub const ALL: [RareKind; 4] = [
        RareKind::ManaScroll,
        RareKind::HealScroll,
        RareKind::AttackScroll,
        RareKind::RevealScroll,
    ];

    /// smaller - rarer
    pub fn weight(self) -> u32 {
        match self {
            RareKind::ManaScroll => 4,
            RareKind::HealScroll => 3,
            RareKind::RevealScroll => 3,
            RareKind::AttackScroll => 2,
        }
    }

    pub fn base_power(self) -> u32 {
        match self {
            RareKind::ManaScroll => 20,
            RareKind::HealScroll => 30,
            RareKind::AttackScroll => 1,
            RareKind::RevealScroll => 8,
        }
    }
}

#[derive(Deserialize, Debug, Clone, PartialEq)]
pub struct RareResource {
    pub kind: RareKind,
    pub owner_race: PlayerRace,
    pub power: u32,
}
