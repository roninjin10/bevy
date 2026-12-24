//! Execute Bevy UI's accessibility bounds and relative transform calculations.
use glam::{Affine2, Vec2};
use std::io::{self, Write};

struct Global(Affine2);
impl std::ops::Deref for Global {
    type Target = Affine2;
    fn deref(&self) -> &Affine2 {
        &self.0
    }
}
impl Global {
    fn affine(&self) -> Affine2 {
        self.0
    }
}
struct Node {
    size: Vec2,
}
struct Rect([f64; 4]);
impl Rect {
    fn new(x: f64, y: f64, r: f64, b: f64) -> Self {
        Self([x, y, r, b])
    }
}
struct Affine([f64; 6]);
impl Affine {
    fn new(value: [f64; 6]) -> Self {
        Self(value)
    }
}
#[derive(Default)]
struct Record {
    bounds: [f64; 4],
    transform: Option<[f64; 6]>,
}
impl Record {
    fn set_transform(&mut self, value: Affine) {
        self.transform = Some(value.0);
    }
    fn clear_transform(&mut self) {
        self.transform = None;
    }
    fn set_bounds(&mut self, rect: Rect) {
        self.bounds = rect.0;
    }
}
include!("../../.blood/reference/accessibility.rs");

fn main() -> io::Result<()> {
    let mut out = io::BufWriter::new(io::stdout().lock());
    for i in 0..4096u32 {
        let size = Vec2::new((i * 71 % 241) as f32 * 0.25, (i * 131 % 351) as f32 * 0.75);
        let origin = Vec2::new(i as f32 - 82., -48.);
        let x = match i % 8 {
            0 => 0.,
            1 => f32::NAN,
            2 => f32::from_bits(1),
            3 => -1.,
            _ => 2.,
        };
        let p = Affine2::from_cols(Vec2::new(x, 0.), Vec2::new(0.25, 0.5), origin);
        let t = Affine2::from_cols(Vec2::new(0., 1.), Vec2::new(-1., 0.), size);
        let mut record = Record::default();
        sync(
            &mut record,
            Node { size },
            Global(if i % 17 == 0 { p } else { t }),
            (i % 5 != 0).then_some(Global(p)),
        );
        for value in record
            .bounds
            .into_iter()
            .chain(record.transform.unwrap_or_default())
        {
            out.write_all(&(value as f32).to_le_bytes())?;
        }
    }
    out.flush()
}
