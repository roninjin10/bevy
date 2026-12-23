use bevy_mesh::{
    Capsule3dMeshBuilder, CapsuleUvProfile, Indices, Mesh, MeshBuilder, PrimitiveTopology,
};
use bevy_shape::Capsule3d;
use std::io::{self, Write};
fn solid(i: usize) -> Mesh {
    let k = (i / 3) as u32;
    Capsule3dMeshBuilder {
        capsule: Capsule3d::new((k % 7 + 1) as f32 * 0.25, (k % 11) as f32 * 0.375),
        rings: k % 4,
        latitudes: k % 13 + 4,
        longitudes: k % 15 + 3,
        uv_profile: [
            CapsuleUvProfile::Aspect,
            CapsuleUvProfile::Uniform,
            CapsuleUvProfile::Fixed,
        ][i % 3],
    }
    .build()
}
fn main() -> io::Result<()> {
    let mut out = io::BufWriter::new(io::stdout().lock());
    for i in 0..384 {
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
