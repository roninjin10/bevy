use bevy_asset::RenderAssetUsages;
use bevy_mesh::{Indices, Mesh, MeshVertexAttribute, PrimitiveTopology, VertexFormat};
use std::io::{self, Write};
mod mesh_column;

fn make(i: usize, n: usize) -> Mesh {
    let mut mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    );
    let values = mesh_column::column(i, n);
    let attr = MeshVertexAttribute::new("Test", 8, VertexFormat::from(&values));
    mesh.insert_attribute(attr, values);
    let p: Vec<[f32; 3]> = (0..n).map(|j| [(j % 3) as f32, 0., -1.]).collect();
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, p);
    mesh
}

fn main() -> io::Result<()> {
    let mut out = io::BufWriter::new(io::stdout().lock());
    for i in 0..2048usize {
        let mut left = make(i, i % 11 + 1);
        let mut right = make(i, i / 11 % 9 + 1);
        if i % 2 == 0 {
            left.insert_indices(Indices::U16(vec![0, 0, 0]));
        }
        if i % 3 != 0 {
            right.insert_indices(Indices::U32(vec![0, 0, 0]));
        }
        let result = left.merge(&right);
        out.write_all(&[
            u8::from(result.is_ok()),
            left.attribute(Mesh::ATTRIBUTE_POSITION).unwrap().len() as u8,
        ])?;
        out.write_all(left.get_index_buffer_bytes().unwrap_or_default())?;
        left.remove_indices();
        left.merge_duplicate_vertices().unwrap();
        out.write_all(&[left.count_vertices() as u8])?;
        out.write_all(left.get_index_buffer_bytes().unwrap())?;
        out.write_all(&left.create_packed_vertex_buffer_data())?;
    }
    out.flush()
}
