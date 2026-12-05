use crate::game::game_logic_plugin::ai::BotTurnPlan;
use crate::game::game_logic_plugin::combat::model::CombatCommand;
use crate::world::components::{GameMode, Id, PlayerType};
use crate::world::game_configs::{GameLogicConfig, Player};
use bevy::prelude::Resource;
use bevy::tasks::Task;

#[derive(Debug, Clone, Copy)]
pub enum TurnTransition {
    LocalPlayerTurn,
    TriggerBotAI,
    WaitForNetwork,
    SimulationTimeOffline,
    SimulationTimeOnline,
}

/// Who controls the current turn.
///
/// AI planning and combat resolution are both parts of the same turn cycle, so
/// they are represented by one enum instead of a separate resource each. The
/// `TurnManager` owns the phase and can therefore reject actions that do not
/// belong to it (for example ending a turn while combat is resolving).
#[derive(Debug, Default)]
pub enum TurnPhase {
    /// A human (local or remote) is acting.
    #[default]
    Player,
    /// The current player is a bot; its plan has not been spawned yet.
    BotPending,
    /// The bot's plan is being computed in the background.
    BotPlanning(Task<BotTurnPlan>),
    /// Combat has been declared; the local player may still queue orders.
    CombatPlanning,
    /// Combat commands are being resolved in the background.
    CombatResolving(Task<Vec<CombatCommand>>),
}

impl TurnPhase {
    /// `true` while the local player may issue regular turn actions.
    pub fn is_player(&self) -> bool {
        matches!(self, Self::Player)
    }

    /// `true` during any combat phase.
    pub fn is_combat(&self) -> bool {
        matches!(self, Self::CombatPlanning | Self::CombatResolving(_))
    }

    /// `true` while the player is still allowed to queue combat orders.
    pub fn is_combat_planning(&self) -> bool {
        matches!(self, Self::CombatPlanning)
    }

    /// `true` while combat commands are being resolved in the background.
    pub fn is_combat_resolving(&self) -> bool {
        matches!(self, Self::CombatResolving(_))
    }
}

#[derive(Resource, Debug)]
pub struct TurnManager {
    pub current_player: Option<Player>,
    pub game_mode: GameMode,
    pub starting_index: u16,
    pub length: u16,
    pub phase: TurnPhase,
}

impl TurnManager {
    pub fn new(id: Id, player_type: PlayerType, length: u16, game_mode: GameMode) -> Self {
        Self {
            starting_index: id.0,
            length,
            current_player: Some(Player::new(id, player_type)),
            game_mode,
            phase: TurnPhase::default(),
        }
    }

    /// Advances the turn ring: player indices `0..length`, one `None` slot for
    /// the simulation round, then the first index again — `idx, idx, None, idx…`.
    /// Keeping the simulation slot separate from index `0` means the first
    /// index can still be a regular (e.g. remote) player's turn.
    pub fn next_turn(&mut self, game_logic_config: &GameLogicConfig) -> TurnTransition {
        let next_index = match self.current_player {
            // Leave the simulation slot and resume at the first player.
            None => Some(self.starting_index),
            // Advance to the next player in the ring.
            Some(current) if current.id.0 + 1 < self.length => Some(current.id.0 + 1),
            // The last player hands over to the simulation slot.
            Some(_) => None,
        };

        let Some(index) = next_index else {
            self.current_player = None;
            return match self.game_mode {
                GameMode::Offline => {
                    self.phase = TurnPhase::CombatPlanning;
                    TurnTransition::SimulationTimeOffline
                }
                GameMode::Online => TurnTransition::SimulationTimeOnline,
            };
        };

        let is_local = index == game_logic_config.player.id.0;
        let (player_type, transition) = match (self.game_mode, is_local) {
            (_, true) => (PlayerType::Human, TurnTransition::LocalPlayerTurn),
            (GameMode::Offline, false) => (PlayerType::Bot, TurnTransition::TriggerBotAI),
            (GameMode::Online, false) => (PlayerType::Human, TurnTransition::WaitForNetwork),
        };

        self.current_player = Some(Player::new(Id(index), player_type));
        self.phase = match transition {
            TurnTransition::TriggerBotAI => TurnPhase::BotPending,
            _ => TurnPhase::Player,
        };
        transition
    }
}
