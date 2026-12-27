//! Detail of a unit archetype: base stats, level costs and skill links.

use bevy::prelude::*;

use crate::world::components::PlayerRace;
use crate::world::game_configs::UiConfig;
use crate::world::game_resources::data::unit::{HELPER, HELPER_FOOD_UPKEEP, UnitType};
use crate::world::ui_and_graphic_resources::in_game_ui::glossary_state::GlossaryNode;
use crate::world::ui_and_graphic_resources::localization::Language;

use super::super::catalog::{RaceView, ability_level, skill_icon_index};
use super::super::labels;
use super::super::widgets;

pub fn spawn(
    commands: &mut Commands,
    parent: Entity,
    ui: &UiConfig,
    language: Language,
    race: &PlayerRace,
    unit_type: UnitType,
) {
    let view = RaceView::new(ui, race);
    let icon = ui.icons.unit_image(unit_type);
    let accent = labels::unit_accent(unit_type);

    widgets::spawn_detail_header(
        commands,
        parent,
        ui,
        language,
        ui.get(language, labels::unit_key(unit_type)),
        format!(
            "{} · {}",
            ui.get(language, "unit_label"),
            labels::race_display_name(&race.0)
        ),
        icon,
        accent,
    );
    widgets::spawn_description(
        commands,
        parent,
        ui,
        language,
        labels::unit_desc_key(unit_type),
    );

    if unit_type == UnitType::Helper {
        let helper = &HELPER;
        widgets::spawn_section(commands, parent, ui, language, "section_base_stats");
        widgets::spawn_stat(
            commands,
            parent,
            ui,
            language,
            "health",
            helper.basic_stats.health.to_string(),
            accent,
        );
        widgets::spawn_stat(
            commands,
            parent,
            ui,
            language,
            "stat_defense",
            helper.basic_stats.defense.to_string(),
            accent,
        );
        widgets::spawn_stat(
            commands,
            parent,
            ui,
            language,
            "stat_build_points",
            helper.basic_stats.build_gather_points.to_string(),
            accent,
        );
        widgets::spawn_stat(
            commands,
            parent,
            ui,
            language,
            "move_points",
            helper.movement_points.0.to_string(),
            accent,
        );
        widgets::spawn_stat(
            commands,
            parent,
            ui,
            language,
            "stat_field_of_view",
            helper.field_of_view.0.to_string(),
            accent,
        );
        widgets::spawn_stat(
            commands,
            parent,
            ui,
            language,
            "stat_cost",
            format!("{}g", helper.unit_cost.0),
            accent,
        );
        widgets::spawn_stat(
            commands,
            parent,
            ui,
            language,
            "maintenance",
            format!("{}f", HELPER_FOOD_UPKEEP),
            accent,
        );
        return;
    }

    let Some(unit) = view.combat_unit(unit_type) else {
        return;
    };

    widgets::spawn_section(commands, parent, ui, language, "section_base_stats");
    widgets::spawn_stat(
        commands,
        parent,
        ui,
        language,
        "health",
        unit.basic_stats.health.to_string(),
        accent,
    );
    widgets::spawn_stat(
        commands,
        parent,
        ui,
        language,
        "stat_defense",
        unit.basic_stats.defense.to_string(),
        accent,
    );
    widgets::spawn_stat(
        commands,
        parent,
        ui,
        language,
        "stat_attack",
        unit.basic_stats.attack.to_string(),
        accent,
    );
    widgets::spawn_stat(
        commands,
        parent,
        ui,
        language,
        "range",
        unit.basic_stats.range.to_string(),
        accent,
    );
    widgets::spawn_stat(
        commands,
        parent,
        ui,
        language,
        "move_points",
        unit.movement_points.0.to_string(),
        accent,
    );
    widgets::spawn_stat(
        commands,
        parent,
        ui,
        language,
        "stat_field_of_view",
        unit.field_of_view.0.to_string(),
        accent,
    );

    widgets::spawn_section(commands, parent, ui, language, "section_per_level");
    for (index, cost) in unit.level_economy.0.iter().enumerate() {
        let level = ability_level(index);
        widgets::spawn_section_text(
            commands,
            parent,
            ui,
            language,
            format!(
                "{} {}",
                ui.get(language, "stat_level"),
                labels::unit_level_roman(level)
            ),
        );
        widgets::spawn_stat(
            commands,
            parent,
            ui,
            language,
            "stat_new_level_cost",
            format!("{}g", cost.new_level_cost),
            accent,
        );
        widgets::spawn_stat(
            commands,
            parent,
            ui,
            language,
            "maintenance",
            format!("{}f", cost.maintenance),
            accent,
        );
    }

    let abilities = view.abilities(unit_type);
    super::spawn_count_section(
        commands,
        parent,
        ui,
        language,
        "section_skills",
        abilities.len(),
    );
    if abilities.is_empty() {
        widgets::spawn_muted_translation(commands, parent, ui, language, "no_skills");
        return;
    }

    for (index, ability) in abilities.iter().enumerate() {
        let icon = view
            .ui_data
            .and_then(|data| data.skill_image(unit_type, skill_icon_index(index)));
        let subtitle = format!(
            "{} {}",
            ui.get(language, "stat_level"),
            labels::unit_level_roman(ability_level(index))
        );
        widgets::spawn_nav_row(
            commands,
            parent,
            ui,
            language,
            icon,
            labels::unit_accent(unit_type),
            ability.name.to_string(),
            Some(subtitle),
            GlossaryNode::Skill(race.clone(), unit_type, index),
        );
    }
}
