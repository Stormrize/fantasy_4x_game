use bevy::prelude::{MessageReader, MessageWriter, Res};

use crate::world::components::*;
use crate::world::events::action_messages::TileClickedEvent;
use crate::world::events::action_messages::{Action, Clear, Cycle, NewTile};
use crate::world::game_configs::GameLogicConfig;
use crate::world::game_resources::WorldMaps;

#[allow(clippy::too_many_arguments)]
pub fn route_selection(
    world_maps: WorldMaps,
    config: Res<GameLogicConfig>,
    already_selected_tile: Res<AlreadySelectedTile>,
    mut tile_clicked: MessageReader<TileClickedEvent>,
    mut actions: MessageWriter<Action>,
    mut cycle: MessageWriter<Cycle>,
    mut new_tile: MessageWriter<NewTile>,
    mut clear: MessageWriter<Clear>,
) {
    for click in tile_clicked.read() {
        let clicked_pos = click.pos;

        if clicked_pos.x < 0
            || clicked_pos.y < 0
            || clicked_pos.x >= config.terrain_size as i32
            || clicked_pos.y >= config.terrain_size as i32
        {
            clear.write(Clear);
            continue;
        }

        let tile_content = TileContent::from_world(
            world_maps
                .units
                .is_some(clicked_pos.x as usize, clicked_pos.y as usize),
            world_maps
                .buildings
                .is_some(clicked_pos.x as usize, clicked_pos.y as usize),
            world_maps
                .bosses
                .is_some(clicked_pos.x as usize, clicked_pos.y as usize),
            world_maps
                .resources
                .is_some(clicked_pos.x as usize, clicked_pos.y as usize),
            !world_maps
                .fog
                .is_general_visible_player(clicked_pos.x as usize, clicked_pos.y as usize),
        );

        let just_selected_tile = JustSelectedTile {
            pos: clicked_pos,
            tile_content,
        };

        match already_selected_tile.pos {
            None => {
                new_tile.write(NewTile(just_selected_tile));
            }

            Some(selected_pos) if selected_pos == clicked_pos => {
                cycle.write(Cycle(just_selected_tile));
            }

            Some(selected_pos) => {
                // Units do not move on the world map during the combat phase;
                // orders are queued through the combat bar instead.

                let Some(layer) = already_selected_tile.layer else {
                    clear.write(Clear);
                    continue;
                };

                if !matches!(layer, TileLayer::Unit) {
                    clear.write(Clear);
                    continue;
                }

                actions.write(Action::Move {
                    unit_pos: selected_pos,
                    target_pos: clicked_pos,
                });
            }
        }
    }
}
