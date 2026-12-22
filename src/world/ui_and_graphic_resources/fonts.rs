use bevy::platform::collections::HashMap;
use bevy::prelude::{Font, Handle, Resource};

use crate::world::ui_and_graphic_resources::localization::Language;

#[derive(Resource, Default, Clone, Debug)]
pub struct Fonts(pub HashMap<Language, Handle<Font>>);

impl Fonts {
    pub fn get(&self, language: Language) -> &Handle<Font> {
        &self.0[&language]
    }
}
