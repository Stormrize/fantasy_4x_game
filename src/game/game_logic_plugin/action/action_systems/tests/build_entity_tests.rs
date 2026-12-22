use bevy::prelude::*;

use crate::world::events::action_messages::Action;
use crate::world::game_resources::data::biome::BiomeType;
use crate::world::game_resources::data::building::{BuildingLevel, BuildingType, Fortified, HOUSE};
use crate::world::game_resources::data::unit::HelperBasicStats;

use super::support::*;

fn pos(x: i32, y: i32) -> IVec2 {
    IVec2::new(x, y)
}

fn build(builder_pos: IVec2, building_pos: IVec2, building_type: BuildingType) -> Action {
    Action::Build {
        builder_pos,
        building_pos,
        building_type,
    }
}

#[test]
fn builds_house_on_own_small_biome() {
    let mut world = TestWorld::new(6);
    let helper = world.spawn_helper(pos(2, 2), PLAYER_ID, human_race(), 2);
    let gold_before = world.player(PLAYER_ID).gold;

    world.run_action(build(pos(2, 2), pos(2, 2), BuildingType::House));

    let building = world
        .buildings_map()
        .get(2, 2)
        .expect("house should be placed");
    assert_eq!(
        world.world.get::<BuildingType>(building),
        Some(&BuildingType::House)
    );
    assert_eq!(
        world.player(PLAYER_ID).gold,
        gold_before - HOUSE.build_cost()
    );
    assert_eq!(
        world
            .world
            .get::<HelperBasicStats>(helper)
            .map(|s| s.build_gather_points),
        Some(1)
    );
    assert!(world.alive(helper));
}

#[test]
fn house_cannot_be_built_on_wrong_biome_size() {
    let mut world = TestWorld::new(6);
    let helper = world.spawn_helper(pos(2, 2), PLAYER_ID, human_race(), 2);
    world.set_biome(
        pos(2, 2),
        Some(biome(BiomeType::MediumBiome, PLAYER_ID, human_race())),
    );
    let gold_before = world.player(PLAYER_ID).gold;

    world.run_action(build(pos(2, 2), pos(2, 2), BuildingType::House));

    assert_eq!(world.buildings_map().get(2, 2), None);
    assert_eq!(world.player(PLAYER_ID).gold, gold_before);
    assert_eq!(
        world
            .world
            .get::<HelperBasicStats>(helper)
            .map(|s| s.build_gather_points),
        Some(2)
    );
}

#[test]
fn cannot_build_on_foreign_biome() {
    let mut world = TestWorld::new(6);
    world.spawn_helper(pos(2, 2), PLAYER_ID, human_race(), 2);
    world.set_biome(pos(2, 2), Some(land_biome(ENEMY_ID, enemy_race())));
    let gold_before = world.player(PLAYER_ID).gold;

    world.run_action(build(pos(2, 2), pos(2, 2), BuildingType::House));

    assert_eq!(world.buildings_map().get(2, 2), None);
    assert_eq!(world.player(PLAYER_ID).gold, gold_before);
}

#[test]
fn cannot_build_on_occupied_tile() {
    let mut world = TestWorld::new(6);
    world.spawn_helper(pos(2, 2), PLAYER_ID, human_race(), 2);
    world.spawn_building(
        pos(2, 2),
        PLAYER_ID,
        human_race(),
        BuildingType::House,
        BuildingLevel::Standard,
    );
    let gold_before = world.player(PLAYER_ID).gold;

    world.run_action(build(pos(2, 2), pos(2, 2), BuildingType::MediumBuilding));

    assert_eq!(
        world
            .world
            .get::<BuildingType>(world.buildings_map().get(2, 2).unwrap()),
        Some(&BuildingType::House)
    );
    assert_eq!(world.player(PLAYER_ID).gold, gold_before);
}

#[test]
fn cannot_build_without_enough_gold() {
    let mut world = TestWorld::new(6);
    let helper = world.spawn_helper(pos(2, 2), PLAYER_ID, human_race(), 2);
    world.with_player_mut(PLAYER_ID, |p| p.gold = 0);

    world.run_action(build(pos(2, 2), pos(2, 2), BuildingType::House));

    assert_eq!(world.buildings_map().get(2, 2), None);
    assert_eq!(
        world
            .world
            .get::<HelperBasicStats>(helper)
            .map(|s| s.build_gather_points),
        Some(2)
    );
}

#[test]
fn cannot_build_without_charges_or_correct_owner() {
    let mut world = TestWorld::new(6);
    let exhausted = world.spawn_helper(pos(2, 2), PLAYER_ID, human_race(), 0);
    world.run_action(build(pos(2, 2), pos(2, 2), BuildingType::House));
    assert_eq!(world.buildings_map().get(2, 2), None);
    assert!(world.alive(exhausted));

    let foreign = world.spawn_helper(pos(3, 3), ENEMY_ID, enemy_race(), 2);
    world.run_action(build(pos(3, 3), pos(3, 3), BuildingType::House));
    assert_eq!(world.buildings_map().get(3, 3), None);
    assert!(world.alive(foreign));
}

