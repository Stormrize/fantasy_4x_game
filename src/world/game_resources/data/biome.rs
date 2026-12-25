use crate::world::components::{Id, PlayerRace};
use serde::Deserialize;

#[derive(Deserialize, Debug, Default, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum BiomeType {
    SmallBiome,
    MediumBiome,
    LargeBiome,
    #[default]
    // never use in logic, used only for initial generation
    Ground,
}

#[derive(Deserialize, Debug, Default, Clone)]
pub struct Biome {
    pub biome_type: BiomeType,
    pub id: Id,
    pub owner_race: PlayerRace,
}

impl Biome {
    pub fn id_inside(&self) -> Id {
        self.id
    }

    pub fn owner_race(&self) -> &PlayerRace {
        &self.owner_race
    }
}

impl BiomeType {
    /// Terrain entries shown to the player: the three biome sizes plus `None`
    /// for void.
    pub const TERRAIN_ENTRIES: [Option<BiomeType>; 4] = [
        Some(BiomeType::SmallBiome),
        Some(BiomeType::MediumBiome),
        Some(BiomeType::LargeBiome),
        None,
    ];

    pub fn index(&self) -> usize {
        use BiomeType::*;
        match self {
            SmallBiome => 0,
            MediumBiome => 1,
            LargeBiome => 2,
            Ground => unreachable!(),
        }
    }

    /// Terrain entry a world biome is shown as. `Ground` is void (`None`).
    pub fn terrain_entry(self) -> Option<BiomeType> {
        match self {
            BiomeType::Ground => None,
            biome => Some(biome),
        }
    }
}
