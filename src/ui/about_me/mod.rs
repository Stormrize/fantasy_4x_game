use bevy::{
    app::{App, Plugin},
    state::state::OnEnter,
};

use crate::app::AppState;

pub struct AboutMe;

impl Plugin for AboutMe {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(AppState::AboutMe), about_me_menu);
    }
}

fn about_me_menu() {}
