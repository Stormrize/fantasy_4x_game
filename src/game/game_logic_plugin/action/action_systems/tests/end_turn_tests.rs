use crate::world::components::{Id, PlayerType};
use crate::world::events::action_messages::Action;
use crate::world::game_configs::Player;
use crate::world::turn_manager::TurnPhase;

use super::support::*;

fn end_turn(player: Player) -> Action {
    Action::EndTurn { player }
}

#[test]
fn current_player_ends_turn_and_passes_to_next_player() {
    let mut world = TestWorld::new(4);
    let human = Player::new(PLAYER_ID, PlayerType::Human);

    world.run_action(end_turn(human));

    let turn = world.turn_manager();
    assert_eq!(
        turn.current_player,
        Some(Player::new(Id(1), PlayerType::Bot))
    );
    assert!(matches!(turn.phase, TurnPhase::BotPending));
}

#[test]
fn wrong_player_cannot_end_turn() {
    let mut world = TestWorld::new(4);
    let enemy = Player::new(ENEMY_ID, PlayerType::Bot);

    world.run_action(end_turn(enemy));

    assert_eq!(
        world.turn_manager().current_player,
        Some(Player::new(PLAYER_ID, PlayerType::Human))
    );
    assert!(world.turn_manager().phase.is_player());
}

#[test]
fn end_turn_is_rejected_outside_player_phase() {
    let mut world = TestWorld::new(4);
    world.set_phase(TurnPhase::CombatPlanning);
    let human = Player::new(PLAYER_ID, PlayerType::Human);

    world.run_action(end_turn(human));

    assert_eq!(
        world.turn_manager().current_player,
        Some(Player::new(PLAYER_ID, PlayerType::Human))
    );
    assert!(world.turn_manager().phase.is_combat_planning());
}

#[test]
fn last_player_hands_over_to_simulation_slot() {
    let mut world = TestWorld::new(4);
    world.turn_manager_mut().current_player = Some(Player::new(Id(1), PlayerType::Bot));
    world.set_phase(TurnPhase::Player);

    world.run_action(end_turn(Player::new(Id(1), PlayerType::Bot)));

    let turn = world.turn_manager();
    assert_eq!(turn.current_player, None);
    assert!(turn.phase.is_combat_planning());
}

#[test]
fn offline_simulation_slot_rejects_turn_end_before_combat_is_resolving() {
    let mut world = TestWorld::new(4);
    world.turn_manager_mut().current_player = None;
    world.set_phase(TurnPhase::CombatPlanning);

    world.run_action(end_turn(Player::new(PLAYER_ID, PlayerType::Human)));

    assert_eq!(world.turn_manager().current_player, None);
    assert!(world.turn_manager().phase.is_combat_planning());
}

#[test]
fn simulation_slot_accepts_turn_end_in_online_mode() {
    let mut world = TestWorld::new(4);
    world.turn_manager_mut().game_mode = crate::world::components::GameMode::Online;
    world.turn_manager_mut().current_player = None;
    world.set_phase(TurnPhase::CombatPlanning);

    world.run_action(end_turn(Player::new(PLAYER_ID, PlayerType::Human)));

    let turn = world.turn_manager();
    assert_eq!(
        turn.current_player,
        Some(Player::new(PLAYER_ID, PlayerType::Human))
    );
    assert!(turn.phase.is_player());
}
