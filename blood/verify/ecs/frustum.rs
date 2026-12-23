use bevy_camera::primitives::{Aabb, Frustum, Sphere};
use bevy_math::{Affine3A, Quat, Vec3};
use bevy_shape::ViewFrustum;
use std::io::{self, Write};

fn main() -> io::Result<()> {
    let mut out = io::BufWriter::new(io::stdout().lock());
    let mut seed = 0x8947_u32;
    let mut draw = || {
        Vec3::from_array(std::array::from_fn(|_| {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            seed as i16 as f32 / 16384.
        }))
    };
    for i in 0..4096 {
        let eye = draw();
        let backward = Quat::from_rotation_y(draw().x) * Vec3::Z;
        let view = bevy_transform::components::Transform::from_translation(eye)
            .looking_to(-backward, Vec3::Y)
            .to_matrix()
            .inverse();
        let clip = if i & 1 == 0 {
            bevy_math::proj::perspective(1.2, 1.5, 0.3, 10.)
        } else {
            bevy_math::proj::orthographic(-2., 2., -1., 1., 10., 0.25)
        };
        let m = clip * view;
        let f = Frustum(if i & 2 == 0 {
            ViewFrustum::from_clip_from_world(&m)
        } else {
            ViewFrustum::from_clip_from_world_custom_far(&m, &eye, &backward, 4.)
        });
        let aabb = Aabb::enclosing([draw(), draw(), draw()]).unwrap();
        let sphere = Sphere {
            center: draw().into(),
            radius: draw().x.abs(),
        };
        let affine = Affine3A::from_cols(
            draw().into(),
            draw().into(),
            draw().into(),
            (draw() * 3.).into(),
        );
        let near = i & 4 != 0;
        let far = i & 8 != 0;
        for number in m
            .to_cols_array()
            .into_iter()
            .chain(eye.to_array())
            .chain(backward.to_array())
            .chain(affine.to_cols_array())
            .chain(aabb.center.to_array())
            .chain(aabb.half_extents.to_array())
            .chain(sphere.center.to_array())
            .chain([sphere.radius])
            .chain(f.corners().unwrap().into_iter().flat_map(|p| p.to_array()))
        {
            out.write_all(&number.to_le_bytes())?;
        }
        let checks = [
            f.intersects_sphere(&sphere, far),
            f.intersects_obb(&aabb, &affine, near, far),
            f.intersects_obb_identity(&aabb),
            f.contains_aabb(&aabb, &affine),
            f.contains_aabb_identity(&aabb),
            sphere.intersects_obb(&aabb, &affine),
            aabb.is_in_half_space(&f.half_spaces[i % 6], &affine),
            aabb.is_in_half_space_identity(&f.half_spaces[i % 6]),
        ];
        out.write_all(&checks.map(u8::from))?;
    }
    out.flush()
}
