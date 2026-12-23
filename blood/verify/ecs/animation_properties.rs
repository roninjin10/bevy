use bevy_animation::blendable::{BlendInput, Blendable};
use bevy_color::{ColorToComponents, Laba, LinearRgba, Oklaba, Srgba, Xyza};
use bevy_math::{DVec2, DVec3, DVec4, Quat, Rot2, Vec3};
use bevy_transform::components::Transform;
use std::io::{self, Write};

fn main() -> io::Result<()> {
    let mut out = io::BufWriter::new(io::stdout().lock());
    for i in 0..2048u32 {
        let mut channels = Vec::new();
        for j in 0..i % 8 {
            let f = |k| ((i * 137 + j * 173 + k * 47u32) % 997) as f32 / 151.0 - 3.0;
            let q = match (i + j) % 13 {
                0 => Quat::IDENTITY,
                1 => -Quat::IDENTITY,
                2 => Quat::from_rotation_x(0.0001),
                3 => Quat::from_xyzw(1.0, 0.0, 0.0, 0.0),
                _ => Quat::from_xyzw(f(0), f(1), f(2), f(3)).normalize(),
            };
            let v = [f(4), f(5), f(6), f(7)];
            let w = f(8) * 0.5;
            let additive = (i + 3 * j) % 5 < 3;
            let r = Rot2::radians(f(9));
            for x in q.to_array().into_iter().chain(v).chain([w, r.cos, r.sin]) {
                out.write_all(&x.to_le_bytes())?;
            }
            channels.push((q, v, w, additive, r));
        }
        macro_rules! blend {
            ($ty:ty, $value:expr) => {
                <$ty>::blend(
                    channels
                        .iter()
                        .map(|&(q, v, weight, additive, r)| BlendInput {
                            weight,
                            additive,
                            value: ($value)(q, v, r),
                        }),
                )
            };
        }
        let transform = blend!(Transform, |rotation, v: [f32; 4], _| Transform {
            rotation,
            translation: Vec3::new(v[0], v[1], v[2]),
            scale: Vec3::new(v[1], v[2], v[3])
        });
        let quat = blend!(Quat, |q, _, _| q);
        let rot = blend!(Rot2, |_, _, r| r);
        let mut values = Vec::from(transform.translation.to_array());
        values.extend(transform.rotation.to_array());
        values.extend(transform.scale.to_array());
        values.extend(quat.to_array());
        values.extend([rot.cos, rot.sin]);
        macro_rules! colors {
            ($($ty:ty),*) => {
                $(
                    let color = blend!($ty, |_, v, _| <$ty>::from_f32_array(v));
                    values.extend(color.to_f32_array());
                )*
            }
        }
        colors!(LinearRgba, Srgba, Laba, Oklaba, Xyza);
        for x in values {
            out.write_all(&x.to_le_bytes())?;
        }
        macro_rules! vectors {
            ($($ty:ty),*) => {
                $(
                    let result = blend!($ty, |_, v: [f32; 4], _| <$ty>::from_slice(&v.map(f64::from)));
                    for x in result.to_array() {
                        out.write_all(&x.to_le_bytes())?;
                    }
                )*
            }
        }
        vectors!(DVec2, DVec3, DVec4);
    }
    out.flush()
}
