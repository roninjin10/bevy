//! Exercise the original units, decimal formatting and label fitting algorithms.
include!("../../.blood/reference/numeric.rs");
include!("../../.blood/reference/units_types.rs");

fn main() -> std::io::Result<()> {
    use std::io::{self, Write};
    let mut out = io::BufWriter::new(io::stdout().lock());
    let units: [&dyn UnitsFormat; 5] = [&Dimensionless, &LengthMeters, &TimeSeconds, &AngleDegrees, &RatioPercent];
    for i in 0..4096_u64 {
        let unit = units[(i % 5) as usize];
        let fmt = match i / 5 % 4 {
            0 => NumericFormat::F32,
            1 => NumericFormat::F64,
            2 => NumericFormat::I32,
            _ => NumericFormat::I64,
        };
        let x = ((i * 827 % 65537) as f64 - 32768.0) / 7.0;
        let scale = [1.0, 1e-9, 1e13, 1e-3, 1e-5, 1e-2, 1e3][(i / 20 % 7) as usize];
        let value = NumericValue::from_f64(x * scale, fmt);
        let full = format_value(unit, value, false);
        let edit = format_value(unit, value, true);
        let short = fit_number_text(&full, |s| s.chars().count() <= (i % 19) as usize);
        let parsed = parse_value(unit, &edit, fmt).unwrap();
        for text in [&full, &edit, &short] {
            let mut record = [0u8; 40];
            record[0] = text.len() as u8;
            record[1..1+text.len()].copy_from_slice(text.as_bytes());
            out.write_all(&record)?;
        }
        out.write_all(&parsed.as_f64().to_le_bytes())?;
    }
    out.flush()
}
