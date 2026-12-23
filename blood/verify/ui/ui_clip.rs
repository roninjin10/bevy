//! Compile the engine's clipper directly. Only its input records are local.
extern crate glam as bevy_math;
extern crate self as bevy_ui;
use glam::{Affine2, Vec2, vec2};
use std::io::{self, Write};

pub struct Rect {
    min: Vec2,
    max: Vec2,
}
pub struct CalculatedClipRect {
    rect: Rect,
    world_to_clip_local: Affine2,
}
pub struct CalculatedClip(Vec<CalculatedClipRect>);
impl CalculatedClip {
    fn rects(&self) -> Option<&[CalculatedClipRect]> {
        Some(&self.0)
    }
}

#[path = "../../../crates/bevy_ui_render/src/clipping.rs"]
mod clipping;

fn main() -> io::Result<()> {
    let mut out = io::BufWriter::new(io::stdout().lock());
    let quad = [
        (vec2(-10., -8.), Vec2::ZERO),
        (vec2(10., -8.), Vec2::X),
        (vec2(10., 8.), Vec2::ONE),
        (vec2(-10., 8.), Vec2::Y),
    ];
    for i in 0usize..4096 {
        let mut clip = CalculatedClip(vec![]);
        for j in 0..1 + i % 4 {
            let k = i / 4 + 37 * j;
            let x = (k % 25) as f32 - 12.;
            let y = (k / 25 % 19) as f32 - 9.;
            let s = (k % 7) as f32 * 0.25 - 0.75;
            let h = if k % 5 == 0 { f32::INFINITY } else { 7. };
            clip.0.push(CalculatedClipRect {
                rect: Rect {
                    min: vec2(-6., -h),
                    max: vec2(6., h),
                },
                world_to_clip_local: Affine2::from_cols(vec2(1., s), vec2(-s, 1.), vec2(x, y)),
            });
        }
        let polygon = clipping::clip_polygon(Some(&clip), &quad, Vec2::lerp);
        out.write_all(&(polygon.len() as u32).to_le_bytes())?;
        for (p, uv) in polygon {
            for f in [p.x, p.y, uv.x, uv.y] {
                out.write_all(&f.to_le_bytes())?;
            }
        }
    }
    out.flush()
}
