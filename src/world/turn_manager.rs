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
    pub length_all: u16,
    pub length_players: u16,
    pub phase: TurnPhase,
}

impl TurnManager {
    pub fn new(
        id: Id,
        player_type: PlayerType,
        length_players: u16,
        length_all: u16,
        game_mode: GameMode,
    ) -> Self {
        Self {
            current_player: Some(Player::new(id, player_type)),
            game_mode,
            starting_index: id.0,
            length_all,
            length_players,
            phase: TurnPhase::default(),
        }
    }

    /// Advances the turn ring: player indices `0..length`, one `None` slot for
    /// the simulation round, then the first index again — `idx, idx, None, idx…`.
    /// Keeping the simulation slot separate from index `0` means the first
    /// index can still be a regular (e.g. remote) player's turn.
    pub fn next_turn(&mut self, game_logic_config: &GameLogicConfig) -> TurnTransition {
        let barbarian_start = Id::BARBARIAN_RANGE.start as u16;
        // Barbarians occupy `barbarian_start..barbarian_start + barbarian_count`.
        let barbarian_count = self.length_all.saturating_sub(self.length_players);
        let barbarian_end = barbarian_start + barbarian_count;

        let next_index = match self.current_player {
            // Leave the simulation slot and resume at the first player.
            None => Some(self.starting_index),
            // Advance to the next regular player in the ring.
            Some(current) if current.id.0 < self.length_players => {
                if current.id.0 + 1 < self.length_players {
                    Some(current.id.0 + 1)
                } else if barbarian_count > 0 {
                    // The last player hands over to the first barbarian.
                    Some(barbarian_start)
                } else {
                    // The last player hands over to the simulation slot.
                    None
                }
            }
            // Advance to the next barbarian.
            Some(current) => {
                let next = current.id.0 + 1;
                if next < barbarian_end {
                    Some(next)
                } else {
                    // The last barbarian hands over to the simulation slot.
                    None
                }
            }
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
