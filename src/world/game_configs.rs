use crate::world::components::{
    AiDifficulty, Food, Gold, Id, Mana, MapShape, MapSize, PlayerRace, PlayerType, Science,
};
use crate::world::game_resources::data::boss::BossType;
use crate::world::game_resources::data::building::BuildingType;
use crate::world::game_resources::data::icons::Icons;
use crate::world::game_resources::data::resource::CommonKind;
use crate::world::game_resources::data::ui_race_data::UiRaceData;
use crate::world::game_resources::data::unit::{UnitLevel, UnitType, UnitsData};
use crate::world::game_resources::data::visual_race_data::RaceAssets;
use crate::world::settings::SettingsConfig;
use crate::world::ui_and_graphic_resources::fonts::Fonts;
use crate::world::ui_and_graphic_resources::localization::{Language, Localization};
use bevy::asset::Handle;
use bevy::platform::collections::{HashMap, HashSet};
use bevy::prelude::Resource;
use bevy::text::Font;
use bevy::world_serialization::WorldAsset;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Player {
    pub id: Id,
    pub player_type: PlayerType,
}

impl Player {
    pub fn new(id: Id, player_type: PlayerType) -> Self {
        Self { id, player_type }
    }
}

use crate::world::game_resources::data::resource::RareResource;

#[derive(Debug, Clone)]
pub struct PlayerData {
    pub id: Id,
    pub gold: Gold,
    pub food: Food,
    pub science: Science,
    pub current_mana: Mana,
    pub maximum_mana: Mana,
    /// Maximum mana without building bonuses (Mana Source, etc.).
    pub base_maximum_mana: Mana,
    /// Enemy units killed this round (for the Soul Collector).
    pub kills_this_round: u16,
    pub player_race: PlayerRace,
    /// Rare resources (scrolls) collected on the map.
    pub inventory: Vec<RareResource>,
    /// Buildings unlocked with science. Buildings with zero cost are always
    /// available and do not need an entry here.
    pub unlocked_buildings: HashSet<BuildingType>,
    /// Highest unlocked level per combat unit archetype. A missing entry means
    /// the archetype is still locked.
    pub unlocked_units: HashMap<UnitType, UnitLevel>,
}

impl PlayerData {
    pub fn new(id: Id, player_race: PlayerRace) -> Self {
        let unlocked_buildings = BuildingType::ALL
            .into_iter()
            .filter(|building| building.unlock_science() == 0)
            .collect();
        let unlocked_units = HashMap::from([(UnitType::Helper, UnitLevel::Beginner)]);
        Self {
            id,
            gold: 10,
            food: 20,
            science: 0,
            current_mana: 20,
            maximum_mana: 40,
            base_maximum_mana: 40,
            kills_this_round: 0,
            player_race,
            inventory: Vec::new(),
            unlocked_buildings,
            unlocked_units,
        }
    }

    /// Whether `building` is available to this player. Buildings that need no
    /// science are always unlocked.
    pub fn building_unlocked(&self, building: BuildingType) -> bool {
        building.unlock_science() == 0 || self.unlocked_buildings.contains(&building)
    }

    /// Whether this player has unlocked `level` of `unit_type`.
    pub fn unit_level_unlocked(&self, unit_type: UnitType, level: UnitLevel) -> bool {
        if unit_type.unlock_science(level) == 0 {
            return true;
        }
        self.unlocked_units
            .get(&unit_type)
            .is_some_and(|unlocked| *unlocked >= level)
    }

    /// Next level of `unit_type` the player can unlock with science, if any.
    pub fn next_unit_level(&self, unit_type: UnitType) -> Option<UnitLevel> {
        match self.unlocked_units.get(&unit_type) {
            None => Some(UnitLevel::Beginner),
            Some(level) => level.next(),
        }
    }
}

#[derive(Resource, Debug, Clone)]
pub struct Players(pub Vec<PlayerData>);

#[derive(Resource, Debug)]
pub struct CameraConfig {
    pub terrain_size: usize,
    pub pos_x: i32,
    pub pos_y: i32,
    pub tile_size: f32,
    pub min_orthographic_scale: f32,
    pub max_orthographic_scale: f32,
    pub camera_viewport_height: f32,
    pub edge_scroll_enabled: bool,
    pub edge_scroll_speed: f32,
    pub camera_pan_speed: f32,
    pub camera_zoom_speed: f32,
    pub invert_zoom: bool,
    pub shadow_maps_enabled: bool,
}

