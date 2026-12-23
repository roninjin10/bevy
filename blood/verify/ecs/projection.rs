use bevy_camera::{
    OrthographicProjection, PerspectiveProjection, Projection, ScalingMode, SubCameraView,
};
use bevy_math::{Quat, UVec2, Vec2, Vec3, Vec4};
use bevy_transform::components::{GlobalTransform, Transform};
use std::io::{self, Write};

fn main() -> io::Result<()> {
    let mut out = io::BufWriter::new(io::stdout().lock());
    for i in 0..2048u32 {
        let size = UVec2::new(240 + i * 43 % 1200, 200 + i * 23 % 960);
        let sub = SubCameraView {
            full_size: size,
            size: size / 3,
            offset: Vec2::new((i % 130) as f32 + 0.25, (i % 97) as f32 + 0.5),
        };
        let mut p = if i % 8 < 2 {
            let mut p = PerspectiveProjection {
                fov: 0.5 + (i % 11) as f32 * 0.125,
                near: 0.125 + (i % 5) as f32 * 0.125,
                far: 64.0,
                ..Default::default()
            };
            if i % 8 == 1 {
                p.near_clip_plane =
                    Vec4::new(if i & 8 == 0 { 0.25 } else { -0.125 }, -0.125, -1., -0.375);
            }
            Projection::Perspective(p)
        } else {
            let mut p = if i & 8 == 0 {
                OrthographicProjection::default_2d()
            } else {
                OrthographicProjection::default_3d()
            };
            p.viewport_origin = Vec2::new((i % 5) as f32 * 0.25, (i % 9) as f32 * 0.125);
            p.scale = 0.25 + (i % 7) as f32 * 0.125;
            p.scaling_mode = match i % 8 {
                2 => ScalingMode::WindowSize,
                3 => ScalingMode::Fixed {
                    width: 12.,
                    height: 5.,
                },
                4 => ScalingMode::AutoMin {
                    min_width: 8.,
                    min_height: 6.,
                },
                5 => ScalingMode::AutoMax {
                    max_width: 9.,
                    max_height: 7.,
                },
                6 => ScalingMode::FixedVertical {
                    viewport_height: 7.,
                },
                _ => ScalingMode::FixedHorizontal { viewport_width: 8. },
            };
            Projection::Orthographic(p)
        };
        p.update(size.x as f32, size.y as f32);
        let camera = GlobalTransform::from(
            Transform::from_xyz(2., -3., 1.)
                .with_rotation(Quat::from_rotation_y(i as f32 * 0.125))
                .with_scale(Vec3::new(1.5, 0.75, 1.)),
        )
        .mul_transform(Transform::from_rotation(Quat::from_rotation_x(0.375)));
        let f = p.compute_frustum(&camera);
        for value in camera
            .affine()
            .to_cols_array()
            .into_iter()
            .chain(p.get_clip_from_view().to_cols_array())
            .chain(p.get_clip_from_view_for_sub(&sub).to_cols_array())
            .chain(
                p.get_frustum_corners(-0.5, -16.0)
                    .into_iter()
                    .flat_map(|v| v.to_array()),
            )
            .chain(f.half_spaces.iter().flat_map(|h| h.normal_d().to_array()))
        {
            out.write_all(&value.to_le_bytes())?;
        }
    }
    out.flush()
}
