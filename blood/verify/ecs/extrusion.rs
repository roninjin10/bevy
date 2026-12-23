use bevy_math::Vec2;
use bevy_mesh::{Indices, Mesh, MeshBuilder, Meshable, PrimitiveTopology};
use bevy_shape::{
    Annulus, Capsule2d, Circle, CircularSector, CircularSegment, ConvexPolygon, Ellipse, Extrusion,
    Rectangle, RegularPolygon, Rhombus, Ring, Triangle2d,
};
use std::io::{self, Write};

fn solid(i: usize) -> Mesh {
    let k = i / 13;
    let x = (k % 7 + 1) as f32 * 0.25;
    let y = (k % 11 + 1) as f32 * 0.375;
    let depth = (k % 9) as f32 * 0.25;
    let n = (k % 10 + 3) as u32;
    let segments = k % 4 + 1;
    let angle = (k % 9) as f32 * 0.375;
    match i % 13 {
        0 => Extrusion::new(Rectangle::new(x, y), depth)
            .mesh()
            .segments(segments)
            .build(),
        1 => Extrusion::new(Rhombus::new(x, y), depth)
            .mesh()
            .segments(segments)
            .build(),
        2 => Extrusion::new(
            Triangle2d::new(
                Vec2::ZERO,
                Vec2::new(x, 0.),
                Vec2::new(0., if k % 2 == 0 { y } else { -y }),
            ),
            depth,
        )
        .mesh()
        .segments(segments)
        .build(),
        3 => Extrusion::new(RegularPolygon::new(x, n), depth)
            .mesh()
            .segments(segments)
            .build(),
        4 => Extrusion::new(
            ConvexPolygon::new([
                Vec2::new(-x, 0.),
                Vec2::new(0., -y),
                Vec2::new(x, 0.),
                Vec2::new(0., y),
            ])
            .unwrap(),
            depth,
        )
        .mesh()
        .segments(segments)
        .build(),
        5 => Extrusion::new(Circle::new(x), depth)
            .mesh()
            .segments(segments)
            .with_inner(|b| b.resolution(n))
            .build(),
        6 => Extrusion::new(Ellipse::new(x, y), depth)
            .mesh()
            .segments(segments)
            .with_inner(|b| b.resolution(n))
            .build(),
        7 => Extrusion::new(Capsule2d::new(x, y), depth)
            .mesh()
            .segments(segments)
            .with_inner(|b| b.resolution(n))
            .build(),
        8 => Extrusion::new(Annulus::new(x * 0.5, x), depth)
            .mesh()
            .segments(segments)
            .with_inner(|b| b.resolution(n))
            .build(),
        9 => Extrusion::new(CircularSector::new(x, angle), depth)
            .mesh()
            .segments(segments)
            .with_inner(|b| b.resolution(n))
            .build(),
        10 => Extrusion::new(CircularSegment::new(x, angle), depth)
            .mesh()
            .segments(segments)
            .with_inner(|b| b.resolution(n))
            .build(),
        11 => Extrusion::new(
            Ring::new(Rectangle::new(x, y), Rectangle::new(x * 0.5, y * 0.5)),
            depth,
        )
        .mesh()
        .segments(segments)
        .build(),
        _ => Extrusion::new(Ring::new(Circle::new(x), Circle::new(x * 0.5)), depth)
            .mesh()
            .segments(segments)
            .with_inner(|r| r.with_inner(|b| b.resolution(n)))
            .build(),
    }
}
fn main() -> io::Result<()> {
    let mut out = io::BufWriter::new(io::stdout().lock());
    for i in 0..832 {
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
