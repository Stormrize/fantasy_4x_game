use bevy::prelude::*;

use super::CommandContext;
use super::components::{CommandLayout, CommandSlot, SkillsPanel, SlotStrike};
use super::selection::{BuildingQuery, SelectedUnitQuery, layout_for_selection};
use super::view::{CommandView, slot_view};
use crate::ui::in_game_ui::state::CombatUiState;

/// Opens or closes the panel and picks its layout.
///
/// Only does work when `AlreadySelectedTile` changed (or the panel was just
/// spawned), so it can run every frame without a run condition.
pub(crate) fn update_command_layout(
    ctx: CommandContext<'_, '_>,
    units: SelectedUnitQuery,
    buildings: BuildingQuery,
    panel: Single<&mut SkillsPanel>,
    mut layouts: Query<(&CommandLayout, &mut Node)>,
) {
    let mut panel = panel.into_inner();
    if !ctx.map.is_changed() && !panel.is_added() {
        return;
    }

    match layout_for_selection(&ctx, &units, &buildings) {
        Some(layout) => {
            if panel.layout != layout {
                panel.layout = layout;
            }
            if !panel.open {
                panel.open = true;
            }
            for (kind, mut node) in &mut layouts {
                let wanted = if *kind == layout {
                    Display::Flex
                } else {
                    Display::None
                };
                set_display(&mut node, wanted);
            }
        }
        None => {
            if panel.open {
                panel.open = false;
            }
        }
    }
}

/// Keeps every icon, tint, strike and click target in sync with the selection.
/// Skipped while the panel is closed, so the content stays put during the exit
/// animation.
pub(crate) fn sync_command_buttons(
    ctx: CommandContext<'_, '_>,
    units: SelectedUnitQuery,
    buildings: BuildingQuery,
    panel: Single<&SkillsPanel>,
    mut combat_ui: ResMut<CombatUiState>,
    mut slots: Query<(
        &mut CommandSlot,
        &mut ImageNode,
        &mut BackgroundColor,
        &mut BorderColor,
    )>,
    mut strikes: Query<&mut Node, With<SlotStrike>>,
) {
    if !panel.open {
        return;
    }

    let view = CommandView::new(&ctx, &units, &buildings);

    // Never keep an unlocked-elsewhere skill armed for a lower-level unit.
    if !view.skill_still_armable(combat_ui.armed_skill) {
        combat_ui.armed_skill = 0;
    }
    let armed_skill = combat_ui.armed_skill;

    for (mut slot, mut image, mut background, mut border) in &mut slots {
        let look = slot_view(slot.kind, &view, &ctx, armed_skill);

        apply_icon(&mut image, look.icon, look.tint);
        if background.0 != look.bg {
            background.0 = look.bg;
        }
        if border.top != look.border {
            *border = BorderColor::all(look.border);
        }
        if slot.click != look.click {
            slot.click = look.click;
        }

        if let Ok(mut strike) = strikes.get_mut(slot.strike) {
            let wanted = if look.struck {
                Display::Flex
            } else {
                Display::None
            };
            set_display(&mut strike, wanted);
        }
    }
}

fn set_display(node: &mut Node, wanted: Display) {
    if node.display != wanted {
        node.display = wanted;
    }
}

fn apply_icon(image: &mut ImageNode, icon: Option<Handle<Image>>, tint: Color) {
    let handle = icon.unwrap_or_default();
    if image.image != handle {
        image.image = handle;
    }
    if image.color != tint {
        image.color = tint;
    }
}
