//! Pinned placement search and arrow geometry with detached layout inputs.
use glam::Vec2;
use std::io::{self, Write};
include!("../../.blood/reference/popover.rs");
struct Popover {
    positions: Vec<PopoverPlacement>,
    window_margin: f32,
}
struct ComputedNode {
    extent: Vec2,
    inverse_scale_factor: f32,
}
impl ComputedNode {
    fn size(&self) -> Vec2 {
        self.extent
    }
}
struct Target(Vec2);
impl Target {
    fn logical_size(&self) -> Vec2 {
        self.0
    }
}
fn main() -> io::Result<()> {
    let mut out = io::BufWriter::new(io::stdout().lock());
    use PopoverAlign::*;
    use PopoverSide::*;
    for i in 0..8192u32 {
        let min = Vec2::new((i * 13 % 393) as f32 - 35., (i * 47 % 271) as f32 - 21.);
        let anchor = Rect {
            min,
            max: min + Vec2::new((i % 31) as f32, (i % 19) as f32),
        };
        let positions = (0..(1 + i / 13 % 4))
            .map(|j| PopoverPlacement {
                side: [Top, Bottom, Left, Right][((i + j) % 4) as usize],
                align: [Start, Center, End][((i / 4 + j) % 3) as usize],
                gap: ((i + j) % 13) as f32 - 3.,
            })
            .collect();
        let popover = Popover {
            positions,
            window_margin: (i % 21) as f32,
        };
        let computed = ComputedNode {
            extent: Vec2::new((i * 37 % 290) as f32, (i * 17 % 214) as f32),
            inverse_scale_factor: 1. / (1. + (i % 5) as f32 * 0.5),
        };
        let (rect, side) = place(popover, anchor, computed, Target(Vec2::new(320., 225.)));
        let arrow =
            PopoverArrowPosition::compute(rect, anchor, side, (i % 11) as f32, (i % 17) as f32);
        let center = arrow.center(rect, (i % 7) as f32);
        for f in [
            rect.min.x,
            rect.min.y,
            rect.max.x,
            rect.max.y,
            arrow.offset,
            center.x,
            center.y,
        ] {
            out.write_all(&f.to_le_bytes())?;
        }
        out.write_all(&[side as u8, arrow.edge as u8, arrow.points_at_anchor as u8])?;
    }
    out.flush()
}
