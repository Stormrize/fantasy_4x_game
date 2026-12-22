//! Detail of one building: stats for every level.

use bevy::prelude::*;

use crate::world::components::PlayerRace;
use crate::world::game_configs::UiConfig;
use crate::world::game_resources::data::building::{BuildingLevel, BuildingType};
use crate::world::ui_and_graphic_resources::in_game_ui::glossary_state::Category;
use crate::world::ui_and_graphic_resources::localization::Language;

use super::super::catalog::RaceView;
use super::super::labels;
use super::super::widgets;

pub fn spawn(
    commands: &mut Commands,
    parent: Entity,
    ui: &UiConfig,
    language: Language,
    race: &PlayerRace,
    building_type: BuildingType,
) {
    let view = RaceView::new(ui, race);

    let Some(building) = view.building(building_type) else {
        widgets::spawn_muted_translation(commands, parent, ui, language, "nothing_selected");
        return;
    };

    let icon = view
        .ui_data
        .and_then(|data| data.building_image(building_type));
    let accent = labels::category_accent(Category::Buildings);

    widgets::spawn_detail_header(
        commands,
        parent,
        ui,
        language,
        ui.get(language, labels::building_key(building_type)),
        format!(
            "{} · {}",
            ui.get(language, "building_label"),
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
        labels::building_desc_key(building_type),
    );

    let levels = if building.upgradable() {
        &BuildingLevel::ALL[..]
    } else {
        &BuildingLevel::ALL[..1]
    };
    for &level in levels {
        let stats = building.stats(level);
        widgets::spawn_section_text(
            commands,
            parent,
            ui,
            language,
            format!(
                "{} {}",
                ui.get(language, "stat_level"),
                labels::building_level_roman(level)
            ),
        );

        widgets::spawn_stat(
            commands,
            parent,
            ui,
            language,
            "health",
            stats.health().to_string(),
            labels::category_accent(Category::Buildings),
        );
        widgets::spawn_stat(
            commands,
            parent,
            ui,
            language,
            "stat_defense",
            stats.defense().to_string(),
            labels::category_accent(Category::Buildings),
        );
        widgets::spawn_stat(
            commands,
            parent,
            ui,
            language,
            "stat_control_radius",
            stats.control_radius().to_string(),
            labels::category_accent(Category::Buildings),
        );
        widgets::spawn_stat(
            commands,
            parent,
            ui,
            language,
            "stat_see_radius",
            stats.see_radius().to_string(),
            labels::category_accent(Category::Buildings),
        );
        widgets::spawn_stat(
            commands,
            parent,
            ui,
            language,
            "yields",
            format!(
                "+{}g  +{}f  +{}s",
                stats.gold(),
                stats.food(),
                stats.science()
            ),
            labels::category_accent(Category::Buildings),
        );
        widgets::spawn_stat(
            commands,
            parent,
            ui,
            language,
            "stat_new_level_cost",
            format!("{}g", stats.upgrade_cost()),
            labels::category_accent(Category::Buildings),
        );
        widgets::spawn_stat(
            commands,
            parent,
            ui,
            language,
            "maintenance",
            format!("{}g", stats.maintenance()),
            labels::category_accent(Category::Buildings),
        );
        widgets::spawn_stat(
            commands,
            parent,
            ui,
            language,
            "stat_housing",
            stats.housing().to_string(),
            labels::category_accent(Category::Buildings),
        );
        widgets::spawn_stat(
            commands,
            parent,
            ui,
            language,
            "stat_spawn_capacity",
            stats.spawn_capacity().to_string(),
            labels::category_accent(Category::Buildings),
        );
    }
}