impl CameraConfig {
    pub fn new(
        settings: &SettingsConfig,
        game_config: &PlayerConfig,
        pos_x: i32,
        pos_y: i32,
    ) -> Self {
        Self {
            terrain_size: game_config.map_size as usize,
            pos_x,
            pos_y,
            tile_size: settings.tile_size,
            min_orthographic_scale: settings.tile_size,
            max_orthographic_scale: game_config.map_size as u8 as f32 * 1.5,
            camera_viewport_height: settings.tile_size * 2.0,
            edge_scroll_enabled: settings.edge_scroll_enabled,
            edge_scroll_speed: settings.edge_scroll_speed,
            camera_pan_speed: settings.camera_pan_speed,
            camera_zoom_speed: settings.camera_zoom_speed,
            invert_zoom: settings.invert_zoom,
            // note
            shadow_maps_enabled: true,
        }
    }
}
#[derive(Debug, Clone)]
pub struct GenerationConfig {
    pub seed: u32,
    pub terrain_size: usize,
    pub players: Vec<(Id, PlayerRace)>,
    // note add struct to group all that
    pub water_threshold: u8,
    pub global_octaves: u8,
    pub global_frequency: f64,        //8
    pub global_persistence: f64,      //8
    pub global_lacunarity: f64,       //8
    pub global_detail_frequency: f64, //8
    pub global_detail_weight: f64,    //8
    pub local_octaves: u8,            //1
    pub local_frequency: f64,         //8
    pub local_persistence: f64,       //8
    pub local_lacunarity: f64,        //8
    pub local_small_threshold: u8,    //8
    pub local_middle_threshold: u8,   //8
    pub local_seed_offset: f64,       //8
    pub noise_scale: f32,
    pub noise_strength: f32,
    pub terrain_shape: MapShape,
}

impl GenerationConfig {
    pub fn new(player_config: &PlayerConfig, local_player_config: &LocalPlayerConfig) -> Self {
        Self {
            seed: local_player_config.seed,
            terrain_size: player_config.map_size as usize,
            players: local_player_config.races.clone(),

            // todo change based on map shape
            water_threshold: 100,
            global_octaves: 6,
            global_frequency: 8.0,
            global_persistence: 0.5,
            global_lacunarity: 2.0,
            global_detail_frequency: 0.075,
            global_detail_weight: 0.15,

            local_octaves: 4,
            local_frequency: 9.0,
            local_persistence: 0.55,
            local_lacunarity: 2.0,
            local_small_threshold: 115,
            local_middle_threshold: 158,
            local_seed_offset: 19.19,

            //borders
            noise_scale: 0.1,
            noise_strength: 8.0,
            terrain_shape: player_config.map_shape,
        }
    }
}

#[derive(Resource, Debug)]
pub struct RenderConfig {
    pub assets_registry: HashMap<PlayerRace, RaceAssets>,
    pub building_assets: HashMap<BuildingType, Handle<WorldAsset>>,
    pub boss_assets: HashMap<BossType, Handle<WorldAsset>>,
    pub resource_assets: HashMap<CommonKind, Handle<WorldAsset>>,
    pub preload_margin_chunks: u8, //1
    pub unload_margin_chunks: u8,  //1
    pub terrain_size: usize,       //8
    pub chunk_size: usize,         //8
    pub tile_size: f32,            //4
}

impl RenderConfig {
    pub fn new(
        player_config: &PlayerConfig,
        settings_config: &SettingsConfig,
        assets_registry: HashMap<PlayerRace, RaceAssets>,
        building_assets: HashMap<BuildingType, Handle<WorldAsset>>,
        boss_assets: HashMap<BossType, Handle<WorldAsset>>,
        resource_assets: HashMap<CommonKind, Handle<WorldAsset>>,
    ) -> Self {
        Self {
            assets_registry,
            building_assets,
            boss_assets,
            resource_assets,
            preload_margin_chunks: settings_config.preload_margin_chunks,
            unload_margin_chunks: settings_config.unload_margin_chunks,
            terrain_size: player_config.map_size as usize,
            chunk_size: settings_config.chunk_size,
            tile_size: settings_config.tile_size,
        }
    }
}

#[derive(Resource, Default, Debug)]
pub struct UiConfig {
    /// Race that player has chosen.
    pub player_race: Option<PlayerRace>,
    /// Per-race UI data (icons, manifest paths, descriptions).
    pub races_data: HashMap<PlayerRace, UiRaceData>,
    /// Unit stats for every race, loaded once at startup so both the UI and
    /// the in-game logic can read them from a single place.
    pub units_data: HashMap<PlayerRace, UnitsData>,
    /// Shared UI icons for every race.
    pub icons: Icons,
    /// Loaded localization tables, keyed by language.
    pub localization: Localization,
    /// Fonts for each supported language.
    pub fonts: Fonts,
}

impl UiConfig {
    pub fn new(
        player_race: Option<PlayerRace>,
        races_data: HashMap<PlayerRace, UiRaceData>,
        units_data: HashMap<PlayerRace, UnitsData>,
        icons: Icons,
        localization: Localization,
        fonts: Fonts,
    ) -> Self {
        Self {
            player_race,
            races_data,
            units_data,
            icons,
            localization,
            fonts,
        }
    }

