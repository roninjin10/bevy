//! Feed the upstream uniform header packer every offset, plus masked inputs.
include!("../.blood/reference/pack.rs");

use std::io::{self, Write};

fn main() -> io::Result<()> {
    let mut out = io::BufWriter::new(io::stdout().lock());
    for offset in 0..32768u32 {
        let points = offset * 37 % 1024;
        let spots = offset * 73 % 1024;
        let packed = pack_offset_and_counts(offset as usize, points, spots);
        out.write_all(&packed.to_le_bytes())?;
    }
    out.flush()
}
