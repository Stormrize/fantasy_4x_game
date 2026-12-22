use super::ai;
use super::model::{CombatPlayer, Combatant};
use super::simulation;
use crate::app::AppState;
use crate::game::game_logic_plugin::action::action_systems::action_router;
use crate::world::combat::CombatCommand;
use crate::world::components::Id;
use crate::world::events::action_messages::Action;
use crate::world::game_configs::{GameLogicConfig, Players};
use crate::world::game_resources::data::unit::{
    CombatBasicStats, CurrentHp, LevelAbilities, UnitLevel, UnitType,
};
use crate::world::game_resources::fog_map::FogMap;
use crate::world::game_resources::unit_map::UnitsMap;
use crate::world::turn_manager::{TurnManager, TurnPhase};
use bevy::app::{App, Plugin, Update};
use bevy::ecs::change_detection::DetectChangesMut;
use bevy::math::IVec2;
use bevy::prelude::{
    Commands, IntoScheduleConfigs, Message, MessageReader, MessageWriter, OnEnter, Query, Res,
    ResMut, Resource, in_state,
};
use bevy::tasks::AsyncComputeTaskPool;
use bevy::tasks::futures_lite::future;
use std::collections::{HashMap, HashSet};

/// Orders queued by the local player during [`TurnPhase::CombatPlanning`].
/// The UI fills this resource; the resolver consumes and clears it.
#[derive(Resource, Default)]
pub struct CombatOrders(pub Vec<CombatCommand>);

/// Sent by the combat UI when the player wants to resolve the planned round.
#[derive(Message)]
pub struct ResolveCombat;

pub struct CombatPlugin;

impl Plugin for CombatPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<CombatOrders>()
            .add_message::<ResolveCombat>()
            .add_systems(OnEnter(AppState::InGameAssetLoading), reset_combat_state)
            .add_systems(
                Update,
                // `poll_combat` writes `Action::Attack` messages, so it must run
                // before the router that applies them.
                (begin_combat, poll_combat)
                    .chain()
                    .before(action_router)
                    .run_if(in_state(AppState::InGameRenderer)),
            );
    }
}

/// A fresh game must not inherit an unfinished combat or stale orders.
fn reset_combat_state(mut commands: Commands) {
    commands.insert_resource(CombatOrders::default());
}

/// When the player clicks "simulate", collect a snapshot and plan the round in
/// the background (human orders + bot AI). The result is a flat list of
/// commands in execution order, not final stats — those are applied by `affect`.
#[allow(clippy::too_many_arguments)]
fn begin_combat(
    mut resolve: MessageReader<ResolveCombat>,
    mut turn_manager: ResMut<TurnManager>,
    orders: Res<CombatOrders>,
    units_map: Res<UnitsMap>,
    fog_map: Res<FogMap>,
    combat_query: Query<(
        &Id,
        &UnitLevel,
        &UnitType,
        &CombatBasicStats,
        &CurrentHp,
        &LevelAbilities,
    )>,
    players: Res<Players>,
    game_logic_config: Res<GameLogicConfig>,
) {
    // Consume the click so it does not re-trigger on the next frame.
    if resolve.read().count() == 0 {
        return;
    }
    if !turn_manager.phase.is_combat_planning() {
        return;
    }

    let combatants = collect_combatants(&units_map, &combat_query);
    let players_state = collect_players(&players);
    let bot_ids: Vec<Id> = game_logic_config.players.iter().map(|p| p.id).collect();

    // Fairness: each bot only sees enemies through its fog of war (full visibility).
    let local_player_id = game_logic_config.player.id;
    let visible_enemies = collect_visible_enemies(
        &units_map,
        &fog_map,
        &combat_query,
        &bot_ids,
        local_player_id,
    );
    let human_commands = orders.0.clone();

    let task = AsyncComputeTaskPool::get().spawn(async move {
        plan_and_simulate(
            combatants,
            players_state,
            bot_ids,
            human_commands,
            visible_enemies,
        )
    });

    turn_manager.phase = TurnPhase::CombatResolving(task);
}

