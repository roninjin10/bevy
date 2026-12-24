//! Compare page adjustments and physical placement with the pinned scrollbar helpers.
use std::io::{self, Write};
include!("../../.blood/reference/scrollbar.rs");
fn main() -> io::Result<()> {
    let mut out = io::BufWriter::new(io::stdout().lock());
    for i in 0..8192u32 {
        let content = (i * 113 % 809) as f32 * 0.75;
        let visible = (i * 79 % 431) as f32 * 0.5;
        let track = (i * 17 % 199) as f32 * 0.25;
        let minimum = (i * 53 % 111) as f32 * 0.25;
        let mut offset = (i * 7 % 1341) as f32 * 0.5 - 75.0;
        let (length, position) = size_and_pos(content, visible, track, minimum, offset);
        let click = if i % 17 == 0 {
            offset
        } else {
            (i * 97 % 429) as f32
        };
        adjust_scroll_pos(&mut offset, click, visible, (content - visible).max(0.));
        let start = (i * 29 % 987) as f32 * 0.5 - 225.;
        let from = (i * 11 % 39) as f32 - 35.;
        let reveal = nearest_delta(start, start + minimum * 5., from, from + visible);
        for result in [length, position, offset, reveal] {
            out.write_all(&result.to_le_bytes())?;
        }
    }
    out.flush()
}
