//! Compare both axes with Bevy's pointer clamp, length constraints and size changes.
use glam::Vec2;
use std::io::{self, Write};
#[derive(Clone, Copy)]
enum Val {
    Auto,
    Px(f32),
}
include!("../../.blood/reference/dialog.rs");
fn main() -> io::Result<()> {
    let mut out = io::BufWriter::new(io::stdout().lock());
    for i in 0..8192u32 {
        let start = Vec2::new(
            (i * 151 % 1729) as f32 * 0.25 - 4.,
            (i * 223 % 1201) as f32 * 0.5 - 8.,
        );
        let delta = Vec2::new(
            (i * 67 % 1717) as f32 * 0.5 - 450.,
            (i * 43 % 901) as f32 - 400.,
        );
        let bounds = Vec2::new((i * 7 % 700) as f32, (i * 941 % 915) as f32);
        let offset = clamped_pointer_offset(start, delta, bounds);
        let floor = (i * 23 % 200) as f32 * 0.5;
        let min = if i % 4 < 2 {
            Val::Auto
        } else {
            Val::Px((i * 13 % 303) as f32)
        };
        let max = if i % 4 % 2 == 0 {
            Val::Auto
        } else {
            Val::Px((i * 11 % 427) as f32)
        };
        let (lo, hi) = length_bounds(floor, min, max);
        let (size, shift) = resized(
            (i % 3) as i32 - 1,
            (i * 73 % 777) as f32 * 0.5,
            offset.x,
            lo,
            hi,
        );
        for f in [offset.x, offset.y, size, shift] {
            out.write_all(&f.to_le_bytes())?;
        }
    }
    out.flush()
}
