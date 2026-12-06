//! Hexagonal grid geometry for the world map.
//!
//! Logical coordinates stay row-major (`row * size + col`), exactly like the
//! old square grid, so all map resources keep their existing API. The visual
//! and topological grid is a flat-top hex grid with odd-q offset columns:
//!
//! ```text
//! row -> world X, col -> world Z
//! x = row * 1.5R
//! z = (col + 0.5 * (row mod 2)) * sqrt(3) * R
//! ```
//!
//! `R` (the hex circumradius) is chosen so that `sqrt(3) * R == tile_size`,
//! i.e. adjacent tiles along the `col` axis are exactly `tile_size` apart.

use bevy::math::{IVec2, Quat, Vec2, Vec3};
use std::f32::consts::{FRAC_PI_2, FRAC_PI_6};

pub const SQRT_3: f32 = 1.732_050_8;

/// Axial direction of the six hex neighbours.
const AXIAL_DIRECTIONS: [(i32, i32); 6] = [(1, 0), (1, -1), (0, -1), (-1, 0), (-1, 1), (0, 1)];

/// Hex circumradius for the configured `tile_size`.
#[inline]
pub fn circumradius(tile_size: f32) -> f32 {
    tile_size / SQRT_3
}

/// Distance between adjacent hex centers along the `row`/world-X axis.
#[inline]
pub fn row_spacing(tile_size: f32) -> f32 {
    1.5 * circumradius(tile_size)
}

/// Distance between adjacent hex centers along the `col`/world-Z axis.
#[inline]
pub fn column_spacing(tile_size: f32) -> f32 {
    tile_size
}

/// World-space center of a tile: `(world_x, world_z)`.
#[inline]
pub fn tile_center(row: i32, col: i32, tile_size: f32) -> Vec2 {
    let radius = circumradius(tile_size);
    let shift = if row.rem_euclid(2) == 1 { 0.5 } else { 0.0 };

    Vec2::new(
        row as f32 * 1.5 * radius,
        (col as f32 + shift) * SQRT_3 * radius,
    )
}

/// Center of the generated map, used by the initial camera placement and as a
/// look-at target for unit models.
pub fn map_center(size: usize, tile_size: f32) -> Vec3 {
    if size == 0 {
        return Vec3::ZERO;
    }

    let last = (size - 1) as f32;
    Vec3::new(
        last * 0.5 * row_spacing(tile_size),
        0.0,
        (last * 0.5 + 0.25) * column_spacing(tile_size),
    )
}

/// Rotation that turns the built-in `RegularPolygon` (vertex at +Y in the XY
/// plane) into a flat-top hexagon lying in the XZ plane.
#[inline]
pub fn flat_top_rotation() -> Quat {
    Quat::from_rotation_y(FRAC_PI_6) * Quat::from_rotation_x(-FRAC_PI_2)
}

/// Offset `(row, col)` -> axial `(q, r)`.
#[inline]
pub fn offset_to_axial(row: i32, col: i32) -> IVec2 {
    IVec2::new(row, col - (row - row.rem_euclid(2)) / 2)
}

/// Axial `(q, r)` -> offset `(row, col)`.
#[inline]
pub fn axial_to_offset(q: i32, r: i32) -> IVec2 {
    IVec2::new(q, r + (q - q.rem_euclid(2)) / 2)
}

/// Nearest tile to a world-space `(x, z)` point.
pub fn world_to_tile(world_x: f32, world_z: f32, tile_size: f32) -> IVec2 {
    let radius = circumradius(tile_size);
    let q = (2.0 / 3.0) * world_x / radius;
    let r = (SQRT_3 / 3.0 * world_z - world_x / 3.0) / radius;

    let (q, r) = round_axial(q, r);
    axial_to_offset(q, r)
}

/// Hex (cube) distance between two offset tiles.
#[inline]
pub fn distance(a: IVec2, b: IVec2) -> u16 {
    let a = offset_to_axial(a.x, a.y);
    let b = offset_to_axial(b.x, b.y);

    let dq = a.x - b.x;
    let dr = a.y - b.y;
    let ds = -dq - dr;

    ((dq.abs() + dr.abs() + ds.abs()) / 2) as u16
}

