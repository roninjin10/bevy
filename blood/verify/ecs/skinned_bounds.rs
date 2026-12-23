use bevy_app::{App, Last, TaskPoolPlugin};
use bevy_asset::{AssetPlugin, Assets, RenderAssetUsages};
use bevy_camera::{
    primitives::Aabb,
    visibility::{DynamicSkinnedMeshBounds, NoAutoAabb, VisibilityPlugin},
};
use bevy_ecs::prelude::*;
use bevy_math::{Mat4, Vec3};
use bevy_mesh::{
    skinning::{SkinnedMesh, SkinnedMeshInverseBindposes},
    Mesh, Mesh3d, MeshPlugin, PrimitiveTopology, VertexAttributeValues,
};
use bevy_transform::{components::Transform, TransformPlugin};
use std::io::{self, Write};

#[derive(Resource, Default)]
struct Scene {
    ids: Vec<Entity>,
    bytes: Vec<u8>,
}
fn observe(mut scene: ResMut<Scene>, boxes: Query<Ref<Aabb>>) {
    let Scene { ids, bytes } = &mut *scene;
    for id in ids {
        let Ok(b) = boxes.get(*id) else {
            bytes.push(0);
            continue;
        };
        bytes.push(1 | ((b.is_added() as u8) << 1) | ((b.is_changed() as u8) << 2));
        for v in [b.center, b.half_extents] {
            for f in v.to_array() {
                bytes.extend(f.to_le_bytes());
            }
        }
    }
}
fn main() -> io::Result<()> {
    let mut app = App::new();
    app.add_plugins((
        TaskPoolPlugin::default(),
        AssetPlugin::default(),
        MeshPlugin,
        TransformPlugin,
        VisibilityPlugin,
    ))
    .add_systems(Last, observe);
    let mut mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    );
    mesh.insert_attribute(
        Mesh::ATTRIBUTE_POSITION,
        vec![[0., 0., 0.], [2., 0., 0.], [0., 4., 0.]],
    );
    mesh.insert_attribute(
        Mesh::ATTRIBUTE_JOINT_INDEX,
        VertexAttributeValues::Uint16x4(vec![[0, 0, 0, 0], [0, 0, 0, 0], [1, 0, 0, 0]]),
    );
    mesh.insert_attribute(Mesh::ATTRIBUTE_JOINT_WEIGHT, vec![[1., 0., 0., 0.]; 3]);
    mesh.generate_skinned_mesh_bounds().unwrap();
    let w = app.world_mut();
    let h = w.resource_mut::<Assets<Mesh>>().add(mesh);
    let poses = w.resource_mut::<Assets<SkinnedMeshInverseBindposes>>().add(
        SkinnedMeshInverseBindposes::from(vec![Mat4::IDENTITY, Mat4::from_translation(-Vec3::Y)]),
    );
    let a = w.spawn(Transform::IDENTITY).id();
    let b = w.spawn(Transform::from_translation(Vec3::Y * 2.)).id();
    let mut ids = Vec::new();
    for i in 0..128 {
        let mut e = w.spawn((
            Mesh3d(h.clone()),
            Transform::from_xyz((i % 11) as f32, 0., 0.),
            SkinnedMesh {
                inverse_bindposes: poses.clone(),
                joints: if i & 1 == 0 { vec![a, b] } else { vec![a] },
            },
        ));
        if i & 2 == 0 {
            e.insert(DynamicSkinnedMeshBounds);
        }
        if i & 4 != 0 {
            e.insert(NoAutoAabb);
        }
        if i & 8 != 0 {
            e.insert(Aabb::from_min_max(Vec3::ZERO, Vec3::ONE));
        }
        ids.push(e.id());
    }
    app.insert_resource(Scene {
        ids: ids.clone(),
        bytes: Vec::new(),
    });
    for frame in 0..5 {
        if frame == 1 {
            app.world_mut()
                .entity_mut(b)
                .insert(Transform::from_xyz(-3., -8., 2.));
        }
        if frame == 2 {
            for (i, id) in ids.iter().enumerate() {
                if i & 2 != 0 {
                    app.world_mut()
                        .entity_mut(*id)
                        .insert(DynamicSkinnedMeshBounds);
                }
                if i & 4 != 0 {
                    app.world_mut().entity_mut(*id).remove::<NoAutoAabb>();
                }
            }
        }
        if frame == 3 {
            app.world_mut().despawn(b);
        }
        app.update();
    }
    io::stdout()
        .lock()
        .write_all(&app.world().resource::<Scene>().bytes)
}
