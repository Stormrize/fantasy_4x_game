use bevy::math::IVec2;

use crate::world::components::Id;
use crate::world::game_resources::data::biome::BiomeType;
use crate::world::game_resources::data::building::{BuildingPlacement, BuildingType};
use crate::world::game_resources::resource_map::ResourceMap;
use crate::world::grid::tile;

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

/// Whether a helper on `pos` can pick up the resource there: it needs a charge
/// left, and the resource can only be taken by the player that owns it.
pub fn can_helper_gather(resources: &ResourceMap, pos: IVec2, player_id: Id, charges: u8) -> bool {
    if charges == 0 {
        return false;
    }
    let Some((x, y)) = tile(pos, resources.size) else {
        return false;
    };
    resources
        .get(x, y)
        .is_some_and(|resource| resource.owner_id == Some(player_id))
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
    fn helper_gather_depends_on_charges_and_ownership() {
        use crate::world::components::PlayerRace;
        use crate::world::game_resources::data::resource::{CommonKind, CommonResource};

        let mut resources = ResourceMap {
            map: vec![None; 4],
            size: 2,
        };
        resources.set(
            0,
            0,
            Some(CommonResource {
                kind: CommonKind::Gold,
                amount: 5,
                owner_id: Some(Id(1)),
                owner_race: PlayerRace::new("fire_mages".into()),
            }),
        );

        assert!(can_helper_gather(&resources, IVec2::new(0, 0), Id(1), 1));
        assert!(!can_helper_gather(&resources, IVec2::new(0, 0), Id(0), 1));
        assert!(!can_helper_gather(&resources, IVec2::new(0, 0), Id(1), 0));
        assert!(!can_helper_gather(&resources, IVec2::new(0, 1), Id(99), 1));
        assert!(!can_helper_gather(&resources, IVec2::new(1, 0), Id(1), 1));
        assert!(!can_helper_gather(&resources, IVec2::new(5, 5), Id(1), 1));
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