/// Applies the planned round by emitting regular `Action::Attack` messages.
/// The router (and therefore `affect`) is the only code that changes stats.
fn poll_combat(
    mut turn_manager: ResMut<TurnManager>,
    mut orders: ResMut<CombatOrders>,
    mut actions: MessageWriter<Action>,
    game_logic_config: Res<GameLogicConfig>,
) {
    let plan = {
        let tm = turn_manager.bypass_change_detection();
        let TurnPhase::CombatResolving(task) = &mut tm.phase else {
            return;
        };
        let Some(plan) = future::block_on(future::poll_once(task)) else {
            return;
        };
        plan
    };

    for command in &plan {
        actions.write(Action::Attack {
            unit_pos: command.attacker_pos,
            target_pos: command.target_pos,
            skill_type: command.skill_type,
        });
    }

    // World upkeep for every player runs after the attacks above. The router
    // reads messages in order, so all `Attack`s are applied first.
    actions.write(Action::UpdateWorld);

    // Combat is over: advance the turn cycle through the regular `EndTurn`
    // action. `next_turn` maps the absent current player back to the starting
    // (human) player.
    actions.write(Action::EndTurn {
        player: game_logic_config.player,
    });
    orders.0.clear();
    println!("Combat round resolved ({} commands)", plan.len());
}

/// Bots prepare their commands, then the round is ordered into a flat plan.
fn plan_and_simulate(
    combatants: Vec<Combatant>,
    players: Vec<CombatPlayer>,
    bot_ids: Vec<Id>,
    human_commands: Vec<CombatCommand>,
    visible_enemies: HashMap<Id, HashSet<IVec2>>,
) -> Vec<CombatCommand> {
    let mut commands = human_commands;

    for bot_id in bot_ids {
        let own: Vec<Combatant> = combatants
            .iter()
            .filter(|c| c.owner == bot_id)
            .cloned()
            .collect();
        let visible: HashSet<IVec2> = visible_enemies.get(&bot_id).cloned().unwrap_or_default();
        let enemies: Vec<Combatant> = combatants
            .iter()
            .filter(|c| c.owner != bot_id && visible.contains(&c.pos))
            .cloned()
            .collect();
        let mana = players
            .iter()
            .find(|p| p.id == bot_id)
            .map(|p| p.mana)
            .unwrap_or(0);
        commands.extend(ai::plan_combat(&own, &enemies, mana));
    }

    simulation::simulate(&combatants, &commands)
}

fn collect_combatants(
    units_map: &UnitsMap,
    combat_query: &Query<(
        &Id,
        &UnitLevel,
        &UnitType,
        &CombatBasicStats,
        &CurrentHp,
        &LevelAbilities,
    )>,
) -> Vec<Combatant> {
    let size = units_map.size;
    let mut combatants = Vec::new();

    for (index, slot) in units_map.map.iter().enumerate() {
        let Some(entity) = *slot else { continue };
        let Ok((owner, level, unit_type, basic_stats, current_hp, abilities)) =
            combat_query.get(entity)
        else {
            continue;
        };
        let pos = IVec2::new((index / size) as i32, (index % size) as i32);
        let mut unit = Combatant::new(
            *owner,
            pos,
            *unit_type,
            *level,
            *basic_stats,
            abilities.0.clone(),
        );
        unit.max_health = basic_stats.health;
        unit.health = current_hp.0.min(unit.max_health);
        // Bot planning should not pick a skill that is still cooling down.
        for (state, ability) in unit.abilities.iter_mut().zip(abilities.0.iter()) {
            state.current_cooldown = ability.cool_down_turns;
        }
        combatants.push(unit);
    }

    combatants
}

fn collect_players(players: &Players) -> Vec<CombatPlayer> {
    players
        .0
        .iter()
        .map(|p| CombatPlayer {
            id: p.id,
            mana: p.current_mana,
        })
        .collect()
}

/// For each bot: positions of enemy units visible to it (full visibility).
fn collect_visible_enemies(
    units_map: &UnitsMap,
    fog_map: &FogMap,
    combat_query: &Query<(
        &Id,
        &UnitLevel,
        &UnitType,
        &CombatBasicStats,
        &CurrentHp,
        &LevelAbilities,
    )>,
    bot_ids: &[Id],
    local_player_id: Id,
) -> HashMap<Id, HashSet<IVec2>> {
    let size = units_map.size;
    let mut visible: HashMap<Id, HashSet<IVec2>> = HashMap::new();

    for (index, slot) in units_map.map.iter().enumerate() {
        let Some(entity) = *slot else { continue };
        let Ok((owner, ..)) = combat_query.get(entity) else {
            continue;
        };
        let (row, col) = (index / size, index % size);
        for bot_id in bot_ids {
            if *owner == *bot_id {
                continue;
            }
            if fog_map.is_full_visible_for(row, col, *bot_id, local_player_id) {
                visible
                    .entry(*bot_id)
                    .or_default()
                    .insert(IVec2::new(row as i32, col as i32));
            }
        }
    }

    visible
}
