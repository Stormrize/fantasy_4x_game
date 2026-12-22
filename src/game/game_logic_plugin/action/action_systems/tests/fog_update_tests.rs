use bevy::prelude::*;

use crate::world::events::action_messages::{Action, RevealSource};
use crate::world::game_resources::data::building::{BuildingLevel, BuildingType};
use crate::world::game_resources::data::resource::{RareKind, RareResource};

use super::support::*;

fn pos(x: i32, y: i32) -> IVec2 {
    IVec2::new(x, y)
}

fn reveal(center: IVec2, source: RevealSource, full: bool) -> Action {
    Action::RevealMap {
        center,
        reveal_source: source,
        full,
    }
}

#[test]
fn unit_reveals_its_sight_radius_fully() {
    let mut world = TestWorld::new(7);
    world.clear_fog();
    world.spawn_helper(pos(3, 3), PLAYER_ID, human_race(), 3); // FieldOfView = 2

    world.run_action(reveal(pos(3, 3), RevealSource::Unit, true));

    assert!(world.fog_map().is_full_visible_player(3, 3));
    assert!(world.fog_map().is_general_visible_player(3, 3));
    // Adjacent tile is inside radius 2.
    assert!(world.fog_map().is_full_visible_player(4, 3));
    // Far corner is outside radius 2.
    assert!(!world.fog_map().is_general_visible_player(0, 0));
}

#[test]
fn building_reveals_see_radius_with_requested_visibility() {
    let mut world = TestWorld::new(8);
    world.clear_fog();
    // Watchtower Standard has see_radius = 5.
    world.spawn_building(
        pos(3, 3),
        PLAYER_ID,
        human_race(),
        BuildingType::Watchtower,
        BuildingLevel::Standard,
    );

    world.run_action(reveal(pos(3, 3), RevealSource::Building, false));

    assert!(world.fog_map().is_general_visible_player(3, 3));
    assert!(world.fog_map().is_general_visible_player(5, 3));
    assert!(!world.fog_map().is_full_visible_player(3, 3));

    world.run_action(reveal(pos(3, 3), RevealSource::Building, true));
    assert!(world.fog_map().is_full_visible_player(3, 3));
    assert!(!world.fog_map().is_general_visible_player(7, 7));
}

#[test]
fn new_reveal_clears_full_visibility_but_keeps_explored_memory() {
    let mut world = TestWorld::new(8);
    world.clear_fog();
    world.spawn_building(
        pos(3, 3),
        PLAYER_ID,
        human_race(),
        BuildingType::Watchtower,
        BuildingLevel::Standard,
    );
    world.spawn_helper(pos(0, 0), PLAYER_ID, human_race(), 3);

    world.run_action(reveal(pos(3, 3), RevealSource::Building, true));
    assert!(world.fog_map().is_full_visible_player(3, 3));

    world.run_action(reveal(pos(0, 0), RevealSource::Unit, true));

    // Building tile is no longer in full sight but stays explored.
    assert!(!world.fog_map().is_full_visible_player(3, 3));
    assert!(world.fog_map().is_general_visible_player(3, 3));
    assert!(world.fog_map().is_full_visible_player(0, 0));
}

#[test]
fn enemy_unit_reveals_for_its_owner_not_for_local_player() {
    let mut world = TestWorld::new(7);
    world.clear_fog();
    world.spawn_helper(pos(3, 3), ENEMY_ID, enemy_race(), 3);

    world.run_action(reveal(pos(3, 3), RevealSource::Unit, true));

    assert!(
        world
            .fog_map()
            .is_full_visible_for(3, 3, ENEMY_ID, PLAYER_ID)
    );
    assert!(!world.fog_map().is_general_visible_player(3, 3));
    assert!(!world.fog_map().is_full_visible_player(3, 3));
}

#[test]
fn reveal_scroll_is_consumed_and_adds_visibility() {
    let mut world = TestWorld::new(8);
    world.clear_fog();
    world.with_player_mut(PLAYER_ID, |player| {
        player.inventory.push(RareResource {
            kind: RareKind::RevealScroll,
            owner_race: human_race(),
            power: 2,
        });
    });

    world.run_action(reveal(pos(4, 4), RevealSource::RevealScroll, false));

    assert!(world.player(PLAYER_ID).inventory.is_empty());
    assert!(world.fog_map().is_general_visible_player(4, 4));
    assert!(world.fog_map().is_general_visible_player(5, 4));
    assert!(!world.fog_map().is_full_visible_player(4, 4));
}

#[test]
fn reveal_scroll_without_scroll_does_nothing() {
    let mut world = TestWorld::new(8);
    world.clear_fog();

    world.run_action(reveal(pos(4, 4), RevealSource::RevealScroll, true));

    assert!(world.player(PLAYER_ID).inventory.is_empty());
    assert!(!world.fog_map().is_general_visible_player(4, 4));
    assert!(!world.fog_map().is_full_visible_player(4, 4));
}

#[test]
fn debug_visibility_reveals_everything_for_local_player() {
    let mut world = TestWorld::new(5);
    world.clear_fog();
    world.fog_map_mut().debug_full_visibility = true;

    world.run_action(Action::UpdateWorld);

    for row in 0..5 {
        for col in 0..5 {
            assert!(world.fog_map().is_full_visible_player(row, col));
            assert!(world.fog_map().is_general_visible_player(row, col));
        }
    }
}

#[test]
fn reveals_without_source_or_out_of_bounds_are_safe() {
    let mut world = TestWorld::new(5);
    world.clear_fog();

    world.run_action(reveal(pos(2, 2), RevealSource::Unit, true));
    world.run_action(reveal(pos(-1, 0), RevealSource::Building, true));
    world.run_action(reveal(pos(2, 2), RevealSource::Unit, true));

    assert!(!world.fog_map().is_general_visible_player(2, 2));
}
