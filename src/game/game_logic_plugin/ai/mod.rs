pub mod memory;
pub mod perception;
pub mod planning;
pub mod profile;

use crate::app::AppState;
use crate::game::game_logic_plugin::action::action_systems::action_router;
use crate::game::game_logic_plugin::ai::memory::{BotMemories, BotMemory};
use crate::game::game_logic_plugin::ai::perception::build_snapshot;
use crate::game::game_logic_plugin::ai::planning::plan_bot_turn;
use crate::game::game_logic_plugin::ai::profile::AiProfile;
use crate::world::components::{AiDifficulty, Id};
use crate::world::events::action_messages::Action;
use crate::world::game_configs::{GameLogicConfig, Players};
use crate::world::game_resources::WorldMaps;
use crate::world::game_resources::data::building::{BuildingLevel, BuildingType};
use crate::world::game_resources::data::unit::{
    HelperBasicStats, MovementPoints, UnitLevel, UnitType,
};
use crate::world::turn_manager::{TurnManager, TurnPhase};
use bevy::app::{App, Plugin, Update};
use bevy::ecs::change_detection::DetectChangesMut;
use bevy::prelude::{IntoScheduleConfigs, MessageWriter, Query, Res, ResMut, in_state};
use bevy::tasks::AsyncComputeTaskPool;
use bevy::tasks::futures_lite::future;

pub struct AiPlugin;

impl Plugin for AiPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<BotMemories>().add_systems(
            Update,
            (
                start_bot_turn,
                // The executor writes messages before the action handlers so
                // bot actions are applied in the same frame.
                execute_bot_turn.before(action_router),
            )
                .chain()
                .run_if(in_state(AppState::InGameRenderer)),
        );
    }
}

/// Inspects the world through the bot's eyes and starts planning in the
/// background. The planner sees only what the bot has really seen (fog of war
/// plus memory).
#[allow(clippy::too_many_arguments)]
fn start_bot_turn(
    mut turn_manager: ResMut<TurnManager>,
    world_maps: WorldMaps,
    buildings_query: Query<(&Id, &BuildingType, &BuildingLevel)>,
    units_query: Query<(&Id, &UnitType)>,
    helpers_query: Query<(&MovementPoints, &HelperBasicStats)>,
    combat_query: Query<(&Id, &UnitType, &UnitLevel, &MovementPoints)>,
    players: Res<Players>,
    game_logic_config: Res<GameLogicConfig>,
    mut memories: ResMut<BotMemories>,
) {
    if !matches!(turn_manager.phase, TurnPhase::BotPending) {
        return;
    }

    let Some(current_player) = turn_manager.current_player else {
        return;
    };
    let bot_id = current_player.id;
    let profile = AiProfile::from_difficulty(
        game_logic_config
            .ai_difficulty
            .unwrap_or(AiDifficulty::Normal),
    );

    let memory = memories.0.entry(bot_id).or_insert_with(|| {
        BotMemory::default_with_id(
            bot_id,
            game_logic_config.player.id,
            &world_maps,
            &buildings_query,
            &units_query,
        )
    });

    let snapshot = build_snapshot(
        bot_id,
        game_logic_config.player.id,
        &world_maps,
        &buildings_query,
        &units_query,
        &helpers_query,
        &combat_query,
        &players,
        &game_logic_config,
        memory,
        &profile,
    );

    let task = AsyncComputeTaskPool::get().spawn(async move { plan_bot_turn(snapshot, profile) });
    turn_manager.phase = TurnPhase::BotPlanning(task);
}

/// Once the plan is ready, turns it into regular game messages — the bot acts
/// through the same interface as a human player and goes through the same rules.
fn execute_bot_turn(mut turn_manager: ResMut<TurnManager>, mut actions: MessageWriter<Action>) {
    let plan = {
        let tm = turn_manager.bypass_change_detection();
        let TurnPhase::BotPlanning(task) = &mut tm.phase else {
            return;
        };
        let Some(plan) = future::block_on(future::poll_once(task)) else {
            return;
        };
        plan
    };

    let Some(player) = turn_manager.current_player else {
        return;
    };

    // Every action goes through the router, so bots and players share one
    // validation/application path.
    for action in plan.actions {
        actions.write(action);
    }

    // Return control to the player phase so the queued `EndTurn` below is
    // accepted. Bot actions were written first and are applied before it.
    turn_manager.phase = TurnPhase::Player;
    actions.write(Action::EndTurn { player });
}
