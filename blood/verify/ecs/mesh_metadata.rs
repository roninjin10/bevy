use bevy_asset::RenderAssetUsages;
use bevy_math::{Vec2, Vec3, Vec4};
use bevy_mesh::{BaseMeshPipelineKey, Mesh, PrimitiveTopology};
use bevy_shape::{Aabb2d, Aabb3d, BoundingVolume};
use encase::{ShaderType, StorageBuffer};
use std::io::{self, Write};
use wgpu_types::IndexFormat;

include!("../../.blood/reference/mesh_metadata.rs");

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut out = io::BufWriter::new(io::stdout().lock());
    use PrimitiveTopology::*;
    for i in 0..960 {
        let topology = [PointList, LineList, LineStrip, TriangleList, TriangleStrip][i % 5];
        let index = [None, Some(IndexFormat::Uint16), Some(IndexFormat::Uint32)][i / 5 % 3];
        let mut key = BaseMeshPipelineKey::from_primitive_topology_and_strip_index(topology, index);
        if i / 15 % 2 == 1 {
            key |= BaseMeshPipelineKey::MORPH_TARGETS;
        }
        out.write_all(&key.bits().to_le_bytes())?;
        let mut mesh = Mesh::new(topology, RenderAssetUsages::default());
        let x = i as f32 * 0.125;
        if i & 1 != 0 {
            mesh.final_aabb = Some(Aabb3d::new(Vec3::new(x, -x, 3.), Vec3::new(2., 5., x)));
        }
        for c in 0..2 {
            if i & (2 << c) != 0 {
                mesh.final_uv_ranges[c] =
                    Some(Aabb2d::new(Vec2::new(-x, 4.), Vec2::new(c as f32 + 1., x)));
            }
        }
        let data = metadata(&mesh);
        out.write_all(&[data.is_some() as u8])?;
        let mut buffer = StorageBuffer::new(Vec::new());
        buffer.write(&data.unwrap_or_default())?;
        out.write_all(&buffer.into_inner())?;
    }
    out.flush()?;
    Ok(())
}
