//! Detail of one terrain type.

use bevy::prelude::*;

use crate::io::startup_loading::localization_loader_plugin::Language;
use crate::world::components::PlayerRace;
use crate::world::game_configs::UiConfig;
use crate::world::game_resources::data::biome::BiomeType;
use crate::world::game_resources::data::resource::CommonKind;
use crate::world::ui_and_graphic_resources::in_game_ui::glossary_state::GlossaryNode;

use super::super::labels;
use super::super::widgets;

pub fn spawn(
    commands: &mut Commands,
    parent: Entity,
    ui: &UiConfig,
    language: Language,
    race: Option<&PlayerRace>,
    terrain: Option<BiomeType>,
) {
    let terrain = terrain.and_then(BiomeType::terrain_entry);
    let accent = labels::terrain_color(terrain);

    let subtitle = match race {
        Some(race) => format!(
            "{} · {}",
            ui.get(language, "terrain_label"),
            labels::race_display_name(&race.0)
        ),
        None => ui.get(language, "terrain_label").to_string(),
    };

    widgets::spawn_detail_header(
        commands,
        parent,
        ui,
        language,
        ui.get(language, labels::terrain_key(terrain)),
        subtitle,
        None,
        accent,
    );
    widgets::spawn_description(
        commands,
        parent,
        ui,
        language,
        labels::terrain_desc_key(terrain),
    );

    widgets::spawn_section(commands, parent, ui, language, "section_properties");

    let move_cost = labels::terrain_move_cost(terrain)
        .map(|cost| cost.to_string())
        .unwrap_or_else(|| ui.get(language, "impassable").to_string());
    widgets::spawn_stat(
        commands,
        parent,
        ui,
        language,
        "move_cost",
        move_cost,
        accent,
    );

    let resource = match terrain {
        Some(BiomeType::SmallBiome) => Some(CommonKind::Food),
        Some(BiomeType::MediumBiome) => Some(CommonKind::Gold),
        Some(BiomeType::LargeBiome) => Some(CommonKind::Science),
        _ => None,
    };

    if let (Some(resource), Some(race)) = (resource, race) {
        widgets::spawn_section(commands, parent, ui, language, "section_related");
        widgets::spawn_link_chip(
            commands,
            parent,
            ui,
            language,
            ui.get(language, labels::common_key(resource)),
            labels::common_color(resource),
            GlossaryNode::CommonResource(race.clone(), resource),
        );
    }
}
