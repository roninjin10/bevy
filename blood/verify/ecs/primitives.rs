use bevy_math::Vec3;
use bevy_mesh::{Indices, Mesh, PrimitiveTopology};
use bevy_shape::{
    Cuboid, Polyline2d, Polyline3d, Rectangle, Rhombus, Segment2d, Segment3d, Tetrahedron,
    Triangle2d, Triangle3d,
};
use std::io::{self, Write};
fn point(seed: usize, j: usize) -> Vec3 {
    Vec3::new(
        ((seed * 11 + j * 3) % 23) as f32 - 12.,
        ((seed * j * 5 + j * j) % 37) as f32 * 0.25 - 3.,
        ((seed * 5 + j * 7) % 29) as f32 - 13.,
    )
}
fn primitive(i: usize) -> Mesh {
    let k = i / 10;
    let a = point(k, 0);
    let b = if k % 19 == 0 { a } else { point(k, 1) };
    let c = if k % 13 == 0 {
        a + (b - a) * 2.
    } else {
        point(k, 2)
    };
    let size = Vec3::new(
        (k % 31) as f32 * 0.125,
        (k % 17) as f32 * 0.25,
        (k % 13) as f32 * 0.5,
    );
    match i % 10 {
        0 => Segment2d::new(a.truncate(), b.truncate()).into(),
        1 => Segment3d::new(a, b).into(),
        2 => Polyline2d {
            vertices: (0..k % 16 + 1).map(|j| point(k, j).truncate()).collect(),
        }
        .into(),
        3 => Polyline3d {
            vertices: (0..k % 16 + 1).map(|j| point(k, j)).collect(),
        }
        .into(),
        4 => Rectangle::new(size.x, size.y).into(),
        5 => Rhombus::new(size.x, size.y).into(),
        6 => Triangle2d::new(a.truncate(), b.truncate(), c.truncate()).into(),
        7 => Triangle3d::new(a, b, c).into(),
        8 => Tetrahedron::new(a, b, c, point(k, 3)).into(),
        _ => Cuboid::new(size.x, size.y, size.z).into(),
    }
}
fn main() -> io::Result<()> {
    let mut out = io::BufWriter::new(io::stdout().lock());
    for i in 0..2560 {
        let mesh = primitive(i);
        let topology = match mesh.primitive_topology() {
            PrimitiveTopology::LineList => 1,
            PrimitiveTopology::TriangleList => 3,
            _ => unreachable!(),
        };
        let Some(Indices::U32(indices)) = mesh.indices() else {
            panic!("unexpected index width")
        };
        out.write_all(&[topology, mesh.count_vertices() as u8, indices.len() as u8])?;
        out.write_all(mesh.get_index_buffer_bytes().unwrap())?;
        out.write_all(&mesh.create_packed_vertex_buffer_data())?;
    }
    out.flush()
}
