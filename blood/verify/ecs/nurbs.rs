use bevy_curve::{CubicNurbs, Curve, RationalGenerator};
use bevy_math::Vec3;
use std::io::{self, Write};

fn main() -> io::Result<()> {
    let mut out = io::BufWriter::new(io::stdout().lock());
    let points = [
        Vec3::ZERO,
        Vec3::Y,
        Vec3::X,
        Vec3::Z,
        Vec3::new(-1., 4., -0.2),
        Vec3::new(3., -0.1, 2.),
    ];
    let weights = [1., 0.8, 1.7, 2., 0.25, 2.3];
    let no = None::<Vec<f32>>;
    for source in [
        CubicNurbs::new(points, no.clone(), no.clone()),
        CubicNurbs::new(points, Some(weights), no.clone()),
        CubicNurbs::new(points, Some(weights), CubicNurbs::<Vec3>::uniform_knots(6)),
        CubicNurbs::new(
            points,
            Some(weights),
            Some([4., 4., 4., 4., 5., 5., 8., 8., 8., 8.]),
        ),
        CubicNurbs::new(
            points,
            Some(weights),
            Some([-4., -4., -4., -4., -3.3, 2.5, 7., 7., 7., 7.]),
        ),
        CubicNurbs::new(
            points[..4].iter().copied(),
            Some(weights[..4].iter().copied()),
            no,
        ),
    ] {
        let c = source.unwrap().to_curve().unwrap();
        out.write_all(&c.length().to_le_bytes())?;
        for j in -50..=350 {
            let t = j as f32 / 100.;
            for v in [
                c.position(t),
                c.velocity(t),
                c.acceleration(t),
                c.sample_clamped(t),
            ] {
                for x in v.to_array() {
                    out.write_all(&x.to_le_bytes())?;
                }
            }
        }
    }
    out.flush()
}
