use bevy::platform::collections::HashMap;
use bevy::prelude::Resource;
use serde::{Deserialize, Serialize};

#[derive(Resource, Debug, Clone, Default)]
pub struct Localization {
    pub languages: HashMap<Language, HashMap<String, String>>,
}

impl Localization {
    pub fn get<'a>(&'a self, key: &'a str, language: Language) -> &'a str {
        self.languages
            .get(&language)
            .and_then(|map| map.get(key))
            .map(String::as_str)
            .unwrap_or(key)
    }
}

#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Language {
    #[default]
    En,
    Ru,
    De,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn get_returns_translation_or_key_fallback() {
        let mut languages = HashMap::new();
        languages.insert(
            Language::En,
            HashMap::from([("hello".to_string(), "Hello".to_string())]),
        );
        let localization = Localization { languages };

        assert_eq!(localization.get("hello", Language::En), "Hello");
        assert_eq!(localization.get("missing", Language::En), "missing");
        assert_eq!(localization.get("hello", Language::Ru), "hello");
    }
}
