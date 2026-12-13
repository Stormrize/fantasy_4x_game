use bevy::math::IVec2;

use crate::game::game_logic_plugin::action::action_systems::{ActionCtx, tile};
use crate::game::game_logic_plugin::components::TileLayer;
use crate::world::components::GameMode;
use crate::world::game_resources::data::resource::ResourceType;
use crate::world::ui_and_graphic_resources::in_game_ui::glossary_state::GlossaryNode;

/// Inspects the cell and reveals the matching codex entry.
///
/// The first press selects the cell, opens the sidebar and reveals the entry
/// describing what the cell contains. Pressing Alt again on the same cell
/// clears the selection and closes the sidebar.
pub fn info_entity(ctx: &mut ActionCtx, pos: IVec2, layer: TileLayer) {
    let Some((x, y)) = tile(pos, ctx.terrain.size) else {
        return;
    };

    if matches!(layer, TileLayer::Building | TileLayer::Unit)
        && matches!(ctx.turn_manager.game_mode, GameMode::Online)
    {
        // TODO: send http request
    }

    let node = glossary_node(ctx, x, y, layer);
    let active = ctx
        .glossary
        .toggle_inspected(IVec2::new(x as i32, y as i32), layer);

    if active && let Some(node) = node {
        ctx.glossary.reveal(node);
    }
    ctx.hud_ui_state.sidebar_open = active;
}

/// Maps the content of a map cell to the codex entry that describes it.
fn glossary_node(ctx: &ActionCtx, x: usize, y: usize, layer: TileLayer) -> Option<GlossaryNode> {
    match layer {
        TileLayer::Unit => {
            let entity = ctx.units_map.get(x, y)?;
            let (race, unit_type) = ctx.unit_meta.get(entity).ok()?;
            Some(GlossaryNode::Unit(race.clone(), *unit_type))
        }
        TileLayer::Building => {
            let entity = ctx.buildings_map.get(x, y)?;
            let (_, race, building_type, ..) = ctx.buildings.get(entity).ok()?;
            Some(GlossaryNode::Building(race.clone(), *building_type))
        }
        TileLayer::Resource => {
            let resource = ctx.resource_map.get(x, y)?;
            let race = resource.owner_race().clone();
            match resource {
                ResourceType::Common(common) => {
                    Some(GlossaryNode::CommonResource(race, common.kind))
                }
                ResourceType::Rare(rare) => Some(GlossaryNode::RareResource(race, rare.kind)),
            }
        }
        TileLayer::Terrain => {
            let (race, terrain) = match ctx.terrain.get_biome(x, y) {
                Some(biome) => (
                    Some(biome.owner_race.clone()),
                    biome.biome_type.terrain_entry(),
                ),
                None => (None, None),
            };
            Some(GlossaryNode::Terrain(race, terrain))
        }
        TileLayer::Fog => None,
    }
}
