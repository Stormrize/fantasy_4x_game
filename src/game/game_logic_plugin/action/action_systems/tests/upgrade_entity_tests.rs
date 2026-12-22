use bevy::prelude::*;

use crate::world::components::TileLayer;
use crate::world::events::action_messages::Action;
use crate::world::game_resources::data::building::{BuildingLevel, BuildingType, HOUSE};
use crate::world::game_resources::data::unit::{UnitLevel, UnitType};

use super::support::*;

fn pos(x: i32, y: i32) -> IVec2 {
    IVec2::new(x, y)
}

fn upgrade(entity_pos: IVec2, layer: TileLayer) -> Action {
    Action::Upgrade { entity_pos, layer }
}

#[test]
fn upgrades_own_building_and_pays_cost() {
    let mut world = TestWorld::new(6);
    let building = world.spawn_building(
        pos(2, 2),
        PLAYER_ID,
        human_race(),
        BuildingType::House,
        BuildingLevel::Standard,
    );
    let cost = HOUSE.stats(BuildingLevel::Standard).upgrade_cost();
    let gold_before = world.player(PLAYER_ID).gold;

    world.run_action(upgrade(pos(2, 2), TileLayer::Building));

    assert_eq!(
        world.world.get::<BuildingLevel>(building),
        Some(&BuildingLevel::Advanced)
    );
    assert_eq!(world.player(PLAYER_ID).gold, gold_before - cost);
}

#[test]
fn building_at_max_level_cannot_upgrade() {
    let mut world = TestWorld::new(6);
    let building = world.spawn_building(
        pos(2, 2),
        PLAYER_ID,
        human_race(),
        BuildingType::House,
        BuildingLevel::Complex,
    );
    let gold_before = world.player(PLAYER_ID).gold;

    world.run_action(upgrade(pos(2, 2), TileLayer::Building));

    assert_eq!(
        world.world.get::<BuildingLevel>(building),
        Some(&BuildingLevel::Complex)
    );
    assert_eq!(world.player(PLAYER_ID).gold, gold_before);
}

#[test]
fn path_building_cannot_upgrade() {
    let mut world = TestWorld::new(6);
    let building = world.spawn_building(
        pos(2, 2),
        PLAYER_ID,
        human_race(),
        BuildingType::Road,
        BuildingLevel::Standard,
    );
    let gold_before = world.player(PLAYER_ID).gold;

    world.run_action(upgrade(pos(2, 2), TileLayer::Building));

    assert_eq!(
        world.world.get::<BuildingLevel>(building),
        Some(&BuildingLevel::Standard)
    );
    assert_eq!(world.player(PLAYER_ID).gold, gold_before);
}

#[test]
fn cannot_upgrade_foreign_or_unaffordable_building() {
    let mut world = TestWorld::new(6);
    let foreign = world.spawn_building(
        pos(2, 2),
        ENEMY_ID,
        enemy_race(),
        BuildingType::House,
        BuildingLevel::Standard,
    );
    let own = world.spawn_building(
        pos(3, 3),
        PLAYER_ID,
        human_race(),
        BuildingType::House,
        BuildingLevel::Standard,
    );
    world.with_player_mut(PLAYER_ID, |p| p.gold = 0);

    world.run_action(upgrade(pos(2, 2), TileLayer::Building));
    world.run_action(upgrade(pos(3, 3), TileLayer::Building));

    assert_eq!(
        world.world.get::<BuildingLevel>(foreign),
        Some(&BuildingLevel::Standard)
    );
    assert_eq!(
        world.world.get::<BuildingLevel>(own),
        Some(&BuildingLevel::Standard)
    );
}

#[test]
fn upgrades_own_combat_unit() {
    let mut world = TestWorld::new(6);
    let unit = world.spawn_combat_unit(pos(2, 2), PLAYER_ID, human_race(), UnitType::DamageDealer);
    let gold_before = world.player(PLAYER_ID).gold;

    world.run_action(upgrade(pos(2, 2), TileLayer::Unit));

    assert!(matches!(
        world.world.get::<UnitLevel>(unit),
        Some(UnitLevel::Master)
    ));
    assert_eq!(world.player(PLAYER_ID).gold, gold_before - 10);
}

#[test]
fn combat_unit_at_max_level_or_unaffordable_cannot_upgrade() {
    let mut world = TestWorld::new(6);
    let data = TestWorld::combat_unit_data(UnitType::DamageDealer, fresh_abilities());
    let maxed =
        world.spawn_combat_unit_data(pos(2, 2), PLAYER_ID, human_race(), UnitLevel::Holy, data);
    let data = TestWorld::combat_unit_data(UnitType::Support, fresh_abilities());
    let poor = world.spawn_combat_unit_data(
        pos(3, 3),
        PLAYER_ID,
        human_race(),
        UnitLevel::Beginner,
        data,
    );
    world.with_player_mut(PLAYER_ID, |p| p.gold = 0);

    world.run_action(upgrade(pos(2, 2), TileLayer::Unit));
    world.run_action(upgrade(pos(3, 3), TileLayer::Unit));

    assert!(matches!(
        world.world.get::<UnitLevel>(maxed),
        Some(UnitLevel::Holy)
    ));
    assert!(matches!(
        world.world.get::<UnitLevel>(poor),
        Some(UnitLevel::Beginner)
    ));
}

#[test]
fn upgrade_ignores_helpers_other_layers_and_invalid_positions() {
    let mut world = TestWorld::new(6);
    let helper = world.spawn_helper(pos(2, 2), PLAYER_ID, human_race(), 3);
    let gold_before = world.player(PLAYER_ID).gold;

    world.run_action(upgrade(pos(2, 2), TileLayer::Unit));
    world.run_action(upgrade(pos(2, 2), TileLayer::Terrain));
    world.run_action(upgrade(pos(10, 10), TileLayer::Unit));

    assert!(world.alive(helper));
    assert_eq!(world.player(PLAYER_ID).gold, gold_before);
}
