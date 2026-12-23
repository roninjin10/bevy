use bevy_camera::{
    Camera, CameraProjection, OrthographicProjection, PerspectiveProjection, RenderTargetInfo,
    Viewport,
};
use bevy_math::{Quat, UVec2, Vec2, Vec3};
use bevy_transform::components::{GlobalTransform, Transform};
use std::io::{self, Write};

fn main() -> io::Result<()> {
    let mut out = io::BufWriter::new(io::stdout().lock());
    for i in 0..4096u32 {
        let mut c = Camera::default();
        c.computed.target_info = Some(RenderTargetInfo {
            physical_size: UVec2::new(1080, 720),
            scale_factor: 1. + (i % 7) as f32 * 0.25,
        });
        if i & 2 != 0 {
            c.viewport = Some(Viewport {
                physical_position: UVec2::new(i * 13 % 280, i * 17 % 240),
                physical_size: UVec2::new(800, 480),
                ..Default::default()
            });
        }
        let size = c.logical_viewport_size().unwrap();
        c.computed.clip_from_view = if i & 1 == 0 {
            let mut p = PerspectiveProjection::default();
            p.update(size.x, size.y);
            p.get_clip_from_view()
        } else {
            let mut p = OrthographicProjection::default_2d();
            p.update(size.x, size.y);
            p.get_clip_from_view()
        };
        let t = GlobalTransform::from(
            Transform::from_xyz(2., -4., 3.)
                .with_rotation(Quat::from_rotation_y(i as f32 * 0.0625))
                .with_scale(Vec3::new(1.5, 0.5, 1.)),
        );
        let pixel = Vec2::new((i * 31 % 1200) as f32 + 0.25, (i * 47 % 900) as f32 + 0.5);
        let point = t.transform_point(Vec3::new(
            (i % 17) as f32 - 8.,
            (i % 11) as f32 - 5.,
            -8. - (i % 19) as f32,
        ));
        let ray = c.viewport_to_world(&t, pixel).unwrap();
        let ndc = c.world_to_ndc(&t, point).unwrap();
        for value in t
            .affine()
            .to_cols_array()
            .into_iter()
            .chain(point.to_array())
            .chain(size.to_array())
            .chain(c.viewport_to_ndc(pixel).unwrap().to_array())
            .chain(ray.origin.to_array())
            .chain(ray.direction.to_array())
            .chain(c.viewport_to_world_2d(&t, pixel).unwrap().to_array())
            .chain(ndc.to_array())
            .chain(
                c.world_to_viewport_with_depth(&t, point)
                    .unwrap()
                    .to_array(),
            )
            .chain(c.ndc_to_world(&t, ndc).unwrap().to_array())
        {
            out.write_all(&value.to_le_bytes())?;
        }
    }
    out.flush()
}
