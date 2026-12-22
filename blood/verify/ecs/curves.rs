use bevy_color::{ColorCurve, ColorToComponents, Hsla};
use bevy_curve::{
    cores::{
        even_interp, uneven_interp, ChunkedUnevenCore, EvenCore, InterpolationDatum, UnevenCore,
    },
    Curve, Interval,
};
use std::io::{self, Write};

fn indices(out: &mut impl Write, datum: InterpolationDatum<usize>) -> io::Result<()> {
    let (kind, a, b, t) = match datum {
        InterpolationDatum::LeftTail(i) => (0, i, i, 0.),
        InterpolationDatum::RightTail(i) => (1, i, i, 0.),
        InterpolationDatum::Exact(i) => (2, i, i, 0.),
        InterpolationDatum::Between(i, j, t) => (3, i, j, t),
    };
    out.write_all(&[kind, a as u8, b as u8])?;
    out.write_all(&t.to_le_bytes())
}

fn main() -> io::Result<()> {
    let mut out = io::stdout().lock();
    let interval = Interval::new(-1.0, 3.0).unwrap();
    let even = EvenCore::new(interval, [2., 7., 4., -3., 8.]).unwrap();
    let uneven =
        UnevenCore::new([(3., 8.), (0.25, 7.), (-1., 2.), (1.75, 4.), (2.5, -3.)]).unwrap();
    let chunk = ChunkedUnevenCore::new([3., 0.25, -1., 1.75, 2.5], 0u8..15, 3).unwrap();
    let gradient = ColorCurve::new([
        Hsla::new(350., 0.2, 0.3, 0.),
        Hsla::new(10., 0.8, 0.5, 1.),
        Hsla::new(190., 0.4, 0.9, 0.25),
    ])
    .unwrap();
    let blend = |a: &f32, b: &f32, t: f32| a + (b - a) * t;
    let mut rng = 0x9354ea87u32;
    for i in 0..4096 {
        rng = rng.wrapping_mul(1664525).wrapping_add(1013904223);
        let t = if i < 33 {
            i as f32 * 0.25 - 3.
        } else {
            (rng >> 8) as f32 / 3_000_000. - 1.5
        };
        out.write_all(&t.to_le_bytes())?;
        indices(&mut out, even_interp(interval, 5, t))?;
        indices(&mut out, uneven_interp(&uneven.times, t))?;
        for sample in [even.sample_with(t, blend), uneven.sample_with(t, blend)] {
            out.write_all(&sample.to_le_bytes())?;
        }
        let (lo, hi) = match chunk.sample_interp(t) {
            InterpolationDatum::LeftTail(a)
            | InterpolationDatum::RightTail(a)
            | InterpolationDatum::Exact(a) => (a, a),
            InterpolationDatum::Between(a, b, _) => (a, b),
        };
        out.write_all(&[lo[0], hi[2], gradient.sample(t).is_some() as u8])?;
        for v in gradient.sample_clamped(t).to_f32_array() {
            out.write_all(&v.to_le_bytes())?;
        }
    }
    Ok(())
}
