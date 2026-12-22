use bevy::prelude::*;

use crate::world::events::action_messages::Action;
use crate::world::game_resources::data::unit::MovementPoints;

use super::support::*;

fn pos(x: i32, y: i32) -> IVec2 {
    IVec2::new(x, y)
}

#[test]
fn router_applies_multiple_actions_in_order() {
    let mut world = TestWorld::new(6);
    let helper = world.spawn_helper(pos(2, 2), PLAYER_ID, human_race(), 3);

    world.run_actions([
        Action::Move {
            unit_pos: pos(2, 2),
            target_pos: pos(3, 2),
        },
        Action::Move {
            unit_pos: pos(3, 2),
            target_pos: pos(4, 2),
        },
    ]);

    assert_eq!(world.units_map().get(2, 2), None);
    assert_eq!(world.units_map().get(3, 2), None);
    assert_eq!(world.units_map().get(4, 2), Some(helper));
    assert_eq!(
        world.world.get::<MovementPoints>(helper).map(|p| p.0),
        Some(0)
    );
}

#[test]
fn router_runs_debug_visibility_after_actions() {
    let mut world = TestWorld::new(5);
    world.clear_fog();
    world.fog_map_mut().debug_full_visibility = true;
    world.spawn_helper(pos(1, 1), PLAYER_ID, human_race(), 3);

    world.run_action(Action::Move {
        unit_pos: pos(1, 1),
        target_pos: pos(2, 1),
    });

    // Fog update cleared visibility for the unit, then debug override filled it.
    assert!(world.fog_map().is_full_visible_player(0, 0));
    assert!(world.fog_map().is_full_visible_player(4, 4));
}
