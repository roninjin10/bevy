use bevy_camera::Exposure;
use bevy_math::{Mat3, Mat4, Vec2, Vec3, Vec4, mat3, vec2, vec3};
use encase::{ShaderType, UniformBuffer};
use std::io::{self, Write};
use std::ops::Range;

include!("../../.blood/reference/grading_types.rs");

// Exercise Bevy's jitter implementation and encase layout with the same
// matrix products as prepare_view_uniforms, without initializing a GPU.
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut out = io::BufWriter::new(io::stdout().lock());
    for i in 0..1024u32 {
        let position = vec3((i % 17) as f32, -3.25, 7.5);
        let world_from_view = Mat4::from_translation(position);
        let view_from_world = world_from_view.inverse();
        let viewport = Vec4::new(4., 8., 1024., 512.);
        let main_pass_viewport = if i & 1 == 0 {
            viewport
        } else {
            Vec4::new(4., 8., 640., 360.)
        };
        let mut projection = Mat4::IDENTITY;
        if i & 2 != 0 {
            projection.z_axis = Vec4::new(0.0, 0.0, 0.0, -1.0);
            projection.w_axis = Vec4::Z * 0.25;
        }
        let mut clip_from_view = projection;
        if i & 4 != 0 {
            let offset = vec2((i % 13) as f32 / 16. - 0.5, (i % 7) as f32 / 8. - 0.5);
            let size = vec2(main_pass_viewport.z, main_pass_viewport.w);
            TemporalJitter { offset }.jitter_projection(&mut clip_from_view, size);
        }
        let view_from_clip = clip_from_view.inverse();
        let clip_from_world = if i & 12 == 8 {
            Mat4::from_translation(Vec3::Y)
        } else {
            clip_from_view * view_from_world
        };
        let camera = i & 16 != 0;
        let lod_view_world_position = if camera || i & 32 == 0 {
            position
        } else if i & 64 == 0 {
            Vec3::X
        } else {
            Vec3::Y
        };
        let frustum = if i & 128 == 0 {
            [Vec4::ZERO; 6]
        } else {
            bevy_shape::ViewFrustum::from_clip_from_world(&Mat4::IDENTITY)
                .half_spaces
                .map(|h| h.normal_d())
        };
        let mut uniform = UniformBuffer::new(Vec::new());
        uniform.write(&ViewUniform {
            clip_from_world,
            unjittered_clip_from_world: projection * view_from_world,
            world_from_clip: world_from_view * view_from_clip,
            world_from_view,
            view_from_world,
            clip_from_view,
            view_from_clip,
            world_position: position,
            exposure: if camera {
                2.0
            } else {
                Exposure::default().exposure()
            },
            viewport,
            main_pass_viewport,
            frustum,
            lod_view_world_position,
            color_grading: ColorGrading::default().into(),
            mip_bias: if i & 256 != 0 { -1.0 } else { 0.0 },
            frame_count: i,
        })?;
        out.write_all(&uniform.into_inner())?;
    }
    out.flush()?;
    Ok(())
}
