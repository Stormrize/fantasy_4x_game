use bevy::math::IVec2;

use crate::game::game_logic_plugin::action::action_systems::{ActionCtx, tile};
use crate::game::game_logic_plugin::components::TileLayer;
use crate::world::components::GameMode;
use crate::world::ui_and_graphic_resources::in_game_ui::sidebar::{SidebarSection, UnitTab};

/// shows information about entity
pub fn info_entity(ctx: &mut ActionCtx, pos: IVec2, layer: TileLayer) {
    let Some(section) = SidebarSection::from_layer(layer) else {
        return;
    };
    let Some((x, y)) = tile(pos, ctx.terrain.size) else {
        return;
    };

    let selectable = match layer {
        TileLayer::Building => is_own_building(ctx, x, y),
        TileLayer::Unit => is_own_unit(ctx, x, y),
        TileLayer::Resource => ctx.resource_map.is_some(x, y),
        _ => true,
    };
    if !selectable {
        return;
    }

    if matches!(layer, TileLayer::Building | TileLayer::Unit)
        && matches!(ctx.turn_manager.game_mode, GameMode::Online)
    {
        // TODO: send http request
    }

    toggle_in_sidebar(ctx, IVec2::new(x as i32, y as i32), layer, section);
}

fn is_own_building(ctx: &ActionCtx, x: usize, y: usize) -> bool {
    ctx.buildings_map
        .get(x, y)
        .and_then(|e| ctx.buildings.get(e).ok())
        .is_some_and(|(id, ..)| {
            ctx.turn_manager
                .current_player
                .is_some_and(|current| *id == current.id)
        })
}

fn is_own_unit(ctx: &ActionCtx, x: usize, y: usize) -> bool {
    ctx.units_map
        .get(x, y)
        .and_then(|e| ctx.all_units.get(e).ok())
        .is_some_and(|id| {
            ctx.turn_manager
                .current_player
                .is_some_and(|current| *id == current.id)
        })
}

fn toggle_in_sidebar(ctx: &mut ActionCtx, pos: IVec2, layer: TileLayer, section: SidebarSection) {
    if ctx.sidebar_selection.toggle(pos, layer) {
        ctx.hud_ui_state.sidebar_open = true;
        if layer == TileLayer::Unit {
            ctx.sidebar_view.unit_tab = UnitTab::Builder;
        }
        ctx.sidebar_view.open_only(section);
    } else {
        ctx.hud_ui_state.sidebar_open = false;
        ctx.sidebar_view.set_open(section, false);
    }
}