#[test]
fn last_charge_despawns_builder() {
    let mut world = TestWorld::new(6);
    let helper = world.spawn_helper(pos(2, 2), PLAYER_ID, human_race(), 1);

    world.run_action(build(pos(2, 2), pos(2, 2), BuildingType::House));

    assert!(world.buildings_map().get(2, 2).is_some());
    assert_eq!(world.units_map().get(2, 2), None);
    assert!(!world.alive(helper));
}

#[test]
fn bridge_is_built_on_adjacent_void_touching_own_land() {
    let mut world = TestWorld::new(6);
    world.set_biome(pos(2, 2), None);
    let helper = world.spawn_helper(pos(1, 2), PLAYER_ID, human_race(), 2);
    let gold_before = world.player(PLAYER_ID).gold;

    world.run_action(build(pos(1, 2), pos(2, 2), BuildingType::Bridge));

    let bridge = world
        .buildings_map()
        .get(2, 2)
        .expect("bridge should be placed on void");
    assert_eq!(
        world.world.get::<BuildingType>(bridge),
        Some(&BuildingType::Bridge)
    );
    assert_eq!(
        world.player(PLAYER_ID).gold,
        gold_before - crate::world::game_resources::data::building::BRIDGE.build_cost()
    );
    assert_eq!(
        world
            .world
            .get::<HelperBasicStats>(helper)
            .map(|s| s.build_gather_points),
        Some(1)
    );
}

#[test]
fn bridge_rejects_far_void() {
    let mut world = TestWorld::new(7);
    world.set_biome(pos(4, 4), None);
    world.spawn_helper(pos(1, 2), PLAYER_ID, human_race(), 2);
    let gold_before = world.player(PLAYER_ID).gold;

    world.run_action(build(pos(1, 2), pos(4, 4), BuildingType::Bridge));

    assert_eq!(world.buildings_map().get(4, 4), None);
    assert_eq!(world.player(PLAYER_ID).gold, gold_before);
}

#[test]
fn bridge_rejects_void_without_own_shore() {
    let mut world = TestWorld::new(7);
    world.set_biome(pos(2, 2), None);
    let mut builder_pos = None;
    for (r, c) in crate::world::hex::neighbors(2, 2, 7) {
        let p = pos(r as i32, c as i32);
        world.set_biome(p, None);
        builder_pos.get_or_insert(p);
    }
    let builder_pos = builder_pos.expect("tile should have a neighbor");
    world.spawn_helper(builder_pos, PLAYER_ID, human_race(), 2);
    let gold_before = world.player(PLAYER_ID).gold;

    world.run_action(build(builder_pos, pos(2, 2), BuildingType::Bridge));

    assert_eq!(world.buildings_map().get(2, 2), None);
    assert_eq!(world.player(PLAYER_ID).gold, gold_before);
}

#[test]
fn fortification_strengthens_own_building_once() {
    let mut world = TestWorld::new(6);
    let building = world.spawn_building(
        pos(2, 2),
        PLAYER_ID,
        human_race(),
        BuildingType::House,
        BuildingLevel::Standard,
    );
    let helper = world.spawn_helper(pos(2, 2), PLAYER_ID, human_race(), 2);
    let gold_before = world.player(PLAYER_ID).gold;

    world.run_action(build(pos(2, 2), pos(2, 2), BuildingType::Fortification));

    let fortified = world
        .world
        .get::<Fortified>(building)
        .expect("target should be fortified");
    assert_eq!(fortified.health_bonus, 100);
    assert_eq!(fortified.defense_bonus, 25);
    assert_eq!(
        world.player(PLAYER_ID).gold,
        gold_before - crate::world::game_resources::data::building::FORTIFICATION.build_cost()
    );
    assert_eq!(
        world
            .world
            .get::<HelperBasicStats>(helper)
            .map(|s| s.build_gather_points),
        Some(1)
    );

    // The same building cannot be fortified twice.
    let gold_after_first = world.player(PLAYER_ID).gold;
    world.run_action(build(pos(2, 2), pos(2, 2), BuildingType::Fortification));
    assert_eq!(world.player(PLAYER_ID).gold, gold_after_first);
    assert_eq!(
        world
            .world
            .get::<HelperBasicStats>(helper)
            .map(|s| s.build_gather_points),
        Some(1)
    );
}

#[test]
fn fortification_rejects_foreign_or_missing_building() {
    let mut world = TestWorld::new(6);
    let foreign_building = world.spawn_building(
        pos(2, 2),
        ENEMY_ID,
        enemy_race(),
        BuildingType::House,
        BuildingLevel::Standard,
    );
    let helper = world.spawn_helper(pos(2, 2), PLAYER_ID, human_race(), 2);
    let gold_before = world.player(PLAYER_ID).gold;

    world.run_action(build(pos(2, 2), pos(2, 2), BuildingType::Fortification));
    assert!(world.world.get::<Fortified>(foreign_building).is_none());

    world.spawn_helper(pos(3, 3), PLAYER_ID, human_race(), 2);
    world.run_action(build(pos(3, 3), pos(3, 3), BuildingType::Fortification));
    assert_eq!(world.player(PLAYER_ID).gold, gold_before);
    assert_eq!(
        world
            .world
            .get::<HelperBasicStats>(helper)
            .map(|s| s.build_gather_points),
        Some(2)
    );
}
