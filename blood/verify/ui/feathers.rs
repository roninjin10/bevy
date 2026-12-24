//! The label formatter is extracted from Bevy's update_slider_pos.
include!("../../.blood/reference/feathers.rs");

use std::io::{self, Write};
fn main() -> io::Result<()> {
    let mut out = io::BufWriter::new(io::stdout().lock());
    let mut seed = 0x9e3779b9u32;
    for i in 0..8192 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let v = match i {
            0 => -0.0,
            1 => f32::MAX,
            2 => f32::MIN_POSITIVE,
            3 => f32::from_bits(1),
            4 => f32::INFINITY,
            5 => f32::NEG_INFINITY,
            6 => f32::NAN,
            7 => 0.0,
            8..1024 => (i as f32 - 512.) * 0.01,
            1024..2048 => f32::from_bits((seed & 0x807fffff) | (148 << 23)),
            _ => f32::from_bits(seed),
        };
        let precision = (i % 11) - 2;
        let text = caption((v,), precision);
        let mut record = [0u8; 64];
        record[..4].copy_from_slice(&v.to_le_bytes());
        record[4] = (precision + 2) as u8;
        record[5] = text.len().try_into().unwrap();
        record[6..6 + text.len()].copy_from_slice(text.as_bytes());
        out.write_all(&record)?;
    }
    out.flush()
}
