use bevy::prelude::*;

use crate::world::events::action_messages::Action;
use crate::world::game_resources::data::building::{BuildingLevel, BuildingType};
use crate::world::game_resources::data::unit::{CurrentHp, MovementPoints, UnitType};

use super::support::*;

fn pos(x: i32, y: i32) -> IVec2 {
    IVec2::new(x, y)
}

fn move_action(from: IVec2, to: IVec2) -> Action {
    Action::Move {
        unit_pos: from,
        target_pos: to,
    }
}

#[test]
fn moves_unit_to_neighbor_and_spends_movement_points() {
    let mut world = TestWorld::new(6);
    let helper = world.spawn_helper(pos(2, 2), PLAYER_ID, human_race(), 3);

    world.run_action(move_action(pos(2, 2), pos(3, 2)));

    assert_eq!(world.units_map().get(2, 2), None);
    assert_eq!(world.units_map().get(3, 2), Some(helper));
    assert_eq!(
        world.world.get::<MovementPoints>(helper).map(|p| p.0),
        Some(1)
    );
}

#[test]
fn moving_unit_reveals_around_new_tile() {
    let mut world = TestWorld::new(6);
    world.clear_fog();
    world.fog_map_mut().get_mut(3, 2).general_visible_player = true;
    world.spawn_helper(pos(2, 2), PLAYER_ID, human_race(), 3);

    world.run_action(move_action(pos(2, 2), pos(3, 2)));

    assert!(world.fog_map().is_full_visible_player(3, 2));
    assert!(world.fog_map().is_general_visible_player(3, 2));
}

#[test]
fn rejects_move_to_occupied_tile() {
    let mut world = TestWorld::new(6);
    let helper = world.spawn_helper(pos(2, 2), PLAYER_ID, human_race(), 3);
    let blocker = world.spawn_helper(pos(3, 2), ENEMY_ID, enemy_race(), 3);

    world.run_action(move_action(pos(2, 2), pos(3, 2)));

    assert_eq!(world.units_map().get(2, 2), Some(helper));
    assert_eq!(world.units_map().get(3, 2), Some(blocker));
    assert_eq!(
        world.world.get::<MovementPoints>(helper).map(|p| p.0),
        Some(2)
    );
}

#[test]
fn rejects_move_of_foreign_unit() {
    let mut world = TestWorld::new(6);
    let enemy = world.spawn_helper(pos(2, 2), ENEMY_ID, enemy_race(), 3);

    world.run_action(move_action(pos(2, 2), pos(3, 2)));

    assert_eq!(world.units_map().get(2, 2), Some(enemy));
    assert_eq!(world.units_map().get(3, 2), None);
}

#[test]
fn rejects_move_into_unexplored_fog() {
    let mut world = TestWorld::new(6);
    let helper = world.spawn_helper(pos(2, 2), PLAYER_ID, human_race(), 3);
    world.fog_map_mut().get_mut(3, 2).general_visible_player = false;

    world.run_action(move_action(pos(2, 2), pos(3, 2)));

    assert_eq!(world.units_map().get(2, 2), Some(helper));
    assert_eq!(world.units_map().get(3, 2), None);
}

#[test]
fn wall_blocks_movement() {
    let mut world = TestWorld::new(6);
    let helper = world.spawn_helper(pos(2, 2), PLAYER_ID, human_race(), 3);
    world.spawn_building(
        pos(3, 2),
        PLAYER_ID,
        human_race(),
        BuildingType::Wall,
        BuildingLevel::Standard,
    );

    world.run_action(move_action(pos(2, 2), pos(3, 2)));

    assert_eq!(world.units_map().get(2, 2), Some(helper));
    assert_eq!(world.units_map().get(3, 2), None);
    assert_eq!(
        world.world.get::<MovementPoints>(helper).map(|p| p.0),
        Some(2)
    );
}

