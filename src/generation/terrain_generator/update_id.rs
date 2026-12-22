#[cfg(false)]
use crate::{
    core_rust::generation::races_generation::generate_cities::BuildingMapNoBevy,
    world::components::Id, world::game_resources::terrain_map::TerrainMap, world::hex,
};
#[cfg(false)]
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
            let already_owned = self.map[index]
                .as_ref()
                .is_some_and(|biome| biome.id != Id::default());
            if already_owned {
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
                if let Some(biome) = self.map[tile_index].as_mut()
                    && biome.id == Id::default()
                {
                    biome.id = id;
                }
            }
        }
    }
}
