//! Sample exact binary fractions and rotations from Bevy's math crate.
use bevy_math::{Rect, Rot2, Vec2};
use std::io::{self, Write};

fn main() -> io::Result<()> {
    let mut out = io::stdout().lock();
    let mut state = 4201u32;
    let mut sample = || {
        state = state.wrapping_mul(1664525).wrapping_add(1013904223);
        (state as i16) as f32 / 128.0
    };
    for _ in 0..2048 {
        let inputs: [f32; 11] = std::array::from_fn(|_| sample());
        for f in inputs {
            out.write_all(&f.to_le_bytes())?;
        }
        let [x0, y0, x1, y1, x2, y2, x3, y3, d, a, b] = inputs;
        let r = Rect::new(x0, y0, x1, y1);
        let s = Rect::new(x2, y2, x3, y3);
        for rect in [r.union(s), r.intersect(s), r.inflate(d)] {
            for f in [rect.min.x, rect.min.y, rect.max.x, rect.max.y] {
                out.write_all(&f.to_le_bytes())?;
            }
        }
        let start = Rot2::degrees(a);
        let end = Rot2::degrees(b);
        for rotation in [start, end, start * end, start.slerp(end, 0.25)] {
            let v = rotation * Vec2::X;
            out.write_all(&v.x.to_le_bytes())?;
            out.write_all(&v.y.to_le_bytes())?;
        }
    }
    Ok(())
}
