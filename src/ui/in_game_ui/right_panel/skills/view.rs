use bevy::prelude::*;

use super::availability::{helper_action_available, skill_unlocked, spawn_available};
use super::components::{SlotClick, SlotKind};
use super::selection::{BuildingQuery, SelectedUnitQuery, Selection, selection_at};
use super::{COMBAT_SLOT_COUNT, CommandContext, EMPTY_SLOT_BG, ICON_TINT, LOCKED_TINT};
use crate::game::game_logic_plugin::action::rules::spawn_rules::hireable_units;
use crate::ui::in_game_ui::theme;
use crate::world::components::{Id, PlayerRace};
use crate::world::game_configs::UiConfig;
use crate::world::game_resources::data::building::{BuildingLevel, BuildingType};
use crate::world::game_resources::data::unit::UnitType;

/// Everything the slots need to know about the current selection, gathered once
/// per frame.
#[derive(Default)]
pub(super) struct CommandView {
    race: Option<PlayerRace>,
    unit_type: Option<UnitType>,
    unit_id: Option<Id>,

    /// The selected unit is a combat unit of the local player.
    pub(super) own_combat: bool,
    combat_visible: usize,
    unlocked_abilities: usize,

    helper_pos: Option<IVec2>,
    helper_charges: u8,

    /// Building whose spawn buttons are shown: (position, type, level).
    spawn_building: Option<(IVec2, BuildingType, BuildingLevel)>,
}

impl CommandView {
    pub(super) fn new(
        ctx: &CommandContext<'_, '_>,
        units: &SelectedUnitQuery,
        buildings: &BuildingQuery,
    ) -> Self {
        let mut view = Self::default();
        let Some((selection, pos)) = selection_at(ctx) else {
            return view;
        };

        match selection {
            Selection::Unit(entity) => {
                let Ok((id, race, kind, level, abilities, helper_stats)) = units.get(entity) else {
                    return view;
                };
                view.unit_id = Some(*id);
                view.race = Some(race.clone());
                view.unit_type = Some(*kind);

                match (*kind, level, abilities) {
                    (UnitType::Helper, _, _) => {
                        view.helper_pos = Some(pos);
                        view.helper_charges = helper_stats
                            .map(|stats| stats.build_gather_points)
                            .unwrap_or(0);
                    }
                    (_, Some(level), Some(abilities)) => {
                        let ability_count = abilities.0.len().min(COMBAT_SLOT_COUNT - 1);
                        view.combat_visible = 1 + ability_count;
                        view.unlocked_abilities = ((*level as usize) + 1).min(ability_count);
                        view.own_combat = *id == ctx.config.player.id;
                    }
                    _ => {}
                }
            }
            Selection::Building(entity) => {
                let Ok((id, race, kind, level)) = buildings.get(entity) else {
                    return view;
                };
                if *id == ctx.config.player.id && !hireable_units(*kind).is_empty() {
                    view.race = Some(race.clone());
                    view.spawn_building = Some((pos, *kind, *level));
                }
            }
        }
        view
    }

    /// Whether the armed skill is still usable for the selected unit.
    pub(super) fn skill_still_armable(&self, armed_skill: u8) -> bool {
        !(self.own_combat
            && self.combat_visible > 0
            && !skill_unlocked(armed_skill as usize, self.unlocked_abilities))
    }
}

/// How one slot should look and what a click on it does.
pub(super) struct SlotView {
    pub(super) icon: Option<Handle<Image>>,
    pub(super) tint: Color,
    pub(super) bg: Color,
    pub(super) border: Color,
    pub(super) struck: bool,
    pub(super) click: Option<SlotClick>,
}

pub(super) fn slot_view(
    kind: SlotKind,
    view: &CommandView,
    ctx: &CommandContext<'_, '_>,
    armed_skill: u8,
) -> SlotView {
    match kind {
        SlotKind::Skill(skill) => skill_view(skill, view, ctx, armed_skill),
        SlotKind::Gather | SlotKind::Build(_) => helper_view(kind, view, ctx),
        SlotKind::Spawn(unit_type) => spawn_view(unit_type, view, ctx),
    }
}

fn skill_view(
    skill: u8,
    view: &CommandView,
    ctx: &CommandContext<'_, '_>,
    armed_skill: u8,
) -> SlotView {
    let index = skill as usize;
    let has_skill = index < view.combat_visible;
    let unlocked = has_skill && skill_unlocked(index, view.unlocked_abilities);
    let armed = view.own_combat && unlocked && armed_skill == skill;

    let icon = if has_skill {
        view.unit_type
            .zip(view.race.as_ref())
            .and_then(|(kind, race)| {
                ctx.races
                    .races_data
                    .get(race)
                    .and_then(|data| data.skill_image(kind, index))
            })
    } else {
        None
    };

    let bg = if !has_skill {
        EMPTY_SLOT_BG
    } else if armed {
        theme::HIGHLIGHT_BG
    } else {
        theme::SLOT_BG
    };

    SlotView {
        icon,
        tint: tint(unlocked),
        bg,
        border: if armed {
            theme::BORDER
        } else {
            theme::BORDER_SOFT
        },
        struck: has_skill && !unlocked,
        click: (unlocked && view.own_combat).then_some(SlotClick::ArmSkill(skill)),
    }
}

fn helper_view(kind: SlotKind, view: &CommandView, ctx: &CommandContext<'_, '_>) -> SlotView {
    let available = helper_action_available(
        ctx,
        view.helper_pos,
        view.unit_id,
        view.helper_charges,
        kind,
    );

    let icon = view
        .race
        .as_ref()
        .and_then(|race| helper_icon(&ctx.races, race, kind));

    let click = view
        .helper_pos
        .filter(|_| available)
        .and_then(|pos| match kind {
            SlotKind::Gather => Some(SlotClick::Gather(pos)),
            SlotKind::Build(building) => Some(SlotClick::Build(pos, building)),
            _ => None,
        });

    SlotView {
        icon,
        tint: tint(available),
        bg: usable_bg(available),
        border: theme::BORDER_SOFT,
        struck: !available,
        click,
    }
}

fn spawn_view(unit_type: UnitType, view: &CommandView, ctx: &CommandContext<'_, '_>) -> SlotView {
    let offer = view
        .spawn_building
        .map(|(_, building, level)| (building, level));
    let available = spawn_available(ctx, offer, view.race.as_ref(), unit_type);

    let icon = view
        .race
        .as_ref()
        .and_then(|race| ctx.races.races_data.get(race))
        .map(|data| data.unit_image(unit_type));

    SlotView {
        icon,
        tint: tint(available),
        bg: usable_bg(available),
        border: theme::BORDER_SOFT,
        struck: view.spawn_building.is_some() && !available,
        click: view
            .spawn_building
            .filter(|_| available)
            .map(|(pos, _, _)| SlotClick::Spawn(pos, unit_type)),
    }
}

fn helper_icon(races: &UiConfig, race: &PlayerRace, kind: SlotKind) -> Option<Handle<Image>> {
    let data = races.races_data.get(race)?;
    match kind {
        SlotKind::Gather => Some(data.helper_gather_image()),
        SlotKind::Build(building) => data.building_image(building),
        _ => None,
    }
}

fn tint(active: bool) -> Color {
    if active { ICON_TINT } else { LOCKED_TINT }
}

fn usable_bg(active: bool) -> Color {
    if active {
        theme::SLOT_BG
    } else {
        EMPTY_SLOT_BG
    }
}
