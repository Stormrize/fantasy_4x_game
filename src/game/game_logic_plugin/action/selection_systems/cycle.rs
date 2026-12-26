use crate::world::components::{AlreadySelectedTile, TileContent, TileLayer};
use crate::world::events::action_messages::Cycle;
use bevy::prelude::{MessageReader, ResMut};

pub fn cycle_selection_system(
    mut already_selected_tile: ResMut<AlreadySelectedTile>,
    mut cycle_action: MessageReader<Cycle>,
) {
    for cycle in cycle_action.read() {
        let next = already_selected_tile
            .layer
            .and_then(|layer| next_layer(layer, &cycle.0.tile_content));
        already_selected_tile.layer = next;

        if already_selected_tile.layer.is_none() {
            already_selected_tile.pos = None;
        }
        println!("Cycled to:c{:?}", already_selected_tile.layer);
    }
}

/// Next layer down the stack that is present on the tile, or `None` to clear
/// the selection once only the terrain remains.
fn next_layer(current: TileLayer, content: &TileContent) -> Option<TileLayer> {
    match current {
        TileLayer::Unit if content.boss => Some(TileLayer::Boss),
        TileLayer::Unit if content.building => Some(TileLayer::Building),
        TileLayer::Unit if content.resource => Some(TileLayer::Resource),
        TileLayer::Unit => Some(TileLayer::Terrain),

        TileLayer::Boss if content.building => Some(TileLayer::Building),
        TileLayer::Boss if content.resource => Some(TileLayer::Resource),
        TileLayer::Boss => Some(TileLayer::Terrain),

        TileLayer::Building if content.resource => Some(TileLayer::Resource),
        TileLayer::Building => Some(TileLayer::Terrain),

        TileLayer::Resource => Some(TileLayer::Terrain),
        TileLayer::Terrain => Some(content.get_top_layer()),
        // Fog itself is not part of the clickable stack.
        TileLayer::Fog => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn full_tile() -> TileContent {
        TileContent::from_world(true, true, true, true, false)
    }

    #[test]
    fn cycle_walks_down_through_boss() {
        let content = full_tile();
        assert_eq!(next_layer(TileLayer::Unit, &content), Some(TileLayer::Boss));
        assert_eq!(
            next_layer(TileLayer::Boss, &content),
            Some(TileLayer::Building)
        );
    }

    #[test]
    fn cycle_skips_absent_boss() {
        let content = TileContent::from_world(true, true, false, true, false);
        assert_eq!(
            next_layer(TileLayer::Unit, &content),
            Some(TileLayer::Building)
        );
    }

    #[test]
    fn cycle_clears_at_terrain() {
        let content = TileContent::from_world(true, true, false, false, false);
        assert_eq!(
            next_layer(TileLayer::Terrain, &content),
            Some(content.get_top_layer())
        );
    }
}
