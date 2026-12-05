use crate::game::game_logic_plugin::action::action_systems::ActionCtx;
use crate::game::game_logic_plugin::action::rules::move_rules::is_players_turn;
use crate::world::components::GameMode;
use crate::world::game_configs::Player;
use crate::world::turn_manager::TurnTransition;

/// end turn action, gives a turn to next player
pub fn end_turn(ctx: &mut ActionCtx, player: Player) {
    match ctx.turn_manager.current_player {
        // A regular turn can only be ended by its owner, from the player phase.
        Some(current) => {
            if !is_players_turn(player, current) || !ctx.turn_manager.phase.is_player() {
                return;
            }
        }
        // `None` is the simulation slot. Offline resolves combat locally, so
        // only a finished round (`CombatResolving`) may end it. Online
        // simulation runs on the server and reports back with this very action,
        // so the slot must accept it in any phase.
        None => {
            if matches!(ctx.turn_manager.game_mode, GameMode::Offline)
                && !ctx.turn_manager.phase.is_combat_resolving()
            {
                return;
            }
        }
    }

    // `next_turn` already updates `current_player` and `phase`, so the
    // transition only needs to trigger the side effects of the new phase.
    match ctx.turn_manager.next_turn(&ctx.config) {
        TurnTransition::LocalPlayerTurn => {}
        TurnTransition::TriggerBotAI => {
            // The bot's plan is spawned by `ai::start_bot_turn`.
        }
        TurnTransition::WaitForNetwork => {
            // The remote player's turn is delivered by the server.
        }
        TurnTransition::SimulationTimeOffline => {
            // Local combat: the player queues orders, then resolves the round.
            // The ring resumes once it finishes (`combat::poll_combat`).
            println!("Simulation time");
        }
        TurnTransition::SimulationTimeOnline => {
            // start timer if chosen and await for user input
            // http poll
        }
    }
}