#[test]
fn own_teleport_gate_pair_moves_without_spending_movement_points() {
    let mut world = TestWorld::new(7);
    world.spawn_building(
        pos(1, 1),
        PLAYER_ID,
        human_race(),
        BuildingType::TeleportGate,
        BuildingLevel::Standard,
    );
    world.spawn_building(
        pos(5, 5),
        PLAYER_ID,
        human_race(),
        BuildingType::TeleportGate,
        BuildingLevel::Standard,
    );
    let helper = world.spawn_helper(pos(1, 1), PLAYER_ID, human_race(), 3);

    world.run_action(move_action(pos(1, 1), pos(5, 5)));

    assert_eq!(world.units_map().get(1, 1), None);
    assert_eq!(world.units_map().get(5, 5), Some(helper));
    assert_eq!(
        world.world.get::<MovementPoints>(helper).map(|p| p.0),
        Some(2)
    );
}

#[test]
fn teleport_requires_both_gates() {
    let mut world = TestWorld::new(7);
    world.spawn_building(
        pos(1, 1),
        PLAYER_ID,
        human_race(),
        BuildingType::TeleportGate,
        BuildingLevel::Standard,
    );
    let helper = world.spawn_helper(pos(1, 1), PLAYER_ID, human_race(), 3);

    world.run_action(move_action(pos(1, 1), pos(4, 4)));

    assert_eq!(world.units_map().get(1, 1), Some(helper));
    assert_eq!(world.units_map().get(4, 4), None);
}

#[test]
fn teleport_rejects_occupied_exit() {
    let mut world = TestWorld::new(7);
    world.spawn_building(
        pos(1, 1),
        PLAYER_ID,
        human_race(),
        BuildingType::TeleportGate,
        BuildingLevel::Standard,
    );
    world.spawn_building(
        pos(5, 5),
        PLAYER_ID,
        human_race(),
        BuildingType::TeleportGate,
        BuildingLevel::Standard,
    );
    let helper = world.spawn_helper(pos(1, 1), PLAYER_ID, human_race(), 3);
    let blocker = world.spawn_helper(pos(5, 5), PLAYER_ID, human_race(), 3);

    world.run_action(move_action(pos(1, 1), pos(5, 5)));

    assert_eq!(world.units_map().get(1, 1), Some(helper));
    assert_eq!(world.units_map().get(5, 5), Some(blocker));
}

#[test]
fn enemy_mine_damages_unit_and_is_consumed() {
    let mut world = TestWorld::new(6);
    let unit = world.spawn_combat_unit(pos(2, 2), PLAYER_ID, human_race(), UnitType::DamageDealer);
    let mine = world.spawn_building(
        pos(3, 2),
        ENEMY_ID,
        enemy_race(),
        BuildingType::Mine,
        BuildingLevel::Standard,
    );
    world.world.get_mut::<CurrentHp>(unit).unwrap().0 = 20;

    world.run_action(move_action(pos(2, 2), pos(3, 2)));

    assert_eq!(world.units_map().get(3, 2), Some(unit));
    assert_eq!(world.world.get::<CurrentHp>(unit).map(|hp| hp.0), Some(5));
    assert_eq!(world.buildings_map().get(3, 2), None);
    assert!(!world.alive(mine));
}

#[test]
fn enemy_mine_can_kill_entering_unit() {
    let mut world = TestWorld::new(6);
    let unit = world.spawn_combat_unit(pos(2, 2), PLAYER_ID, human_race(), UnitType::DamageDealer);
    world.spawn_building(
        pos(3, 2),
        ENEMY_ID,
        enemy_race(),
        BuildingType::Mine,
        BuildingLevel::Standard,
    );
    world.world.get_mut::<CurrentHp>(unit).unwrap().0 = 10;

    world.run_action(move_action(pos(2, 2), pos(3, 2)));

    assert_eq!(world.units_map().get(3, 2), None);
    assert!(!world.alive(unit));
}

#[test]
fn invalid_positions_do_not_panic_or_change_map() {
    let mut world = TestWorld::new(6);
    let helper = world.spawn_helper(pos(2, 2), PLAYER_ID, human_race(), 3);

    world.run_action(move_action(pos(-1, 2), pos(3, 2)));
    world.run_action(move_action(pos(2, 2), pos(10, 10)));
    world.run_action(move_action(pos(2, 2), pos(2, 2)));

    assert_eq!(world.units_map().get(2, 2), Some(helper));
    assert_eq!(
        world.world.get::<MovementPoints>(helper).map(|p| p.0),
        Some(2)
    );
}
