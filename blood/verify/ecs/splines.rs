use bevy_curve::{
    CubicBSpline, CubicBezier, CubicBezierEasing, CubicCardinalSpline, CubicGenerator,
    CubicHermite, Curve, CyclicCubicGenerator, LinearSpline,
};
use std::io::{self, Write};

fn main() -> io::Result<()> {
    let mut out = io::BufWriter::new(io::stdout().lock());
    let points = [1.25f32, -2.1, 0.3, 9.75, 4.0, -6.2];
    let v = [2.0, -0.6, 0.0, 4.25, -1.125];
    let linear = LinearSpline::new(points);
    let hermite = CubicHermite::new(points, v);
    let cardinal = CubicCardinalSpline::new(0.3, points);
    let catmull = CubicCardinalSpline::new_catmull_rom(points);
    let uniform = CubicBSpline::new(points);
    for c in [
        linear.to_curve().unwrap(),
        linear.to_curve_cyclic().unwrap(),
        hermite.to_curve().unwrap(),
        hermite.to_curve_cyclic().unwrap(),
        cardinal.to_curve().unwrap(),
        cardinal.to_curve_cyclic().unwrap(),
        catmull.to_curve().unwrap(),
        catmull.to_curve_cyclic().unwrap(),
        uniform.to_curve().unwrap(),
        uniform.to_curve_cyclic().unwrap(),
        CubicBezier::new([[0., 0.2, 1., 5.], [7., -1., 0.125, 0.]])
            .to_curve()
            .unwrap(),
        LinearSpline::new([5.]).to_curve_cyclic().unwrap(),
        CubicHermite::new([7.], [0.5]).to_curve_cyclic().unwrap(),
        CubicBSpline::new([4.5]).to_curve_cyclic().unwrap(),
    ] {
        out.write_all(&c.domain().end().to_le_bytes())?;
        for i in -64..=448 {
            let t = i as f32 / 64.;
            for x in [
                c.position(t),
                c.velocity(t),
                c.acceleration(t),
                c.sample_clamped(t),
            ] {
                out.write_all(&x.to_le_bytes())?;
            }
        }
    }
    for c in [
        CubicBezierEasing::LINEAR,
        CubicBezierEasing::EASE,
        CubicBezierEasing::EASE_IN,
        CubicBezierEasing::EASE_OUT,
        CubicBezierEasing::EASE_IN_OUT,
        CubicBezierEasing::new([1., 0.], [0., 1.]),
        CubicBezierEasing::new([f32::NAN, -0.7], [2., 1.4]),
    ] {
        for i in -1..=1025 {
            out.write_all(&c.ease(i as f32 / 1024.).to_le_bytes())?;
        }
    }
    out.flush()
}
