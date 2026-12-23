use bevy_asset::RenderAssetUsages;
use bevy_math::{Quat, Vec3};
use bevy_mesh::{Mesh, PrimitiveTopology};
use bevy_transform::components::Transform;
use std::io::{self, Write};

fn main() -> io::Result<()> {
    let mut out = io::BufWriter::new(io::stdout().lock());
    for i in 0..2048u32 {
        let mut mesh = Mesh::new(PrimitiveTopology::PointList, RenderAssetUsages::default());
        let v = Vec3::new(
            (i % 31) as f32 - 15.,
            (i % 43) as f32 - 21.,
            (i % 19) as f32 - 9.,
        );
        let translation = Vec3::new(1., -2., 3.);
        let rotation = match i / 4 % 5 {
            0 => Quat::IDENTITY,
            1 => Quat::from_xyzw(0.5, -0.5, 0.5, 0.5),
            2 => Quat::from_xyzw(0., 1., 0., 0.),
            3 => Quat::from_xyzw(0., 0., 0.0005, 0.9999999),
            _ => Quat::from_xyzw(0.6, 0., 0., 0.8),
        };
        let scale = match i / 20 % 6 {
            0 => Vec3::ONE,
            1 => Vec3::splat(-2.),
            2 => Vec3::new(0., -2., 3.),
            3 => Vec3::new(1., -0., 5.),
            4 => Vec3::new(-3., 1., 0.),
            _ => Vec3::new(-2., 3., -1.),
        };
        mesh.insert_attribute(
            Mesh::ATTRIBUTE_POSITION,
            vec![v.to_array(), Vec3::ZERO.to_array()],
        );
        mesh.insert_attribute(
            Mesh::ATTRIBUTE_NORMAL,
            vec![v.to_array(), Vec3::Y.to_array()],
        );
        mesh.insert_attribute(
            Mesh::ATTRIBUTE_TANGENT,
            vec![v.extend(-1.).to_array(), Vec3::X.extend(1.).to_array()],
        );
        match i % 4 {
            0 => mesh.transform_by(Transform {
                translation,
                rotation,
                scale,
            }),
            1 => mesh.rotate_by(rotation),
            2 => mesh.scale_by(scale),
            _ => mesh.translate_by(translation),
        }
        out.write_all(&mesh.create_packed_vertex_buffer_data())?;
    }
    out.flush()
}
