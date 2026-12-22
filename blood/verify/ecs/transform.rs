//! Emit local and affine composition results from the original Bevy components.
use bevy_math::{Quat, Vec3};
use bevy_transform::components::{GlobalTransform, Transform};
use std::io::{self, Write};
fn main() -> io::Result<()> {
    let mut out = io::stdout().lock();
    let mut seed = 4783u32;
    let mut vector = || {
        Vec3::from_array(std::array::from_fn(|_| {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            (seed as i16) as f32 / 16384.0
        }))
    };
    for _ in 0..2048 {
        let p = vector();
        let t = vector();
        let s = vector();
        let angles = vector();
        let parent = Transform {
            translation: t,
            scale: s,
            rotation: Quat::from_rotation_y(angles.y) * Quat::from_rotation_x(angles.x),
        };
        let child = Transform {
            translation: p,
            scale: Vec3::ONE,
            rotation: Quat::from_rotation_z(angles.z),
        };
        let local = parent.mul_transform(child);
        let global = GlobalTransform::from(parent).mul_transform(child);
        let look = parent.looking_to(p, s);
        let mut around = parent;
        around.rotate_around(p, child.rotation);
        let mut rotated = parent;
        rotated.rotate_local(child.rotation);
        for v in [
            p,
            t,
            s,
            angles,
            parent.transform_point(p),
            parent.transform_vector(p),
            local.transform_point(p),
            global.transform_point(p),
            global.transform_vector(p),
            look.forward().into(),
            look.up().into(),
            around.translation,
            around.forward().into(),
            rotated.up().into(),
        ] {
            for x in v.to_array() {
                out.write_all(&x.to_le_bytes())?;
            }
        }
    }
    Ok(())
}
