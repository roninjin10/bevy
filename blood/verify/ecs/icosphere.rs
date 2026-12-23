use bevy_mesh::{IcosphereError, Indices, Meshable, PrimitiveTopology};
use bevy_shape::Sphere;
use std::io::{self, Write};
fn main() -> io::Result<()> {
    let mut out = io::BufWriter::new(io::stdout().lock());
    for i in (0..=20).chain([31, 43, 79]) {
        let mesh = Sphere::new((i % 7 + 1) as f32 * 0.25)
            .mesh()
            .ico(i)
            .unwrap();
        assert_eq!(mesh.primitive_topology(), PrimitiveTopology::TriangleList);
        let Some(Indices::U32(indices)) = mesh.indices() else {
            panic!("unexpected index width")
        };
        out.write_all(&(mesh.count_vertices() as u32).to_le_bytes())?;
        out.write_all(&(indices.len() as u32).to_le_bytes())?;
        out.write_all(mesh.get_index_buffer_bytes().unwrap())?;
        out.write_all(&mesh.create_packed_vertex_buffer_data())?;
    }
    let IcosphereError::TooManyVertices {
        subdivisions,
        number_of_resulting_points,
    } = Sphere::default().mesh().ico(80).unwrap_err();
    out.write_all(&subdivisions.to_le_bytes())?;
    out.write_all(&number_of_resulting_points.to_le_bytes())?;
    out.flush()
}
