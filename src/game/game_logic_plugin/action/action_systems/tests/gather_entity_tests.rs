use bevy::prelude::*;

use crate::world::events::action_messages::Action;
use crate::world::game_resources::data::resource::{CommonKind, RareKind};
use crate::world::game_resources::data::unit::HelperBasicStats;

use super::support::*;

fn pos(x: i32, y: i32) -> IVec2 {
    IVec2::new(x, y)
}

fn gather(pos: IVec2) -> Action {
    Action::Gather { resource_pos: pos }
}

#[test]
fn helper_gathers_own_common_resource() {
    let mut world = TestWorld::new(6);
    let helper = world.spawn_helper(pos(2, 2), PLAYER_ID, human_race(), 3);
    world.put_common_resource(
        pos(2, 2),
        CommonKind::Gold,
        7,
        Some(PLAYER_ID),
        human_race(),
    );
    let gold_before = world.player(PLAYER_ID).gold;

    world.run_action(gather(pos(2, 2)));

    assert_eq!(world.player(PLAYER_ID).gold, gold_before + 7);
    assert_eq!(world.resource_map().get(2, 2), None);
    assert_eq!(
        world
            .world
            .get::<HelperBasicStats>(helper)
            .map(|s| s.build_gather_points),
        Some(2)
    );
    assert!(world.alive(helper));
}

#[test]
fn gathers_food_and_science_into_matching_pools() {
    let mut world = TestWorld::new(6);
    world.spawn_helper(pos(1, 1), PLAYER_ID, human_race(), 3);
    world.spawn_helper(pos(2, 2), PLAYER_ID, human_race(), 3);
    world.put_common_resource(
        pos(1, 1),
        CommonKind::Food,
        5,
        Some(PLAYER_ID),
        human_race(),
    );
    world.put_common_resource(
        pos(2, 2),
        CommonKind::Science,
        3,
        Some(PLAYER_ID),
        human_race(),
    );
    let food_before = world.player(PLAYER_ID).food;
    let science_before = world.player(PLAYER_ID).science;

    world.run_action(gather(pos(1, 1)));
    world.run_action(gather(pos(2, 2)));

    assert_eq!(world.player(PLAYER_ID).food, food_before + 5);
    assert_eq!(world.player(PLAYER_ID).science, science_before + 3);
}

#[test]
fn common_resource_requires_ownership() {
    let mut world = TestWorld::new(6);
    let helper = world.spawn_helper(pos(2, 2), PLAYER_ID, human_race(), 3);
    world.put_common_resource(
        pos(2, 2),
        CommonKind::Gold,
        50,
        Some(ENEMY_ID),
        enemy_race(),
    );
    let gold_before = world.player(PLAYER_ID).gold;

    world.run_action(gather(pos(2, 2)));

    assert_eq!(world.player(PLAYER_ID).gold, gold_before);
    assert!(world.resource_map().get(2, 2).is_some());
    assert_eq!(
        world
            .world
            .get::<HelperBasicStats>(helper)
            .map(|s| s.build_gather_points),
        Some(3)
    );
}

#[test]
fn combat_unit_cannot_gather() {
    let mut world = TestWorld::new(6);
    world.spawn_combat_unit(
        pos(2, 2),
        PLAYER_ID,
        human_race(),
        crate::world::game_resources::data::unit::UnitType::DamageDealer,
    );
    world.put_common_resource(
        pos(2, 2),
        CommonKind::Gold,
        50,
        Some(PLAYER_ID),
        human_race(),
    );
    let gold_before = world.player(PLAYER_ID).gold;

    world.run_action(gather(pos(2, 2)));

    assert_eq!(world.player(PLAYER_ID).gold, gold_before);
    assert!(world.resource_map().get(2, 2).is_some());
}

#[test]
fn foreign_helper_cannot_gather() {
    let mut world = TestWorld::new(6);
    world.spawn_helper(pos(2, 2), ENEMY_ID, enemy_race(), 3);
    world.put_common_resource(
        pos(2, 2),
        CommonKind::Gold,
        50,
        Some(ENEMY_ID),
        enemy_race(),
    );
    let evil_gold_before = world.player(ENEMY_ID).gold;

    world.run_action(gather(pos(2, 2)));

    assert_eq!(world.player(ENEMY_ID).gold, evil_gold_before);
    assert!(world.resource_map().get(2, 2).is_some());
}

#[test]
fn last_charge_despawns_gatherer() {
    let mut world = TestWorld::new(6);
    let helper = world.spawn_helper(pos(2, 2), PLAYER_ID, human_race(), 1);
    world.put_common_resource(
        pos(2, 2),
        CommonKind::Gold,
        4,
        Some(PLAYER_ID),
        human_race(),
    );

    world.run_action(gather(pos(2, 2)));

    assert_eq!(world.units_map().get(2, 2), None);
    assert!(!world.alive(helper));
    assert_eq!(world.resource_map().get(2, 2), None);
}

#[test]
fn rare_resource_goes_to_inventory_and_spends_one_charge() {
    let mut world = TestWorld::new(6);
    let helper = world.spawn_helper(pos(2, 2), PLAYER_ID, human_race(), 3);
    world.put_rare_resource(pos(2, 2), RareKind::ManaScroll, 20, human_race());

    world.run_action(gather(pos(2, 2)));

    assert_eq!(world.player(PLAYER_ID).inventory.len(), 1);
    assert_eq!(
        world.player(PLAYER_ID).inventory[0].kind,
        RareKind::ManaScroll
    );
    assert_eq!(world.resource_map().get(2, 2), None);
    assert_eq!(
        world
            .world
            .get::<HelperBasicStats>(helper)
            .map(|s| s.build_gather_points),
        Some(2)
    );
    assert!(world.alive(helper));
}

#[test]
fn exhausted_helper_cannot_gather_or_underflow() {
    let mut world = TestWorld::new(6);
    let helper = world.spawn_helper(pos(2, 2), PLAYER_ID, human_race(), 0);
    world.put_common_resource(
        pos(2, 2),
        CommonKind::Gold,
        10,
        Some(PLAYER_ID),
        human_race(),
    );
    let gold_before = world.player(PLAYER_ID).gold;

    world.run_action(gather(pos(2, 2)));

    assert_eq!(world.player(PLAYER_ID).gold, gold_before);
    assert!(world.resource_map().get(2, 2).is_some());
    assert_eq!(
        world
            .world
            .get::<HelperBasicStats>(helper)
            .map(|s| s.build_gather_points),
        Some(0)
    );
    assert!(world.alive(helper));
}

#[test]
fn gather_without_resource_or_helper_is_noop() {
    let mut world = TestWorld::new(6);
    world.spawn_helper(pos(2, 2), PLAYER_ID, human_race(), 3);
    let gold_before = world.player(PLAYER_ID).gold;

    world.run_action(gather(pos(2, 2)));
    world.run_action(gather(pos(5, 5)));
    world.run_action(gather(pos(-1, 0)));

    assert_eq!(world.player(PLAYER_ID).gold, gold_before);
    assert!(world.units_map().is_some(2, 2));
}
