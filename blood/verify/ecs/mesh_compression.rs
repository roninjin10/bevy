use bevy_asset::RenderAssetUsages;
use bevy_mesh::{
    AttributeQuantization as Q, Mesh, MeshCompressionArgs, MeshVertexAttribute,
    MeshVertexBufferLayouts, PrimitiveTopology, VertexFormat,
};
use std::io::{self, Write};

fn main() -> io::Result<()> {
    let mut out = io::BufWriter::new(io::stdout().lock());
    let mut layouts = MeshVertexBufferLayouts::default();
    for i in 0..2048u32 {
        let mut mesh = Mesh::new(PrimitiveTopology::PointList, RenderAssetUsages::default());
        let n = i % 19 + 1;
        let mut p = vec![];
        let mut uv = vec![];
        let mut tangent = vec![];
        let mut weight = vec![];
        let mut scalar = vec![];
        for j in 0..n {
            let x = (j * 7 % 13) as f32 - 6.;
            let y = (j * i % 31) as f32 * 0.25 - 3.;
            let z = (i % 23) as f32 - 11.;
            p.push([x, y, z]);
            uv.push([x * 0.5, y]);
            tangent.push([z, x, y, if j % 2 == 0 { -1. } else { 1. }]);
            weight.push([x * 0.25, y, z * 0.125, 0.5]);
            scalar.push(y);
        }
        mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, p.clone());
        mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, p);
        mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, uv.clone());
        mesh.insert_attribute(Mesh::ATTRIBUTE_UV_1, uv.clone());
        mesh.insert_attribute(Mesh::ATTRIBUTE_TANGENT, tangent);
        mesh.insert_attribute(Mesh::ATTRIBUTE_JOINT_WEIGHT, weight.clone());
        mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, weight.clone());
        mesh.normalize_joint_weights();
        mesh.compress_mesh(&MeshCompressionArgs::regular()).unwrap();
        let q = [Q::Unorm8, Q::Snorm8, Q::Unorm16, Q::Snorm16, Q::Float16][i as usize % 5];
        let a = MeshVertexAttribute::new("Test1", 9, VertexFormat::Float32);
        let b = MeshVertexAttribute::new("Test2", 10, VertexFormat::Float32x2);
        let c = MeshVertexAttribute::new("Test4", 11, VertexFormat::Float32x4);
        mesh.insert_attribute(a, scalar);
        mesh.insert_attribute(b, uv);
        mesh.insert_attribute(c, weight);
        for attr in [a, b, c] {
            mesh.quantize_float32_attribute(attr, q).unwrap();
        }
        let layout = mesh.get_mesh_vertex_buffer_layout(&mut layouts);
        out.write_all(&[
            layout.0.get_attribute_compression().bits(),
            mesh.get_vertex_size() as u8,
        ])?;
        let range = mesh.final_uv_ranges[0].unwrap();
        for corner in [range.min, range.max] {
            for f in corner.to_array() {
                out.write_all(&f.to_le_bytes())?;
            }
        }
        out.write_all(&mesh.create_packed_vertex_buffer_data())?;
        let cached = mesh.final_aabb.is_some();
        let gpu = mesh.take_gpu_data().unwrap();
        out.write_all(&[
            cached as u8,
            mesh.final_aabb.is_some() as u8,
            gpu.final_aabb.is_some() as u8,
        ])?;
    }
    out.flush()
}