    pub fn ui_race_data_of(&self, player: &PlayerRace) -> &UiRaceData {
        &self.races_data[player]
    }

    /// Unit data for `race`, or `None` if the race has no loaded units asset.
    pub fn units_data_of(&self, race: &PlayerRace) -> Option<&UnitsData> {
        self.units_data.get(race)
    }

    /// Font handle for the currently selected language.
    pub fn font(&self, language: Language) -> Handle<Font> {
        self.fonts.get(language).clone()
    }

    /// Translated string for `key` in the given language.
    pub fn get<'a>(&'a self, language: Language, key: &'a str) -> &'a str {
        self.localization.get(key, language)
    }
}

#[derive(Resource, Debug)]
pub struct GameLogicConfig {
    pub units_data: HashMap<PlayerRace, UnitsData>,
    pub players: Vec<Player>,
    pub terrain_size: usize,
    pub ai_difficulty: Option<AiDifficulty>,
    pub map_shape: MapShape,
    /// Local player. In a local game this is `races[0]`; in online
    /// it comes from the server and can be any id (not always `Id(0)`).
    pub player: Player,
}

impl GameLogicConfig {
    pub fn new(
        units_data: HashMap<PlayerRace, UnitsData>,
        config: &PlayerConfig,
        local_config: &LocalPlayerConfig,
    ) -> Self {
        let ai_difficulty = Some(local_config.ai_difficulty);

        // The first player in the races list is the local human, the rest are bots.
        let human_id = local_config
            .races
            .first()
            .map(|(id, _)| *id)
            .unwrap_or(Id(0));

        let players: Vec<Player> = local_config
            .races
            .iter()
            .skip(1)
            .map(|(id, _)| Player::new(*id, PlayerType::Bot))
            .collect();

        Self {
            units_data,
            players,
            terrain_size: config.map_size as usize,
            ai_difficulty,
            map_shape: config.map_shape,
            player: Player::new(human_id, PlayerType::Human),
        }
    }
}

#[derive(Deserialize, Serialize, Debug, Clone)]
pub struct PlayerConfig {
    pub map_size: MapSize,
    pub map_shape: MapShape,
    pub id: Id,
    pub race: PlayerRace,
}

impl Default for PlayerConfig {
    fn default() -> Self {
        Self {
            map_size: MapSize::Medium,
            map_shape: MapShape::Jagged,
            id: Id::default(),
            race: PlayerRace::default(),
        }
    }
}

impl PlayerConfig {
    pub fn new(map_size: MapSize, map_shape: MapShape, id: Id, race: PlayerRace) -> Self {
        Self {
            map_size,
            map_shape,
            id,
            race,
        }
    }
}

#[derive(Serialize, Debug, Clone)]
pub struct LocalPlayerConfig {
    pub seed: u32,
    pub races: Vec<(Id, PlayerRace)>,
    pub ai_difficulty: AiDifficulty,
}

impl Default for LocalPlayerConfig {
    fn default() -> Self {
        Self {
            seed: u32::MAX,
            races: Vec::new(),
            ai_difficulty: AiDifficulty::default(),
        }
    }
}

#[derive(Serialize, Debug, Clone)]
pub struct OnlinePlayerConfig {
    pub races: Vec<(Id, PlayerRace)>,
}

#[derive(Serialize, Debug, Clone)]
pub enum GameModeConfig {
    Local(LocalPlayerConfig),
    Multiplayer(OnlinePlayerConfig),
}
#[derive(Resource, Serialize, Debug, Clone)]
pub struct ConfigType {
    pub player_config: PlayerConfig,
    pub game_mode: GameModeConfig,
}

#[cfg(test)]
mod player_unlock_tests {
    use super::*;

    #[test]
    fn new_player_starts_without_science() {
        let player = PlayerData::new(Id(0), PlayerRace::default());
        assert_eq!(player.gold, 10);
        assert_eq!(player.food, 20);
        assert_eq!(player.science, 0);
        assert_eq!(player.current_mana, 20);
        assert_eq!(player.maximum_mana, 40);
    }

    #[test]
    fn new_player_starts_with_free_buildings_and_locked_tree() {
        let player = PlayerData::new(Id(0), PlayerRace::default());
        assert!(player.building_unlocked(BuildingType::Capital));
        assert!(player.building_unlocked(BuildingType::House));
        assert!(!player.building_unlocked(BuildingType::Watchtower));
        assert!(!player.building_unlocked(BuildingType::Road));
        assert!(!player.unit_level_unlocked(UnitType::DamageDealer, UnitLevel::Beginner));
        assert_eq!(
            player.next_unit_level(UnitType::DamageDealer),
            Some(UnitLevel::Beginner)
        );
        assert!(player.unit_level_unlocked(UnitType::Helper, UnitLevel::Beginner));
    }
}
