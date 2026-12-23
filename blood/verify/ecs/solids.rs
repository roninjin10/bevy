use bevy_math::{Dir3, Vec2, Vec3};
use bevy_mesh::{
    ConeAnchor, ConeMeshBuilder, ConicalFrustumMeshBuilder, CylinderAnchor, CylinderMeshBuilder,
    Indices, Mesh, MeshBuilder, Meshable, PlaneMeshBuilder, PrimitiveTopology, TorusMeshBuilder,
};
use bevy_shape::{Cone, ConicalFrustum, Cylinder, Plane3d, Sphere, Torus};
use std::io::{self, Write};

fn solid(i: usize) -> Mesh {
    let k = i / 6;
    let radius = (k % 13 + 1) as f32 * 0.125;
    let height = (k % 17 + 1) as f32 * 0.25;
    let resolution = (k % 16 + 3) as u32;
    let segments = (k % 5 + 1) as u32;
    match i % 6 {
        0 => CylinderMeshBuilder {
            cylinder: Cylinder::new(radius, height),
            resolution,
            segments,
            caps: k & 16 != 0,
            anchor: [
                CylinderAnchor::MidPoint,
                CylinderAnchor::Bottom,
                CylinderAnchor::Top,
            ][k % 3],
        }
        .build(),
        1 => ConicalFrustumMeshBuilder {
            frustum: ConicalFrustum {
                radius_top: (k % 11) as f32 * 0.125,
                radius_bottom: radius,
                height,
            },
            resolution,
            segments,
        }
        .build(),
        2 => ConeMeshBuilder {
            cone: Cone::new(radius, height),
            resolution,
            anchor: [ConeAnchor::MidPoint, ConeAnchor::Base, ConeAnchor::Tip][k % 3],
        }
        .build(),
        3 => TorusMeshBuilder {
            torus: Torus {
                major_radius: height,
                minor_radius: radius,
            },
            minor_resolution: segments as usize + 2,
            major_resolution: resolution as usize,
            angle_range: match k % 4 {
                0 => 0.0..=std::f32::consts::TAU,
                1 => -0.5..=2.75,
                2 => 2.0..=0.25,
                _ => -1.5..=1.5,
            },
        }
        .build(),
        4 => Sphere::new(radius).mesh().uv(resolution, segments + 1),
        _ => PlaneMeshBuilder {
            plane: Plane3d {
                normal: [
                    Dir3::Y,
                    Dir3::NEG_Y,
                    Dir3::X,
                    Dir3::Z,
                    Dir3::new(Vec3::new(2., 1., -2.)).unwrap(),
                ][k % 5],
                half_size: Vec2::new(radius, height),
            },
            subdivisions_x: (k % 4) as u32,
            subdivisions_z: (k % 7) as u32,
        }
        .build(),
    }
}

fn main() -> io::Result<()> {
    let mut out = io::BufWriter::new(io::stdout().lock());
    for i in 0..1536 {
        let mesh = solid(i);
        assert_eq!(mesh.primitive_topology(), PrimitiveTopology::TriangleList);
        let Some(Indices::U32(indices)) = mesh.indices() else {
            panic!("unexpected index width")
        };
        out.write_all(&(mesh.count_vertices() as u32).to_le_bytes())?;
        out.write_all(&(indices.len() as u32).to_le_bytes())?;
        out.write_all(mesh.get_index_buffer_bytes().unwrap())?;
        out.write_all(&mesh.create_packed_vertex_buffer_data())?;
    }
    out.flush()
}