/// The six in-bounds neighbours of a tile.
pub fn neighbors(row: usize, col: usize, size: usize) -> impl Iterator<Item = (usize, usize)> {
    let center = offset_to_axial(row as i32, col as i32);

    AXIAL_DIRECTIONS.into_iter().filter_map(move |(dq, dr)| {
        let offset = axial_to_offset(center.x + dq, center.y + dr);
        let inside = offset.x >= 0
            && offset.y >= 0
            && (offset.x as usize) < size
            && (offset.y as usize) < size;

        inside.then_some((offset.x as usize, offset.y as usize))
    })
}

/// Every tile within `radius` hex steps of `(row, col)`, including the center.
pub fn within_radius(row: i32, col: i32, radius: i32) -> impl Iterator<Item = (i32, i32)> {
    let center = offset_to_axial(row, col);
    let radius = radius.max(0);

    (-radius..=radius).flat_map(move |dq| {
        let min_dr = (-radius).max(-dq - radius);
        let max_dr = radius.min(-dq + radius);

        (min_dr..=max_dr).map(move |dr| {
            let offset = axial_to_offset(center.x + dq, center.y + dr);
            (offset.x, offset.y)
        })
    })
}

/// Rounds fractional axial coordinates to the nearest hex.
#[inline]
fn round_axial(qf: f32, rf: f32) -> (i32, i32) {
    let sf = -qf - rf;

    let mut q = qf.round();
    let mut r = rf.round();
    let s = sf.round();

    let dq = (q - qf).abs();
    let dr = (r - rf).abs();
    let ds = (s - sf).abs();

    if dq > dr && dq > ds {
        q = -r - s;
    } else if dr > ds {
        r = -q - s;
    }

    (q as i32, r as i32)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn assert_close(a: f32, b: f32) {
        assert!((a - b).abs() < 1e-4, "{a} != {b}");
    }

    #[test]
    fn tile_centers_follow_odd_q_offset() {
        let radius = circumradius(1.0);
        let center = tile_center(0, 0, 1.0);
        assert_close(center.x, 0.0);
        assert_close(center.y, 0.0);

        let next_row = tile_center(1, 0, 1.0);
        assert_close(next_row.x, 1.5 * radius);
        assert_close(next_row.y, 0.5 * SQRT_3 * radius);

        let next_col = tile_center(0, 1, 1.0);
        assert_close(next_col.x, 0.0);
        assert_close(next_col.y, SQRT_3 * radius);
    }

    #[test]
    fn world_to_tile_round_trips() {
        for row in 0..16 {
            for col in 0..16 {
                let center = tile_center(row, col, 2.5);
                let back = world_to_tile(center.x, center.y, 2.5);
                assert_eq!(back, IVec2::new(row, col), "tile ({row}, {col})");
            }
        }
    }

    #[test]
    fn every_tile_has_six_reciprocal_neighbors() {
        for row in 1..8 {
            for col in 1..8 {
                let neighbor_tiles: Vec<_> = neighbors(row, col, 10).collect();
                assert_eq!(neighbor_tiles.len(), 6, "tile ({row}, {col})");

                for (nr, nc) in neighbor_tiles {
                    let back: Vec<_> = neighbors(nr, nc, 10).collect();
                    assert!(
                        back.contains(&(row, col)),
                        "({row}, {col}) is not a neighbor of ({nr}, {nc})"
                    );
                }
            }
        }
    }

    #[test]
    fn distance_counts_hex_steps() {
        assert_eq!(distance(IVec2::new(0, 0), IVec2::new(0, 0)), 0);
        assert_eq!(distance(IVec2::new(0, 0), IVec2::new(0, 1)), 1);
        assert_eq!(distance(IVec2::new(0, 0), IVec2::new(1, 0)), 1);
        // A diagonal neighbour in the old square grid is two hex steps away.
        assert_eq!(distance(IVec2::new(0, 0), IVec2::new(1, 1)), 2);
    }

    #[test]
    fn radius_contains_center_and_six_neighbors() {
        let tiles: Vec<_> = within_radius(3, 3, 1).collect();
        assert_eq!(tiles.len(), 7);
        assert!(tiles.contains(&(3, 3)));
    }
}
