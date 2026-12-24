// The script extracts the pinned inspector writer and NumericValue verbatim,
// adapting only the downcast from PartialReflect to std::any::Any.
use std::any::Any;
use std::io::{self, Write};
include!("../.blood/reference/inspector_writer.rs");

fn main() -> io::Result<()> {
    let mut out = io::BufWriter::new(io::stdout().lock());
    let mut state = 77u64;
    let edges = [
        0, 1, -1, 127, 128, -128, -129, 255, 256, 32767, 32768, -32768, -32769, 65535, 65536,
        i32::MAX as i64, i32::MIN as i64, i32::MAX as i64 + 1, i32::MIN as i64 - 1,
        u32::MAX as i64, u32::MAX as i64 + 1, (1 << 53) + 1, i64::MAX, i64::MIN,
    ];
    for i in 0..256 {
        state = state.wrapping_mul(6364136223846793005).wrapping_add(1);
        let int = edges.get(i).copied().unwrap_or(state as i64);
        let real = match i {
            24 => f64::NAN,
            25 => f64::NEG_INFINITY,
            26 => f64::INFINITY,
            27 => -0.,
            28 => 18446744073709551616.,
            29 => 18446744073709549568.,
            30 => 0.125,
            31 => -0.125,
            32.. => f64::from_bits(state),
            _ => int as f64,
        };
        for (kind, bits, number) in [
            (0u8, (real as f32).to_bits() as u64, NumericValue::F32(real as f32)),
            (1, real.to_bits(), NumericValue::F64(real)),
            (2, int as i32 as u32 as u64, NumericValue::I32(int as i32)),
            (3, int as u64, NumericValue::I64(int)),
        ] {
            out.write_all(&[kind])?;
            out.write_all(&bits.to_le_bytes())?;
            macro_rules! check {
                ($($t:ty),*) => {$({
                    let mut field = <$t>::default();
                    let result = write_number_field(&mut field, number);
                    out.write_all(&[match result {
                        FieldWrite::Written => 1,
                        FieldWrite::Unchanged => 2,
                        FieldWrite::Rejected => 3,
                    }])?;
                    let bytes = field.to_le_bytes();
                    out.write_all(&bytes)?;
                    out.write_all(&[0; 8][bytes.len()..])?;
                })*};
            }
            check!(u8, u16, u32, u64, i8, i16, i32, i64, f32, f64);
        }
    }
    out.flush()
}
