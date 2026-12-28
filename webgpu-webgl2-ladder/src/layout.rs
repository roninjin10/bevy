//! Renderer-independent scene layout. Everything is a pure function of the load
//! and the frame index, so both backends are asked to draw exactly the same thing.

/// Half extents of the visible area at the plane the scene sits on, in world units.
pub const HALF_W: f32 = 16.0;
pub const HALF_H: f32 = 9.0;

/// Columns and rows of a roughly square-celled 16:9 grid holding at least `n` cells.
pub fn grid(n: u32) -> (u32, u32) {
    let n = n.max(1);
    let cols = ((n as f32 * HALF_W / HALF_H).sqrt().ceil() as u32).max(1);
    (cols, n.div_ceil(cols))
}

/// Centre of cell `i` and the cell size. Total covered area does not depend on `n`,
/// so the cube axis scales object count rather than fill.
pub fn cube_cell(i: u32, n: u32) -> ([f32; 2], f32) {
    let (cols, rows) = grid(n);
    let (cw, ch) = (2.0 * HALF_W / cols as f32, 2.0 * HALF_H / rows as f32);
    let (c, r) = (i % cols, i / cols);
    (
        [
            -HALF_W + (c as f32 + 0.5) * cw,
            -HALF_H + (r as f32 + 0.5) * ch,
        ],
        cw.min(ch),
    )
}

/// Rotation angles of cube `i` at `frame`.
pub fn cube_angles(i: u32, frame: u32) -> [f32; 2] {
    let phase = (i % 97) as f32 * 0.37;
    [
        phase + frame as f32 * 0.021,
        phase * 1.7 + frame as f32 * 0.013,
    ]
}

/// Position of light `i` at `frame`: an R2 low-discrepancy point plus a small orbit.
/// The first `k` lights are the same whatever the total, so rungs are nested.
pub fn light_xy(i: u32, frame: u32) -> [f32; 2] {
    let u = (0.5 + i as f64 * 0.754_877_666_246_692_7).fract() as f32;
    let v = (0.5 + i as f64 * 0.569_840_290_998_053_2).fract() as f32;
    let (s, c) = (i as f32 + frame as f32 * 0.03).sin_cos();
    [
        (u * 2.0 - 1.0) * HALF_W + c * 0.5,
        (v * 2.0 - 1.0) * HALF_H + s * 0.5,
    ]
}

/// Hue in degrees of light `i`.
pub fn light_hue(i: u32) -> f32 {
    (i as f32 * 137.508) % 360.0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn grid_holds_every_cube_inside_the_view() {
        for n in [1, 2, 7, 400, 1_000, 12_345, 100_000] {
            let (cols, rows) = grid(n);
            assert!(cols * rows >= n);
            for i in [0, n / 2, n - 1] {
                let ([x, y], size) = cube_cell(i, n);
                assert!(x.abs() < HALF_W && y.abs() < HALF_H && size > 0.0);
            }
        }
    }

    #[test]
    fn covered_area_is_independent_of_count() {
        let area = |n: u32| n as f32 * cube_cell(0, n).1.powi(2);
        assert!((area(1_000) / area(50_000) - 1.0).abs() < 0.1);
    }

    #[test]
    fn cubes_do_not_share_a_cell() {
        let cells: std::collections::HashSet<_> = (0..5_000)
            .map(|i| cube_cell(i, 5_000).0.map(f32::to_bits))
            .collect();
        assert_eq!(cells.len(), 5_000);
    }

    #[test]
    fn animation_moves_but_is_reproducible() {
        assert_ne!(cube_angles(3, 0), cube_angles(3, 60));
        assert_eq!(light_xy(9, 60), light_xy(9, 60));
        assert_ne!(light_xy(9, 0), light_xy(9, 60));
        for i in 0..2_000 {
            let [x, y] = light_xy(i, 60);
            assert!(x.abs() <= HALF_W + 0.5 && y.abs() <= HALF_H + 0.5);
        }
    }
}
