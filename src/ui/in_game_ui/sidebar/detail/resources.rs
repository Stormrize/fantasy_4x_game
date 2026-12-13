//! Detail of a common or rare resource.

use bevy::prelude::*;

use crate::io::startup_loading::localization_loader_plugin::Language;
use crate::world::components::PlayerRace;
use crate::world::game_configs::UiConfig;
use crate::world::game_resources::data::biome::BiomeType;
use crate::world::game_resources::data::resource::{CommonKind, RareKind};
use crate::world::ui_and_graphic_resources::in_game_ui::glossary_state::GlossaryNode;

use super::super::labels;
use super::super::palette;
use super::super::widgets;

pub fn spawn_common(
    commands: &mut Commands,
    parent: Entity,
    ui: &UiConfig,
    language: Language,
    race: &PlayerRace,
    kind: CommonKind,
) {
    let accent = labels::common_color(kind);

    widgets::spawn_detail_header(
        commands,
        parent,
        ui,
        language,
        ui.get(language, labels::common_key(kind)),
        format!(
            "{} · {}",
            ui.get(language, "resource_label"),
            labels::race_display_name(&race.0)
        ),
        None,
        accent,
    );
    widgets::spawn_description(
        commands,
        parent,
        ui,
        language,
        labels::common_desc_key(kind),
    );

    widgets::spawn_section(commands, parent, ui, language, "section_properties");

    let (min, max) = kind.amount_range();
    widgets::spawn_stat(
        commands,
        parent,
        ui,
        language,
        "amount_range",
        format!("{min} - {max}"),
        accent,
    );

    let terrain = match kind {
        CommonKind::Food => Some(BiomeType::SmallBiome),
        CommonKind::Gold => Some(BiomeType::MediumBiome),
        CommonKind::Science => Some(BiomeType::LargeBiome),
    };
    widgets::spawn_stat(
        commands,
        parent,
        ui,
        language,
        "origin_biome",
        ui.get(language, labels::terrain_key(terrain)).to_string(),
        labels::terrain_color(terrain),
    );

    widgets::spawn_section(commands, parent, ui, language, "section_related");
    widgets::spawn_link_chip(
        commands,
        parent,
        ui,
        language,
        ui.get(language, labels::terrain_key(terrain)),
        labels::terrain_color(terrain),
        GlossaryNode::Terrain(Some(race.clone()), terrain),
    );
}

pub fn spawn_rare(
    commands: &mut Commands,
    parent: Entity,
    ui: &UiConfig,
    language: Language,
    race: &PlayerRace,
    kind: RareKind,
) {
    widgets::spawn_detail_header(
        commands,
        parent,
        ui,
        language,
        ui.get(language, labels::rare_key(kind)),
        format!(
            "{} · {}",
            ui.get(language, "resource_label"),
            labels::race_display_name(&race.0)
        ),
        None,
        palette::GOLD,
    );
    widgets::spawn_description(commands, parent, ui, language, labels::rare_desc_key(kind));

    widgets::spawn_section(commands, parent, ui, language, "section_properties");
    widgets::spawn_stat(
        commands,
        parent,
        ui,
        language,
        "rarity_weight",
        kind.weight().to_string(),
        palette::GOLD,
    );
    widgets::spawn_stat(
        commands,
        parent,
        ui,
        language,
        "base_power",
        kind.base_power().to_string(),
        palette::GOLD,
    );
}
