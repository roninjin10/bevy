use bevy_mesh::{CircularMeshUvMode, Indices, Mesh, MeshBuilder, Meshable, PrimitiveTopology};
use bevy_shape::{
    Annulus, Capsule2d, Circle, CircularSector, CircularSegment, Ellipse, RegularPolygon,
};
use std::io::{self, Write};
fn primitive(i: usize) -> Mesh {
    let k = i / 7;
    let radius = (k % 17 + 1) as f32 * 0.25;
    let length = (k % 13) as f32 * 0.5;
    let resolution = (k % 32 + 3) as u32;
    let angle = (k % 11) as f32 * 0.3125;
    let mask = CircularMeshUvMode::Mask {
        angle: ((k % 19) as f32 - 9.) * 0.125,
    };
    match i % 7 {
        0 => Circle::new(radius).mesh().resolution(resolution).build(),
        1 => Ellipse::new(radius, length)
            .mesh()
            .resolution(resolution)
            .build(),
        2 => RegularPolygon::new(radius, resolution).into(),
        3 => Annulus::new(radius * 0.5, radius)
            .mesh()
            .resolution(resolution)
            .build(),
        4 => Capsule2d::new(radius, length)
            .mesh()
            .resolution(resolution)
            .build(),
        5 => CircularSector::new(radius, angle)
            .mesh()
            .resolution(resolution)
            .uv_mode(mask)
            .build(),
        _ => CircularSegment::new(radius, angle)
            .mesh()
            .resolution(resolution)
            .uv_mode(mask)
            .build(),
    }
}
fn main() -> io::Result<()> {
    let mut out = io::BufWriter::new(io::stdout().lock());
    for i in 0..1792 {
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
