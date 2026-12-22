use bevy::math::IVec2;

/// Converts a position to map coordinates, `None` if it is outside the map.
pub fn tile(pos: IVec2, size: usize) -> Option<(usize, usize)> {
    let inside = pos.x >= 0 && pos.y >= 0 && (pos.x as usize) < size && (pos.y as usize) < size;
    inside.then_some((pos.x as usize, pos.y as usize))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tile_accepts_positions_inside_the_map() {
        assert_eq!(tile(IVec2::new(0, 0), 8), Some((0, 0)));
        assert_eq!(tile(IVec2::new(7, 5), 8), Some((7, 5)));
    }

    #[test]
    fn tile_rejects_positions_outside_the_map() {
        assert_eq!(tile(IVec2::new(-1, 0), 8), None);
        assert_eq!(tile(IVec2::new(0, -1), 8), None);
        assert_eq!(tile(IVec2::new(8, 0), 8), None);
        assert_eq!(tile(IVec2::new(0, 8), 8), None);
    }
}
