use bevy_asset::RenderAssetUsages;
use bevy_mesh::{Indices, Mesh, PrimitiveTopology};
use std::io::{self, Write};

fn main() -> io::Result<()> {
    let mut out = io::BufWriter::new(io::stdout().lock());
    for i in 0..2048u32 {
        let strip = i % 5 == 0;
        let mut mesh = Mesh::new(
            if strip {
                PrimitiveTopology::TriangleStrip
            } else {
                PrimitiveTopology::TriangleList
            },
            RenderAssetUsages::default(),
        );
        let n = i % 13 + 3;
        let points: Vec<[f32; 3]> = (0..n)
            .map(|j| {
                [
                    ((j * i + 27) % 103) as f32 - 51.,
                    ((j * j + 3 * i) % 37) as f32 * 0.25,
                    ((j * 13 + i * 7) % 89) as f32 - 44.,
                ]
            })
            .collect();
        let uv: Vec<[f32; 2]> = (0..n).map(|j| [j as f32, -(j as f32)]).collect();
        mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, points);
        mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, uv);
        let indices: Vec<u32> = (0..(i % 32))
            .map(|j| (j * j * 7 + i * j * 5 + 13) % (n + u32::from(strip)))
            .collect();
        mesh.insert_indices(Indices::U32(indices));
        if i & 1 == 0 {
            mesh.compress_indices();
        }
        let faces: Vec<_> = mesh.triangles().unwrap().collect();
        out.write_all(&[faces.len() as u8])?;
        for tri in faces {
            for p in tri.vertices {
                for f in p.to_array() {
                    out.write_all(&f.to_le_bytes())?;
                }
            }
        }
        if strip {
            continue;
        }
        mesh.compute_normals();
        out.write_all(mesh.attribute(Mesh::ATTRIBUTE_NORMAL).unwrap().get_bytes())?;
        mesh.compute_area_weighted_normals();
        out.write_all(mesh.attribute(Mesh::ATTRIBUTE_NORMAL).unwrap().get_bytes())?;
        mesh.duplicate_vertices();
        out.write_all(&mesh.create_packed_vertex_buffer_data())?;
        mesh.compute_flat_normals();
        out.write_all(mesh.attribute(Mesh::ATTRIBUTE_NORMAL).unwrap().get_bytes())?;
    }
    out.flush()
}
