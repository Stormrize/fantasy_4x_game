use crate::world::components::{Id, PlayerRace};

mod fps_mainland_generation;
mod ideal_grid_positioning;

#[derive(Debug, Clone, Copy)]
pub struct CapitalCoord(pub usize, pub usize);

pub struct CapitalsPos {
    pub data: Vec<((Id, PlayerRace), CapitalCoord)>,
}

pub struct PlayerInfluenceCell {
    pub id: Id,
    pub player_race: PlayerRace,
    pub capital: CapitalCoord,
    pub tile_indices: Vec<usize>,
}

pub struct PlayerInfluenceMap {
    pub cells: Vec<PlayerInfluenceCell>,
}
