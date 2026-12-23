use bevy_asset::RenderAssetUsages;
use bevy_camera::primitives::MeshAabb;
use bevy_mesh::{
    Mesh, MeshVertexAttribute, MeshVertexBufferLayouts, PrimitiveTopology, VertexAttributeValues,
    VertexFormat,
};
use std::io::{self, Write};

fn column(i: usize, n: usize) -> VertexAttributeValues {
    macro_rules! column {
        ($($name:ident),+) => {{
            let constructors: &[fn(usize,usize)->VertexAttributeValues]=&[$(|seed,count|{
                let width=VertexFormat::$name.size() as usize;
                let raw:Vec<_>=(0..width*count).map(|k|(seed*37+k*13) as u8).collect();
                VertexAttributeValues::$name(raw.chunks_exact(width).map(bytemuck::pod_read_unaligned).collect())
            }),+];
            constructors[i%constructors.len()](i,n)
        }}
    }
    column!(
        Uint8,
        Uint8x2,
        Uint8x4,
        Sint8,
        Sint8x2,
        Sint8x4,
        Unorm8,
        Unorm8x2,
        Unorm8x4,
        Snorm8,
        Snorm8x2,
        Snorm8x4,
        Uint16,
        Uint16x2,
        Uint16x4,
        Sint16,
        Sint16x2,
        Sint16x4,
        Unorm16,
        Unorm16x2,
        Unorm16x4,
        Snorm16,
        Snorm16x2,
        Snorm16x4,
        Float16,
        Float16x2,
        Float16x4,
        Float32,
        Float32x2,
        Float32x3,
        Float32x4,
        Uint32,
        Uint32x2,
        Uint32x3,
        Uint32x4,
        Sint32,
        Sint32x2,
        Sint32x3,
        Sint32x4,
        Float64,
        Float64x2,
        Float64x3,
        Float64x4,
        Unorm10_10_10_2,
        Snorm10_10_10_2,
        Unorm8x4Bgra
    )
}

fn main() -> io::Result<()> {
    let mut out = io::BufWriter::new(io::stdout().lock());
    let mut layouts = MeshVertexBufferLayouts::default();
    for i in 0..2048usize {
        let mut mesh = Mesh::new(
            PrimitiveTopology::TriangleList,
            RenderAssetUsages::default(),
        );
        let n = i % 11;
        let custom = column(i, (i / 11) % 13);
        let attr =
            MeshVertexAttribute::new("Test", 8 + (i % 5) as u64, VertexFormat::from(&custom));
        mesh.insert_attribute(attr, custom);
        let positions: Vec<[f32; 3]> = (0..n)
            .map(|j| {
                [
                    j as f32 - 4.,
                    (i % 37) as f32 * 0.25,
                    ((j * i) % 31) as f32 - 8.,
                ]
            })
            .collect();
        mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);
        mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, vec![[0.125f32, -0.5]; (i / 7) % 11]);
        let layout = mesh.get_mesh_vertex_buffer_layout(&mut layouts);
        let selected = layout
            .0
            .get_layout(&[
                attr.at_shader_location(9),
                Mesh::ATTRIBUTE_POSITION.at_shader_location(3),
            ])
            .unwrap();
        out.write_all(&[
            mesh.count_vertices() as u8,
            mesh.get_vertex_size() as u8,
            attr.format.size() as u8,
            selected.array_stride as u8,
        ])?;
        for entry in selected.attributes {
            out.write_all(&[entry.offset as u8, entry.shader_location as u8])?;
        }
        out.write_all(&mesh.create_packed_vertex_buffer_data())?;
        let before = mesh.get_aabb();
        let gpu = mesh.take_gpu_data().unwrap();
        assert_eq!(mesh.get_aabb(), before);
        assert_eq!(gpu.get_aabb(), before);
        if let Some(bounds) = before {
            for x in bounds
                .center
                .to_array()
                .into_iter()
                .chain(bounds.half_extents.to_array())
            {
                out.write_all(&x.to_le_bytes())?;
            }
        }
    }
    out.flush()
}
