//! Only ECS metadata and the mismatched-format warning are stripped.
include!("../../.blood/reference/numeric.rs");

use std::io::{self, Write};
fn main() -> io::Result<()> {
    let mut out = io::BufWriter::new(io::stdout().lock());
    for i in 0..8192u64 {
        let (fmt, range) = match i % 4 {
            0 => (NumericFormat::F32, NumericRange::F32(-61.0..=82.0)),
            1 => (NumericFormat::F64, NumericRange::F64(-61.0..=82.0)),
            2 => (NumericFormat::I32, NumericRange::I32(-61..=82)),
            _ => (NumericFormat::I64, NumericRange::I64(-61..=82)),
        };
        let x = ((i * 2243) % 65537) as f64 / 7.0 - 3145.0;
        let scalar = ((i * 313) % 527) as f64 / 8.0 - 33.0;
        let value = NumericValue::from_f64(x, fmt);
        for item in [
            value,
            value.offset_by(scalar),
            value.scale_by(scalar),
            range.clamp(value),
            range.wrap(value),
        ] {
            out.write_all(&item.as_f64().to_le_bytes())?;
        }
        out.write_all(&range.thumb_position(value).to_le_bytes())?;
        let mut record = [0u8; 52];
        let label = value.to_string();
        assert_eq!(
            NumericValue::parse_from(&label, value.format()).unwrap(),
            value
        );
        record[0] = label.len() as u8;
        record[1..1 + label.len()].copy_from_slice(label.as_bytes());
        out.write_all(&record)?;
    }
    // Probe both neighbors of each exact decimal midpoint. The last
    // place is beyond binary32 precision and generally beyond f64 too.
    for i in 0..512u32 {
        let raw = match i {
            0 => 0,
            1 => 0x007fffff,
            2 => 0x7f7fffff,
            _ => ((i % 255) << 23) | (i.wrapping_mul(2246822519) & 0x007fffff),
        };
        let lo = f32::from_bits(raw) as f64;
        let hi = if raw == 0x7f7fffff {
            2f64.powi(128)
        } else {
            f32::from_bits(raw + 1) as f64
        };
        let midpoint = format!("{:.151}", (lo + hi) * 0.5);
        for side in [-1, 0, 1] {
            let mut bytes = midpoint.clone().into_bytes();
            if side < 0 {
                for c in bytes.iter_mut().rev() {
                    if *c == b'.' {
                        continue;
                    }
                    if *c != b'0' {
                        *c -= 1;
                        break;
                    }
                    *c = b'9';
                }
            } else if side > 0 {
                *bytes.last_mut().unwrap() += 1;
            }
            if i % 2 == 1 {
                bytes.insert(0, b'-');
            }
            let label = std::str::from_utf8(&bytes).unwrap();
            let NumericValue::F32(expected) =
                NumericValue::parse_from(label, NumericFormat::F32).unwrap()
            else {
                unreachable!()
            };
            let mut record = [0u8; 200];
            record[..4].copy_from_slice(&expected.to_le_bytes());
            record[4] = bytes.len().try_into().unwrap();
            record[5..5 + bytes.len()].copy_from_slice(&bytes);
            out.write_all(&record)?;
        }
    }
    out.flush()
}
