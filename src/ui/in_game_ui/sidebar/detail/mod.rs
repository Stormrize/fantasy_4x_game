//! Detail of the selected tree entry, shown instead of the tree.
//!
//! Only the detail pane is rebuilt, and only when the selection changes.

mod building;
mod effects;
mod resources;
mod skill;
mod terrain;
mod unit;

use bevy::prelude::*;
use bevy_persistent::Persistent;

use crate::io::startup_loading::localization_loader_plugin::Language;
use crate::io::startup_loading::setting_loader_saver_plugin::SettingsConfig;
use crate::world::game_configs::UiConfig;
use crate::world::ui_and_graphic_resources::in_game_ui::glossary_state::{
    GlossaryNode, GlossaryState,
};

use super::state::DetailBody;
use super::widgets::{spawn_muted_translation, spawn_section_text};

/// Spawns the whole detail pane for `selected`.
pub fn spawn_detail(
    commands: &mut Commands,
    parent: Entity,
    ui: &UiConfig,
    language: Language,
    selected: Option<&GlossaryNode>,
) {
    match selected {
        None => {
            spawn_muted_translation(commands, parent, ui, language, "glossary_hint");
        }
        // Folders only expand/collapse. They never show an overview below.
        Some(GlossaryNode::Race(_))
        | Some(GlossaryNode::Category(_, _))
        | Some(GlossaryNode::Sub(_, _, _)) => {
            spawn_muted_translation(commands, parent, ui, language, "glossary_hint");
        }
        Some(GlossaryNode::Building(race, building)) => {
            building::spawn(commands, parent, ui, language, race, *building);
        }
        Some(GlossaryNode::Unit(race, unit)) => {
            unit::spawn(commands, parent, ui, language, race, *unit);
        }
        Some(GlossaryNode::Skill(race, unit, index)) => {
            skill::spawn(commands, parent, ui, language, race, *unit, *index);
        }
        Some(GlossaryNode::Buff(race, kind)) => {
            effects::spawn_buff(commands, parent, ui, language, race, kind.buff());
        }
        Some(GlossaryNode::Debuff(race, kind)) => {
            effects::spawn_debuff(commands, parent, ui, language, race, kind.debuff());
        }
        Some(GlossaryNode::CommonResource(race, kind)) => {
            resources::spawn_common(commands, parent, ui, language, race, *kind);
        }
        Some(GlossaryNode::RareResource(race, kind)) => {
            resources::spawn_rare(commands, parent, ui, language, race, *kind);
        }
        Some(GlossaryNode::Terrain(race, terrain)) => {
            terrain::spawn(commands, parent, ui, language, race.as_ref(), *terrain);
        }
    }
}

/// Rebuilds the detail pane when the selection changed.
pub fn sync_detail(
    mut commands: Commands,
    state: Res<GlossaryState>,
    ui: Res<UiConfig>,
    settings: Res<Persistent<SettingsConfig>>,
    mut bodies: Query<(Entity, &mut DetailBody)>,
) {
    let language = settings.language;

    for (entity, mut body) in &mut bodies {
        if body.shown.as_ref() == state.selected.as_ref() {
            continue;
        }

        commands.entity(entity).despawn_children();
        spawn_detail(
            &mut commands,
            entity,
            &ui,
            language,
            state.selected.as_ref(),
        );
        body.shown = state.selected.clone();
    }
}

/// Section title with a count in parentheses.
pub(super) fn spawn_count_section(
    commands: &mut Commands,
    parent: Entity,
    ui: &UiConfig,
    language: Language,
    key: &'static str,
    count: usize,
) {
    spawn_section_text(
        commands,
        parent,
        ui,
        language,
        format!("{} ({count})", ui.get(language, key)),
    );
}
