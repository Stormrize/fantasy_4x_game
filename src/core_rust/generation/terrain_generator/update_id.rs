use crate::{
    core_rust::generation::races_generation::generate_cities::BuildingMapNoBevy,
    world::game_resources::terrain_map::TerrainMap, world::hex,
};

impl TerrainMap {
    pub fn update_ids(&mut self, buildings: &BuildingMapNoBevy) {
        let size = self.size;
        if size == 0 {
            return;
        }

        let radius = 1;

        for (index, building) in buildings.buildings.iter().enumerate() {
            let Some(building) = building else {
                continue;
            };
            if self.map[index].id.is_some() {
                continue;
            }

            let id = building.id;
            let center_row = (index / size) as i32;
            let center_col = (index % size) as i32;

            for (row, col) in hex::within_radius(center_row, center_col, radius) {
                if row < 0 || col < 0 || row as usize >= size || col as usize >= size {
                    continue;
                }

                let tile_index = row as usize * size + col as usize;
                if self.map[tile_index].id.is_none() {
                    self.map[tile_index].id = Some(id);
                }
            }
        }
    }
}
