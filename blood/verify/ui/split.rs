//! Exercise the proposed_sizes method from the pinned widget.
include!("../../.blood/reference/split.rs");
use std::io::{self, Write};
fn main() -> io::Result<()> {
    let mut out = io::BufWriter::new(io::stdout().lock());
    for i in 0..8192u32 {
        let left = ((i * 17) % 401) as f32 * 0.25;
        let right = ((i * 13) % 241) as f32 * 0.75;
        let drag = SplitPaneDragState {
            dragging: true,
            start_sizes: vec![
                0.5,
                (i % 37) as f32 * 0.25,
                0.0,
                (i % 53) as f32 * 0.125,
                6.0,
            ],
            before: 1,
            after: 3,
            before_px: left,
            pair_px: left + right,
            min_delta: (i % 51) as f32 - left,
            max_delta: right - (i % 31) as f32,
        };
        let distance = ((i * 23) % 479) as f32 * 0.75 - 180.0;
        for value in drag.proposed_sizes(distance) {
            out.write_all(&value.to_le_bytes())?;
        }
    }
    out.flush()
}
