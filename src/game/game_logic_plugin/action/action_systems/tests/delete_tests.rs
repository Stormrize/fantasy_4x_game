use bevy::prelude::*;

use crate::world::components::TileLayer;
use crate::world::events::action_messages::Action;
use crate::world::game_resources::data::building::{BuildingLevel, BuildingType};

use super::support::*;

fn pos(x: i32, y: i32) -> IVec2 {
    IVec2::new(x, y)
}

fn delete(pos: IVec2, layer: TileLayer) -> Action {
    Action::Delete {
        entity_pos: pos,
        layer,
    }
}

#[test]
fn deletes_own_non_capital_building() {
    let mut world = TestWorld::new(5);
    let building = world.spawn_building(
        pos(2, 2),
        PLAYER_ID,
        human_race(),
        BuildingType::House,
        BuildingLevel::Standard,
    );

    world.run_action(delete(pos(2, 2), TileLayer::Building));

    assert_eq!(world.buildings_map().get(2, 2), None);
    assert!(!world.alive(building));
}

#[test]
fn never_deletes_capital() {
    let mut world = TestWorld::new(5);
    let building = world.spawn_building(
        pos(2, 2),
        PLAYER_ID,
        human_race(),
        BuildingType::Capital,
        BuildingLevel::Standard,
    );

    world.run_action(delete(pos(2, 2), TileLayer::Building));

    assert_eq!(world.buildings_map().get(2, 2), Some(building));
    assert!(world.alive(building));
}

#[test]
fn cannot_delete_foreign_building() {
    let mut world = TestWorld::new(5);
    let building = world.spawn_building(
        pos(2, 2),
        ENEMY_ID,
        enemy_race(),
        BuildingType::House,
        BuildingLevel::Standard,
    );

    world.run_action(delete(pos(2, 2), TileLayer::Building));

    assert_eq!(world.buildings_map().get(2, 2), Some(building));
    assert!(world.alive(building));
}

#[test]
fn deletes_own_unit() {
    let mut world = TestWorld::new(5);
    let unit = world.spawn_helper(pos(2, 2), PLAYER_ID, human_race(), 3);

    world.run_action(delete(pos(2, 2), TileLayer::Unit));

    assert_eq!(world.units_map().get(2, 2), None);
    assert!(!world.alive(unit));
}

#[test]
fn cannot_delete_foreign_unit() {
    let mut world = TestWorld::new(5);
    let unit = world.spawn_helper(pos(2, 2), ENEMY_ID, enemy_race(), 3);

    world.run_action(delete(pos(2, 2), TileLayer::Unit));

    assert_eq!(world.units_map().get(2, 2), Some(unit));
    assert!(world.alive(unit));
}

#[test]
fn ignores_other_layers_and_empty_tiles() {
    let mut world = TestWorld::new(5);
    let unit = world.spawn_helper(pos(2, 2), PLAYER_ID, human_race(), 3);
    let building = world.spawn_building(
        pos(3, 3),
        PLAYER_ID,
        human_race(),
        BuildingType::House,
        BuildingLevel::Standard,
    );

    world.run_action(delete(pos(2, 2), TileLayer::Terrain));
    world.run_action(delete(pos(2, 2), TileLayer::Resource));
    world.run_action(delete(pos(0, 0), TileLayer::Unit));
    world.run_action(delete(pos(-1, 0), TileLayer::Unit));

    assert_eq!(world.units_map().get(2, 2), Some(unit));
    assert_eq!(world.buildings_map().get(3, 3), Some(building));
    assert!(world.alive(unit));
    assert!(world.alive(building));
}
