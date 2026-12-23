//! Exercise the original frame limiter directly, including prior overshoot.
use std::io::{self, Write};
use std::sync::atomic::{AtomicUsize, Ordering};
include!("../.blood/reference/limiter.rs");

fn main() -> io::Result<()> {
    let mut out = io::BufWriter::new(io::stdout().lock());
    for i in 0..512u64 {
        let mut limiter = RenderAssetBytesPerFrameLimiter {
            bytes_written: AtomicUsize::new((i % 19) as usize),
            max_bytes: (i % 13 != 0).then_some((i % 113) as usize),
        };
        for j in 0..32u64 {
            let size = ((i * 17 + j * 7) % 41) as usize;
            if j % 9 == 8 {
                limiter.reset();
            }
            if j % 5 == 1 {
                limiter.write_bytes(size);
            }
            let available = limiter.available_bytes(size);
            for value in [
                available as u64,
                limiter.bytes_written.load(Ordering::Relaxed) as u64,
                limiter.exhausted() as u64,
            ] {
                out.write_all(&value.to_le_bytes())?;
            }
        }
    }
    out.flush()
}
