//! Drive Bevy's number editing helpers without installing an ECS app.
#![allow(dead_code)]
include!("../../.blood/reference/numeric.rs");
macro_rules! warn_once { ($($msg:tt)*) => {}; }
enum EditMode { Scrubbing }
trait UnitsFormat {
    fn canonical_to_display(&self, value: f64) -> f64;
    fn display_to_canonical(&self, display: f64) -> f64;
}
struct Scale(f64, f64);
impl UnitsFormat for Scale {
    fn canonical_to_display(&self, value: f64) -> f64 { value * self.0 / self.1 }
    fn display_to_canonical(&self, display: f64) -> f64 { display * self.1 / self.0 }
}
include!("../../.blood/reference/number_types.rs");

fn main() -> std::io::Result<()> {
    use std::io::{self, Write};
    let mut out = io::BufWriter::new(io::stdout().lock());
    for i in 0..16384usize {
        let (fmt, range) = match i % 4 {
            0 => (NumericFormat::F32, NumericRange::F32(-40.0..=90.0)),
            1 => (NumericFormat::F64, NumericRange::F64(-40.0..=90.0)),
            2 => (NumericFormat::I32, NumericRange::I32(-40..=90)),
            _ => (NumericFormat::I64, NumericRange::I64(-40..=90)),
        };
        let x = (i * 2539 % 32771) as f64 / 16.0 - 1024.0;
        let base = NumericValue::from_f64(x, fmt);
        let scale = match (i / 4) % 3 {
            0 => Scale(1.0, 1.0),
            1 => Scale(100.0, 1.0),
            _ => Scale(1.0, 8.0),
        };
        let step = [None, Some(0.5), Some(0.0), Some(1.0 / 3.0), Some(0.125), Some(1.0), Some(10.0), Some(0.01)][(i / 12) % 8].map(NumberInputStep);
        let precision = [None, Some(-1), Some(0), Some(2), Some(4)][(i / 96) % 5].map(NumberInputPrecision);
        let soft = (i / 480 % 2 != 0).then(|| SoftLimit(range.clone()));
        let hard = (i / 960 % 2 != 0).then_some(HardLimit(range));
        let wrap = (i / 1920 % 2 != 0).then_some(NumberInputWrap::Wrap);
        let snap = i / 3840 % 2 != 0;
        let (drag_speed, drag_precision) = drag_speed_and_precision(
            &scale, base, soft.as_ref(), precision.as_ref(), step.as_ref(), (i % 311 + 1) as f64,
        );
        let offset = (i * 787 % 5123) as f64 / 32.0 - 80.0;
        let drag = DragState {
            mode: EditMode::Scrubbing, base_value: base, drag_speed, drag_precision,
            value_offset: offset, max_distance: 5.0,
        };
        let value = drag_value_with_limits(&scale, soft.as_ref(), hard.as_ref(), precision.as_ref(),
            step.as_ref(), snap, wrap.as_ref(), &drag);
        let chevron = |inc| {
            let result = chevron_value(&scale, base, step.as_ref(), snap, precision.as_ref(), inc);
            apply_hard_limit(result, hard.as_ref(), wrap.as_ref())
        };
        for n in [drag_speed, drag_precision.map_or(-999.0, |p| p.0 as f64),
            value.as_f64(), chevron(false).as_f64(), chevron(true).as_f64()] {
            out.write_all(&n.to_le_bytes())?;
        }
    }
    out.flush()
}
