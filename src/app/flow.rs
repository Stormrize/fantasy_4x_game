use bevy::app::AppExit;
use bevy::prelude::{MessageReader, MessageWriter, NextState, ResMut};

use crate::app::AppState;
use crate::world::events::app_messages::AppNavigation;

pub(super) fn route_navigation(
    mut intents: MessageReader<AppNavigation>,
    mut next_state: ResMut<NextState<AppState>>,
    mut exit: MessageWriter<AppExit>,
) {
    for intent in intents.read() {
        match intent {
            AppNavigation::OpenMainMenu => next_state.set(AppState::MainMenu),
            AppNavigation::OpenSettingsMenu => next_state.set(AppState::SettingsMenu),
            AppNavigation::OpenAboutMe => next_state.set(AppState::AboutMe),
            AppNavigation::OpenOfflineSetup => next_state.set(AppState::OfflineGameSetupMenu),
            AppNavigation::OpenOnlineSetup => next_state.set(AppState::OnlineGameSetupMenu),
            AppNavigation::ResumeGame => next_state.set(AppState::InGameRenderer),
            AppNavigation::ExitGame => {
                exit.write(AppExit::Success);
            }
        }
    }
}
