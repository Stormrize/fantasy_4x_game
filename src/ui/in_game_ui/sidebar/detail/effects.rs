//! Detail of an effect kind, plus the skills that apply it.

use bevy::prelude::*;

use crate::io::startup_loading::localization_loader_plugin::Language;
use crate::world::components::PlayerRace;
use crate::world::game_configs::UiConfig;
use crate::world::game_resources::data::buffs_and_debuffs::{Buff, Debuff};
use crate::world::game_resources::data::unit::UnitType;
use crate::world::ui_and_graphic_resources::in_game_ui::glossary_state::GlossaryNode;

use super::super::catalog::{RaceView, ability_level, skill_icon_index};
use super::super::labels;
use super::super::widgets;

pub fn spawn_buff(
    commands: &mut Commands,
    parent: Entity,
    ui: &UiConfig,
    language: Language,
    race: &PlayerRace,
    buff: &Buff,
) {
    let view = RaceView::new(ui, race);
    let accent = labels::buff_accent(buff);

    widgets::spawn_detail_header(
        commands,
        parent,
        ui,
        language,
        ui.get(language, labels::buff_key(buff)),
        format!(
            "{} · {}",
            ui.get(language, "buff_label"),
            labels::race_display_name(&race.0)
        ),
        None,
        accent,
    );
    widgets::spawn_description(commands, parent, ui, language, labels::buff_desc_key(buff));

    spawn_used_by(
        commands,
        parent,
        ui,
        language,
        race,
        &view,
        view.skills_using_buff(buff),
    );
}

pub fn spawn_debuff(
    commands: &mut Commands,
    parent: Entity,
    ui: &UiConfig,
    language: Language,
    race: &PlayerRace,
    debuff: &Debuff,
) {
    let view = RaceView::new(ui, race);
    let accent = labels::debuff_accent(debuff);

    widgets::spawn_detail_header(
        commands,
        parent,
        ui,
        language,
        ui.get(language, labels::debuff_key(debuff)),
        format!(
            "{} · {}",
            ui.get(language, "debuff_label"),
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
        labels::debuff_desc_key(debuff),
    );

    spawn_used_by(
        commands,
        parent,
        ui,
        language,
        race,
        &view,
        view.skills_using_debuff(debuff),
    );
}

fn spawn_used_by(
    commands: &mut Commands,
    parent: Entity,
    ui: &UiConfig,
    language: Language,
    race: &PlayerRace,
    view: &RaceView,
    used: Vec<(UnitType, usize)>,
) {
    super::spawn_count_section(
        commands,
        parent,
        ui,
        language,
        "section_used_by",
        used.len(),
    );

    if used.is_empty() {
        widgets::spawn_muted_translation(commands, parent, ui, language, "none");
        return;
    }

    for (unit_type, index) in used {
        let Some(ability) = view.ability(unit_type, index) else {
            continue;
        };
        let icon = view
            .ui_data
            .and_then(|data| data.skill_image(unit_type, skill_icon_index(index)));
        let subtitle = format!(
            "{} · {} {}",
            ui.get(language, labels::unit_key(unit_type)),
            ui.get(language, "stat_level"),
            labels::unit_level_roman(ability_level(index)),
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
