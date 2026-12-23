use bevy_animation::{animation_curves::BlendableKeyframeCurve, gltf_curves::*};
use bevy_curve::{iterable::IterableCurve, Curve};
use bevy_math::Vec4;
use std::io::{self, Write};

fn main() -> io::Result<()> {
    let mut out = io::BufWriter::new(io::stdout().lock());
    for i in 0..128usize {
        let times = [-0.5, 0., 0.625, 1.25 + (i % 7) as f32 * 0.125, 3.25];
        let width = i % 7 + 1;
        let value = |j: usize| ((j * 167 + i * 131) % 997) as f32 * 0.0625 - 30.;
        let frames = times.into_iter().enumerate().map(|(n, t)| (t, value(n)));
        let line = BlendableKeyframeCurve::new(frames.clone()).unwrap();
        let step = SteppedKeyframeCurve::new(frames).unwrap();
        let cubic = CubicKeyframeCurve::new(times, (0..15).map(value)).unwrap();
        let rot = CubicRotationCurve::new(
            times,
            (0..15).map(|n| Vec4::new(value(n), value(n + 1), value(n + 3), value(n + 7))),
        )
        .unwrap();
        let wide = WideLinearKeyframeCurve::new(times, (0..5 * width).map(value)).unwrap();
        let held = WideSteppedKeyframeCurve::new(times, (0..5 * width).map(value)).unwrap();
        let spline = WideCubicKeyframeCurve::new(times, (0..15 * width).map(value)).unwrap();
        for j in 0..40 {
            let t = j as f32 * 0.125 - 1.;
            for v in [
                line.sample_clamped(t),
                step.sample_clamped(t),
                cubic.sample_clamped(t),
            ]
            .into_iter()
            .chain(rot.sample_clamped(t).to_array())
            .chain(wide.sample_iter_clamped(t))
            .chain(held.sample_iter_clamped(t))
            .chain(spline.sample_iter_clamped(t))
            {
                out.write_all(&v.to_le_bytes())?;
            }
        }
    }
    out.flush()
}
