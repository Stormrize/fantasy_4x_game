use crate::world::game_resources::data::biome::BiomeType;
use crate::world::game_resources::data::building::{BuildingPlacement, BuildingType};

/// Whether `building_type` can be placed on a biome of `biome` type.
pub fn biome_matches(building_type: BuildingType, biome: BiomeType) -> bool {
    match building_type.placement() {
        BuildingPlacement::SmallBiome => biome == BiomeType::SmallBiome,
        BuildingPlacement::MediumBiome => biome == BiomeType::MediumBiome,
        BuildingPlacement::LargeBiome => biome == BiomeType::LargeBiome,
        BuildingPlacement::AnyOwnedBiome => matches!(
            biome,
            BiomeType::SmallBiome | BiomeType::MediumBiome | BiomeType::LargeBiome
        ),
        BuildingPlacement::Void => matches!(
            biome,
            BiomeType::SmallBiome | BiomeType::MediumBiome | BiomeType::LargeBiome
        ),
        BuildingPlacement::ExistingOwnBuilding => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fixed_size_buildings_need_the_matching_biome() {
        assert!(biome_matches(BuildingType::House, BiomeType::SmallBiome));
        assert!(!biome_matches(BuildingType::House, BiomeType::MediumBiome));
        assert!(biome_matches(
            BuildingType::MediumBuilding,
            BiomeType::MediumBiome
        ));
        assert!(biome_matches(
            BuildingType::LargeBuilding,
            BiomeType::LargeBiome
        ));
    }

    #[test]
    fn any_owned_biome_buildings_need_non_ground_terrain() {
        for biome in [
            BiomeType::SmallBiome,
            BiomeType::MediumBiome,
            BiomeType::LargeBiome,
        ] {
            assert!(biome_matches(BuildingType::Watchtower, biome));
        }
        assert!(!biome_matches(BuildingType::Watchtower, BiomeType::Ground));
    }

    #[test]
    fn existing_building_placement_never_matches_a_biome() {
        for biome in [
            BiomeType::SmallBiome,
            BiomeType::MediumBiome,
            BiomeType::LargeBiome,
            BiomeType::Ground,
        ] {
            assert!(!biome_matches(BuildingType::Fortification, biome));
        }
    }
}
