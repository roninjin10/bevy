use bevy_asset::RenderAssetUsages;
use bevy_mesh::{Indices, Mesh, PrimitiveTopology, VertexAttributeValues};
use std::io::{self, Write};

fn main() -> io::Result<()> {
    let mut out = io::BufWriter::new(io::stdout().lock());
    let attrs = [
        Mesh::ATTRIBUTE_POSITION,
        Mesh::ATTRIBUTE_NORMAL,
        Mesh::ATTRIBUTE_UV_0,
        Mesh::ATTRIBUTE_UV_1,
    ];
    for i in 0..1024usize {
        let mut mesh = Mesh::new(PrimitiveTopology::PointList, RenderAssetUsages::default());
        mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, vec![[0.0f32; 3]]);
        mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, vec![[0.0f32; 3]]);
        mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, vec![[0.0f32; 2]]);
        let keys: [_; 5] = std::array::from_fn(|j| &attrs[(i >> (2 * j)) & 3].id);
        for (slot, col) in mesh
            .try_disjoint_attributes_mut(keys)
            .unwrap()
            .into_iter()
            .enumerate()
        {
            let Some((attr, values)) = col else {
                out.write_all(&[255])?;
                continue;
            };
            out.write_all(&[attrs.iter().position(|a| a.id == attr.id).unwrap() as u8])?;
            match values {
                VertexAttributeValues::Float32x3(data) => data[0][2] = slot as f32 + 1.,
                VertexAttributeValues::Float32x2(data) => data[0][1] = slot as f32 + 1.,
                _ => unreachable!(),
            }
        }
        out.write_all(&mesh.create_packed_vertex_buffer_data())?;
        if i % 3 != 0 {
            mesh.insert_indices(Indices::U16(vec![2, 3]));
        }
        if let Some(indices) = mesh.try_indices_mut_option().unwrap() {
            indices.push(65024 + i as u32);
        }
        let bytes = mesh.get_index_buffer_bytes().unwrap_or_default();
        out.write_all(&[bytes.len() as u8])?;
        out.write_all(bytes)?;
    }
    out.flush()
}
