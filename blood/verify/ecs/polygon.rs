use bevy_math::Vec2;
use bevy_mesh::{Indices, Mesh, MeshBuilder, Meshable, PrimitiveTopology};
use bevy_shape::{ConvexPolygon, Rectangle, RegularPolygon, Rhombus, Ring};
use std::io::{self, Write};
fn primitive(i: usize) -> Mesh {
    let k = i / 4;
    let x = (k % 17 + 1) as f32 * 0.25;
    let y = (k % 11 + 1) as f32 * 0.5;
    let s = (k % 9 + 1) as f32 * 0.1;
    match i % 4 {
        0 => {
            let mut v = vec![
                Vec2::new(-x, -y),
                Vec2::new(x, -y),
                Vec2::new(x, y),
                Vec2::new(0., y * 2.),
                Vec2::new(-x, y),
            ];
            if k & 1 != 0 {
                v.reverse();
            }
            if k % 7 == 0 {
                for p in &mut v {
                    p.y = 2.;
                }
            }
            ConvexPolygon::new(v).unwrap().mesh().build()
        }
        1 => Ring::new(Rectangle::new(x, y), Rectangle::new(x * s, y * s)).into(),
        2 => Ring::new(Rhombus::new(x, y), Rhombus::new(x * s, y * s)).into(),
        _ => Ring::new(
            RegularPolygon::new(x, (k % 16 + 3) as u32),
            RegularPolygon::new(x * s, (k % 16 + 3) as u32),
        )
        .into(),
    }
}
fn main() -> io::Result<()> {
    let mut out = io::BufWriter::new(io::stdout().lock());
    for i in 0..1024 {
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
