use bevy::prelude::{Commands, MessageReader, NextState, Res, ResMut};
use rand::prelude::SliceRandom;
use rand::random_range;
use smol_str::SmolStr;

use crate::app::AppState;
use crate::world::components::{GameMode, Id, MapShape, MapSize, PlayerRace, PlayerType};
use crate::world::events::app_messages::StartLocalGame;
use crate::world::game_configs::{
    ConfigType, GameModeConfig, LocalPlayerConfig, OnlinePlayerConfig, PlayerConfig, UiConfig,
};
use crate::world::turn_manager::TurnManager;

pub(super) fn start_local_game(
    mut requests: MessageReader<StartLocalGame>,
    mut commands: Commands,
    ui_config: Res<UiConfig>,
    mut next_state: ResMut<NextState<AppState>>,
) {
    for request in requests.read() {
        let seed = random_range(0..u32::MAX);

        let mut possible_races: Vec<PlayerRace> = ui_config
            .races_data
            .keys()
            .filter(|race| race.0 != "Barbarian")
            .cloned()
            .collect();

        if !possible_races.contains(&request.chosen_race) {
            eprintln!("race was not found in races ui registry! Check initial loading");
            continue;
        }

        possible_races.retain(|race| *race != request.chosen_race);

        let mut rng = rand::rng();
        possible_races.shuffle(&mut rng);

        let bots_amount = request.bots_amount + 1;

        let mut selected_races = Vec::with_capacity(bots_amount);
        selected_races.push(request.chosen_race.clone());
        selected_races.extend(possible_races.into_iter().take(bots_amount - 1));

        let mut races = selected_races
            .into_iter()
            .enumerate()
            .map(|(i, race)| (Id(i as u16), race))
            .collect::<Vec<(Id, PlayerRace)>>();

        let length_players = races.len() as u16;

        let barbarian_amount = request.map_size as usize / races.len();

        let mut counter = Id::BARBARIAN_RANGE.start;
        for i in 0..barbarian_amount {
            races.push((
                Id(counter as u16),
                PlayerRace::new(SmolStr::new("Barbarian")),
            ));
            counter += i;
        }

        let length_all = races.len() as u16;
        let race = races[0].1.clone();

        let local_config = LocalPlayerConfig {
            seed,
            races,
            ai_difficulty: request.ai_difficulty,
        };

        let id = Id(0);
        commands.insert_resource(TurnManager::new(
            id,
            PlayerType::Human,
            length_players,
            length_all,
            GameMode::Offline,
        ));

        let player_config = PlayerConfig::new(request.map_size, request.map_shape, id, race);
        let game_mode = GameModeConfig::Local(local_config);

        let config_type = ConfigType {
            player_config,
            game_mode,
        };

        commands.insert_resource(config_type);

        next_state.set(AppState::InGameAssetLoading);
    }
}

pub(super) fn start_online_game(
    mut commands: Commands,
    races_ui_registry: Res<UiConfig>,
    mut next_state: ResMut<NextState<AppState>>,
) {
    // todo change that player can choose what races are ok

    let races = races_ui_registry
        .races_data
        .keys()
        .enumerate()
        .map(|(index, race)| (Id(index as u16), race.clone()))
        .collect::<Vec<_>>();

    let Some(race) = races.first().map(|(_, race)| race.clone()) else {
        eprintln!("no races loaded for online setup");
        return;
    };

    // todo get from server
    commands.insert_resource(TurnManager::new(
        Id(0),
        PlayerType::Human,
        3,
        6,
        GameMode::Online,
    ));

    let online_config = OnlinePlayerConfig { races };
    let game_mode = GameModeConfig::Multiplayer(online_config);
    let player_config = PlayerConfig::new(MapSize::Medium, MapShape::Jagged, Id(0), race);
    let config_type = ConfigType {
        player_config,
        game_mode,
    };

    commands.insert_resource(config_type);

    next_state.set(AppState::InGameAssetLoading);
}
