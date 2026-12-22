use bevy::prelude::Message;

use crate::world::components::{AiDifficulty, MapShape, MapSize, PlayerRace};

/// App-level navigation intent sent by UI screens and handled by `app::flow`.
#[derive(Message, Debug, Clone, Copy, PartialEq, Eq)]
pub enum AppNavigation {
    OpenMainMenu,
    OpenSettingsMenu,
    OpenAboutMe,
    OpenOfflineSetup,
    OpenOnlineSetup,
    ResumeGame,
    ExitGame,
}

/// Request from the offline setup screen to build a local game.
#[derive(Message, Debug, Clone)]
pub struct StartLocalGame {
    pub chosen_race: PlayerRace,
    pub map_size: MapSize,
    pub map_shape: MapShape,
    pub ai_difficulty: AiDifficulty,
    pub bots_amount: usize,
}
