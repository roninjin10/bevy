use bevy_curve::{Curve, EaseFunction, EasingCurve, JumpAt};
use bevy_math::{Quat, Rot2, Vec3};
use std::io::{self, Write};

fn main() -> io::Result<()> {
    let mut out = io::BufWriter::new(io::stdout().lock());
    for f in [
        EaseFunction::Linear,
        EaseFunction::QuadraticIn,
        EaseFunction::QuadraticOut,
        EaseFunction::QuadraticInOut,
        EaseFunction::CubicIn,
        EaseFunction::CubicOut,
        EaseFunction::CubicInOut,
        EaseFunction::QuarticIn,
        EaseFunction::QuarticOut,
        EaseFunction::QuarticInOut,
        EaseFunction::QuinticIn,
        EaseFunction::QuinticOut,
        EaseFunction::QuinticInOut,
        EaseFunction::SmoothStepIn,
        EaseFunction::SmoothStepOut,
        EaseFunction::SmoothStep,
        EaseFunction::SmootherStepIn,
        EaseFunction::SmootherStepOut,
        EaseFunction::SmootherStep,
        EaseFunction::SineIn,
        EaseFunction::SineOut,
        EaseFunction::SineInOut,
        EaseFunction::CircularIn,
        EaseFunction::CircularOut,
        EaseFunction::CircularInOut,
        EaseFunction::ExponentialIn,
        EaseFunction::ExponentialOut,
        EaseFunction::ExponentialInOut,
        EaseFunction::ElasticIn,
        EaseFunction::ElasticOut,
        EaseFunction::ElasticInOut,
        EaseFunction::BackIn,
        EaseFunction::BackOut,
        EaseFunction::BackInOut,
        EaseFunction::BounceIn,
        EaseFunction::BounceOut,
        EaseFunction::BounceInOut,
        EaseFunction::Steps(7, JumpAt::Start),
        EaseFunction::Steps(7, JumpAt::End),
        EaseFunction::Steps(7, JumpAt::None),
        EaseFunction::Steps(7, JumpAt::Both),
        EaseFunction::Steps(0, JumpAt::End),
        EaseFunction::Steps(1, JumpAt::None),
        EaseFunction::Elastic(13.5),
        EaseFunction::Elastic(50.0),
    ] {
        let spin = EasingCurve::new(Quat::from_rotation_y(0.7), -Quat::from_rotation_z(1.7), f);
        let pos = EasingCurve::new(Vec3::X, Vec3::Y, f);
        let angle = EasingCurve::new(Rot2::degrees(350.0), Rot2::degrees(10.0), f);
        let scalar = EasingCurve::new(2.0f32, 6.0, f);
        for i in -1..=257 {
            let t = (i as f32) / 256.0;
            let v = spin.sample_clamped(t) * Vec3::X;
            let p = pos.sample_clamped(t);
            let r = angle.sample_clamped(t);
            for x in [
                f.sample_clamped(t),
                scalar.sample_clamped(t),
                p.x,
                p.y,
                p.z,
                r.sin,
                r.cos,
                v.x,
                v.y,
                v.z,
            ] {
                out.write_all(&x.to_le_bytes())?;
            }
        }
    }
    out.flush()
}
