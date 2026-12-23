use bevy_math::{Rect, Vec2};
use std::io::{self, Write};

include!("../../.blood/reference/text_scroll_types.rs");

fn main() -> io::Result<()> {
    let mut out = io::BufWriter::new(io::stdout().lock());
    let modes = [
        LineBreak::WordBoundary,
        LineBreak::AnyCharacter,
        LineBreak::WordOrCharacter,
        LineBreak::NoWrap,
    ];
    for i in 0..16384u32 {
        let bits = i.wrapping_mul(2654435769);
        let x = (bits & 255) as f32;
        let y = ((bits >> 8) & 255) as f32;
        let size = Vec2::new(((bits >> 16) & 255) as f32, (bits >> 24) as f32);
        let extent = Vec2::new(177.5, 240.);
        let mut view = TextViewport {
            offset: Vec2::new(35.75, 56.25),
            size,
        };
        let mut bottom = 0.;
        let mut lines = Vec::new();
        for j in 0..(i % 19) {
            let min = bottom;
            bottom += 8.25 + ((i + 5 * j) % 17) as f32;
            lines.push(TextLineYBounds { min, max: bottom });
        }
        view.scroll_by(Vec2::new(x - 85., y - 91.), extent);
        let by = view.offset;
        view.scroll_to(Vec2::new(y, x), extent);
        let to = view.offset;
        view.scroll_by_lines((i % 101) as f32 / 8. - 6.25, extent, lines.iter().copied());
        let scrolled = view.offset;
        let caret = Rect::new(x, y, x + 9., y + (i % 38) as f32);
        let margin = Vec2::new((i % 13) as f32 - 3., (i % 11) as f32 - 1.) / 16.;
        view.reveal_caret(caret, extent, margin, lines);
        let width = scrollable_text_layout_width(
            modes[(i % 4) as usize],
            extent.x,
            size.x,
            (i & 8 == 0).then_some(caret),
        );
        for field in [
            by.x,
            by.y,
            to.x,
            to.y,
            scrolled.x,
            scrolled.y,
            view.offset.x,
            view.offset.y,
            width,
        ] {
            out.write_all(&field.to_le_bytes())?;
        }
    }
    out.flush()
}
