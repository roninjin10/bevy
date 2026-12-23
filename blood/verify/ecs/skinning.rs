use bevy_asset::{Handle, RenderAssetUsages};
use bevy_ecs::{prelude::*, system::RunSystemOnce};
use bevy_math::{Mat4, Vec3, Vec4};
use bevy_mesh::{
    skinning::{
        entity_aabb_from_skinned_mesh_bounds, InfluenceIterator, SkinnedMesh,
        SkinnedMeshInverseBindposes,
    },
    Mesh, PrimitiveTopology, VertexAttributeValues,
};
use bevy_transform::components::GlobalTransform;
use std::io::{self, Write};

fn matrix(i: u32) -> Mat4 {
    Mat4::from_cols(
        Vec4::new(if i % 2 == 0 { -2. } else { 1. }, 0., 0., 0.),
        Vec4::new(0.25, 1., 0., 0.),
        Vec4::new(0., 0.5, 2., 0.),
        Vec4::new(i as f32, 1., -2., 1.),
    )
}

fn main() -> io::Result<()> {
    let mut world = World::new();
    let joints: Vec<_> = (0..16)
        .map(|j| world.spawn(GlobalTransform::from(matrix(j))).id())
        .collect();
    let skin = SkinnedMesh {
        inverse_bindposes: Handle::default(),
        joints,
    };
    let poses = SkinnedMeshInverseBindposes::from(
        (0..16)
            .map(|j| Mat4::from_translation(Vec3::new(-1., j as f32, 1.)))
            .collect::<Vec<_>>(),
    );
    let bytes = world
        .run_system_once(move |query: Query<&GlobalTransform>| {
            let mut bytes = Vec::new();
            for i in 0..1024u32 {
                let mut mesh = Mesh::new(
                    PrimitiveTopology::TriangleList,
                    RenderAssetUsages::default(),
                );
                let points: Vec<_> = (0..(i % 27))
                    .map(|j| {
                        [
                            (i * j % 17) as f32 - 8.,
                            (j % 4) as f32,
                            (i + j * 3) as f32 * 0.125,
                        ]
                    })
                    .collect();
                let ids: Vec<[u16; 4]> = (0..(i % 19))
                    .map(|j| std::array::from_fn(|k| ((j * 5 + i + k as u32 * 7) % 16) as u16))
                    .collect();
                let weights: Vec<[f32; 4]> = (0..(i % 23))
                    .map(|j| std::array::from_fn(|k| ((j * i + k as u32) % 7) as f32 * 0.25 - 0.5))
                    .collect();
                mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, points);
                mesh.insert_attribute(
                    Mesh::ATTRIBUTE_JOINT_INDEX,
                    VertexAttributeValues::Uint16x4(ids),
                );
                mesh.insert_attribute(Mesh::ATTRIBUTE_JOINT_WEIGHT, weights);
                let influences: Vec<_> = InfluenceIterator::new(&mesh).unwrap().collect();
                bytes.push(influences.len() as u8);
                for v in influences {
                    bytes.push(v.vertex_index as u8);
                    bytes.push(v.joint_index.0 as u8);
                    bytes.extend(v.joint_weight.to_le_bytes());
                }
                if mesh.generate_skinned_mesh_bounds().is_err() {
                    bytes.push(255);
                    continue;
                }
                let bounds = mesh.skinned_mesh_bounds().unwrap();
                bytes.push(bounds.aabbs.len() as u8);
                for (j, b) in bounds.iter() {
                    bytes.push(j.0 as u8);
                    for v in [b.center, b.half_size] {
                        for f in v.to_array() {
                            bytes.extend(f.to_le_bytes());
                        }
                    }
                }
                if bounds.aabbs.is_empty() {
                    continue;
                }
                let entity = GlobalTransform::from(matrix(i % 7));
                let local = (i % 2 == 0).then_some(&entity);
                let b = entity_aabb_from_skinned_mesh_bounds(&query, &mesh, &skin, &poses, local)
                    .unwrap();
                for v in [b.min, b.max] {
                    for f in v.to_array() {
                        bytes.extend(f.to_le_bytes());
                    }
                }
            }
            bytes
        })
        .unwrap();
    io::stdout().lock().write_all(&bytes)
}
