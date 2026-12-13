//! Detail of a single skill, including links to the effects it applies.

use bevy::picking::Pickable;
use bevy::prelude::*;

use crate::io::startup_loading::localization_loader_plugin::Language;
use crate::ui::in_game_ui::theme;
use crate::world::components::PlayerRace;
use crate::world::game_configs::UiConfig;
use crate::world::game_resources::data::buffs_and_debuffs::{BuffId, DebuffId};
use crate::world::game_resources::data::unit::UnitType;
use crate::world::ui_and_graphic_resources::in_game_ui::glossary_state::GlossaryNode;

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
    index: usize,
) {
    let view = RaceView::new(ui, race);

    let Some(ability) = view.ability(unit_type, index) else {
        widgets::spawn_muted_translation(commands, parent, ui, language, "no_skills");
        return;
    };

    let icon = view
        .ui_data
        .and_then(|data| data.skill_image(unit_type, skill_icon_index(index)));
    let accent = labels::unit_accent(unit_type);

    widgets::spawn_detail_header(
        commands,
        parent,
        ui,
        language,
        ability.name.to_string(),
        format!(
            "{} · {} · {} {}",
            labels::race_display_name(&race.0),
            ui.get(language, labels::unit_key(unit_type)),
            ui.get(language, "stat_level"),
            labels::unit_level_roman(ability_level(index)),
        ),
        icon,
        accent,
    );

    widgets::spawn_section(commands, parent, ui, language, "section_skill_stats");
    widgets::spawn_stat(
        commands,
        parent,
        ui,
        language,
        "damage",
        ability.damage.to_string(),
        accent,
    );
    widgets::spawn_stat(
        commands,
        parent,
        ui,
        language,
        "mana",
        ability.mana_amount_needs.to_string(),
        theme::MANA_TEXT,
    );
    widgets::spawn_stat(
        commands,
        parent,
        ui,
        language,
        "cooldown",
        ability.cool_down_turns.to_string(),
        accent,
    );
    widgets::spawn_stat(
        commands,
        parent,
        ui,
        language,
        "range",
        ability.range.to_string(),
        accent,
    );
    widgets::spawn_stat(
        commands,
        parent,
        ui,
        language,
        "area",
        ability.area.to_string(),
        accent,
    );

    super::spawn_count_section(
        commands,
        parent,
        ui,
        language,
        "section_applied_buffs",
        ability.buffs.0.len(),
    );
    if ability.buffs.0.is_empty() {
        widgets::spawn_muted_translation(commands, parent, ui, language, "no_effects");
    } else {
        for buff in &ability.buffs.0 {
            widgets::spawn_effect_instance(
                commands,
                parent,
                ui,
                language,
                ui.get(language, labels::buff_key(buff)),
                labels::buff_values(buff),
                labels::buff_accent(buff),
                GlossaryNode::Buff(race.clone(), BuffId::new(buff)),
            );
        }
    }

    super::spawn_count_section(
        commands,
        parent,
        ui,
        language,
        "section_applied_debuffs",
        ability.debuffs.0.len(),
    );
    if ability.debuffs.0.is_empty() {
        widgets::spawn_muted_translation(commands, parent, ui, language, "no_effects");
    } else {
        for debuff in &ability.debuffs.0 {
            widgets::spawn_effect_instance(
                commands,
                parent,
                ui,
                language,
                ui.get(language, labels::debuff_key(debuff)),
                labels::debuff_values(debuff),
                labels::debuff_accent(debuff),
                GlossaryNode::Debuff(race.clone(), DebuffId::new(debuff)),
            );
        }
    }

    widgets::spawn_section(commands, parent, ui, language, "section_related");
    let links = commands
        .spawn((
            Node {
                width: Val::Percent(100.0),
                flex_direction: FlexDirection::Row,
                flex_wrap: FlexWrap::Wrap,
                column_gap: Val::Px(8.0),
                row_gap: Val::Px(6.0),
                ..default()
            },
            Pickable::IGNORE,
            ChildOf(parent),
        ))
        .id();

    widgets::spawn_link_chip(
        commands,
        links,
        ui,
        language,
        ui.get(language, labels::unit_key(unit_type)),
        accent,
        GlossaryNode::Unit(race.clone(), unit_type),
    );
}
