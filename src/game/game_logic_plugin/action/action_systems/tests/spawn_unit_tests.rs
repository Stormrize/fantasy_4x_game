use bevy::prelude::*;

use crate::world::events::action_messages::Action;
use crate::world::game_resources::data::building::{BuildingLevel, BuildingType};
use crate::world::game_resources::data::unit::{LevelAbilities, UnitLevel, UnitType};

use super::support::*;

fn pos(x: i32, y: i32) -> IVec2 {
    IVec2::new(x, y)
}

fn spawn_unit(city_pos: IVec2, unit_type: UnitType) -> Action {
    Action::SpawnUnit {
        city_pos,
        unit_type,
    }
}

fn adjacent_unit(world: &TestWorld, city: IVec2) -> Option<(IVec2, Entity)> {
    for (r, c) in crate::world::hex::neighbors(city.x as usize, city.y as usize, world.size) {
        if let Some(entity) = world.units_map().get(r, c) {
            return Some((pos(r as i32, c as i32), entity));
        }
    }
    None
}

#[test]
fn capital_hires_helper_on_free_adjacent_tile() {
    let mut world = TestWorld::new(7);
    let city = pos(3, 3);
    world.spawn_building(
        city,
        PLAYER_ID,
        human_race(),
        BuildingType::Capital,
        BuildingLevel::Standard,
    );
    let gold_before = world.player(PLAYER_ID).gold;

    world.run_action(spawn_unit(city, UnitType::Helper));

    let (_, entity) = adjacent_unit(&world, city).expect("helper should spawn adjacent");
    assert_eq!(world.world.get::<UnitType>(entity), Some(&UnitType::Helper));
    assert_eq!(
        world.player(PLAYER_ID).gold,
        gold_before - crate::world::game_resources::data::unit::HELPER.unit_cost.0
    );
}

#[test]
fn capital_hires_combat_unit_at_building_level() {
    for (building_level, expected_level, expected_cost) in [
        (BuildingLevel::Standard, UnitLevel::Beginner, 10),
        (BuildingLevel::Advanced, UnitLevel::Master, 20),
        (BuildingLevel::Complex, UnitLevel::Holy, 40),
    ] {
        let mut world = TestWorld::new(7);
        let city = pos(3, 3);
        world.spawn_building(
            city,
            PLAYER_ID,
            human_race(),
            BuildingType::Capital,
            building_level,
        );
        let gold_before = world.player(PLAYER_ID).gold;

        world.run_action(spawn_unit(city, UnitType::DamageDealer));

        let (_, entity) = adjacent_unit(&world, city).expect("combat unit should spawn");
        assert_eq!(
            world.world.get::<UnitType>(entity),
            Some(&UnitType::DamageDealer)
        );
        assert_eq!(
            world.world.get::<UnitLevel>(entity).copied(),
            Some(expected_level),
            "unit level should match capital level"
        );
        assert_eq!(world.player(PLAYER_ID).gold, gold_before - expected_cost);
    }
}

#[test]
fn rally_point_hires_combat_unit_at_building_level() {
    for (building_level, expected_level, expected_cost) in [
        (BuildingLevel::Standard, UnitLevel::Beginner, 10),
        (BuildingLevel::Advanced, UnitLevel::Master, 20),
        (BuildingLevel::Complex, UnitLevel::Holy, 40),
    ] {
        let mut world = TestWorld::new(7);
        let city = pos(3, 3);
        world.spawn_building(
            city,
            PLAYER_ID,
            human_race(),
            BuildingType::RallyPoint,
            building_level,
        );
        let gold_before = world.player(PLAYER_ID).gold;

        world.run_action(spawn_unit(city, UnitType::DamageDealer));

        let (_, entity) = adjacent_unit(&world, city).expect("combat unit should spawn");
        assert_eq!(
            world.world.get::<UnitType>(entity),
            Some(&UnitType::DamageDealer)
        );
        let actual_level = world
            .world
            .get::<UnitLevel>(entity)
            .copied()
            .expect("combat unit has a level");
        let same_level = matches!(
            (actual_level, expected_level),
            (UnitLevel::Beginner, UnitLevel::Beginner)
                | (UnitLevel::Master, UnitLevel::Master)
                | (UnitLevel::Holy, UnitLevel::Holy)
        );
        assert!(same_level, "unit level should match building level");
        let abilities = world
            .world
            .get::<LevelAbilities>(entity)
            .expect("combat unit has abilities");
        assert!(
            abilities
                .0
                .iter()
                .all(|ability| ability.cool_down_turns == 0)
        );
        assert_eq!(world.player(PLAYER_ID).gold, gold_before - expected_cost);
    }
}

#[test]
fn forge_discounts_hire_cost() {
    let mut world = TestWorld::new(7);
    let city = pos(3, 3);
    world.spawn_building(
        city,
        PLAYER_ID,
        human_race(),
        BuildingType::Capital,
        BuildingLevel::Standard,
    );
    world.spawn_building(
        pos(1, 1),
        PLAYER_ID,
        human_race(),
        BuildingType::Forge,
        BuildingLevel::Standard,
    );
    let gold_before = world.player(PLAYER_ID).gold;

    world.run_action(spawn_unit(city, UnitType::Helper));

    assert!(adjacent_unit(&world, city).is_some());
    // Forge Standard grants 10% discount; helper costs 10.
    assert_eq!(world.player(PLAYER_ID).gold, gold_before - 9);
}

#[test]
fn spawn_requires_free_land_adjacent_to_city() {
    let mut world = TestWorld::new(7);
    let city = pos(3, 3);
    world.spawn_building(
        city,
        PLAYER_ID,
        human_race(),
        BuildingType::Capital,
        BuildingLevel::Standard,
    );
    for (r, c) in crate::world::hex::neighbors(3, 3, 7) {
        world.set_biome(pos(r as i32, c as i32), None);
    }
    let gold_before = world.player(PLAYER_ID).gold;

    world.run_action(spawn_unit(city, UnitType::Helper));

    assert!(adjacent_unit(&world, city).is_none());
    assert_eq!(world.player(PLAYER_ID).gold, gold_before);
}

#[test]
fn foreign_city_cannot_spawn_for_current_player() {
    let mut world = TestWorld::new(7);
    let city = pos(3, 3);
    world.spawn_building(
        city,
        ENEMY_ID,
        enemy_race(),
        BuildingType::Capital,
        BuildingLevel::Standard,
    );
    let gold_before = world.player(ENEMY_ID).gold;

    world.run_action(spawn_unit(city, UnitType::Helper));

    assert!(adjacent_unit(&world, city).is_none());
    assert_eq!(world.player(ENEMY_ID).gold, gold_before);
}

#[test]
fn spawn_fails_without_city_gold_or_valid_position() {
    let mut world = TestWorld::new(7);
    let city = pos(3, 3);
    world.spawn_building(
        city,
        PLAYER_ID,
        human_race(),
        BuildingType::Capital,
        BuildingLevel::Standard,
    );
    world.with_player_mut(PLAYER_ID, |p| p.gold = 0);

    world.run_action(spawn_unit(city, UnitType::Helper));
    assert!(adjacent_unit(&world, city).is_none());

    world.run_action(spawn_unit(pos(0, 0), UnitType::Helper));
    world.run_action(spawn_unit(pos(-1, 0), UnitType::Helper));
    world.run_action(spawn_unit(pos(20, 20), UnitType::Helper));
    assert_eq!(world.player(PLAYER_ID).gold, 0);
}
