use bevy_asset::{Assets, RenderAssetUsages};
use bevy_camera::{
    primitives::Aabb,
    visibility::{InheritedVisibility, RenderLayers, ViewVisibility},
    Camera,
};
use bevy_ecs::{entity_disabling::Disabled, prelude::*};
use bevy_math::{Dir3, Vec3};
use bevy_mesh::{Indices, Mesh, Mesh2d, Mesh3d, PrimitiveTopology};
use bevy_picking::{
    backend::{
        ray::{RayId, RayMap},
        PointerHits,
    },
    mesh_picking::{
        ray_cast::{RayCastBackfaces, RayCastVisibility, SimplifiedMesh},
        update_hits, MeshPickingCamera, MeshPickingSettings,
    },
    pointer::PointerId,
    Pickable,
};
use bevy_shape::Ray3d;
use bevy_transform::components::GlobalTransform;
use std::io::{self, Write};

fn main() -> io::Result<()> {
    let mut out = io::BufWriter::new(io::stdout().lock());
    let mut w = World::new();
    w.init_resource::<Messages<PointerHits>>();
    w.init_resource::<RayMap>();
    let mut assets = Assets::<Mesh>::default();
    let mut mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    );
    mesh.insert_attribute(
        Mesh::ATTRIBUTE_POSITION,
        vec![
            [0., 0., 0.],
            [1., 0., 0.],
            [0., 1., 0.],
            [0., 0., 1.],
            [1., 0., 1.],
            [0., 1., 1.],
        ],
    );
    let owner = assets.add(mesh.clone());
    mesh.insert_indices(Indices::U16(vec![3, 4, 5]));
    let proxy = assets.add(mesh);
    w.insert_resource(assets);
    let camera = w
        .spawn(Camera {
            order: -7,
            ..Default::default()
        })
        .id();
    let mut ids = Vec::new();
    for n in 0..16 {
        let mut id = w.spawn((
            Aabb::from_min_max(
                Vec3::ZERO,
                if n == 0 { Vec3::splat(33.) } else { Vec3::ONE },
            ),
            GlobalTransform::from_xyz(0., 0., 2. * n as f32),
            if n % 3 == 0 {
                InheritedVisibility::HIDDEN
            } else {
                InheritedVisibility::VISIBLE
            },
            if n % 4 == 0 {
                ViewVisibility::HIDDEN
            } else {
                ViewVisibility::VISIBLE
            },
        ));
        if n % 4 == 2 {
            id.insert(Mesh2d(owner.clone()));
        } else {
            id.insert(Mesh3d(owner.clone()));
        }
        if n % 5 == 0 {
            id.insert(RayCastBackfaces);
        }
        if n % 3 == 2 {
            id.insert(SimplifiedMesh(proxy.clone()));
        }
        if n % 3 == 1 {
            id.insert(RenderLayers::from_layers(&[65]));
        }
        if n == 14 {
            id.insert(Disabled);
        }
        ids.push(id.id());
    }
    let system = w.register_system(update_hits);
    for i in 0..3072usize {
        let vis = match i % 3 {
            0 => RayCastVisibility::Any,
            1 => RayCastVisibility::Visible,
            _ => RayCastVisibility::VisibleInView,
        };
        let flags = i / 3;
        w.insert_resource(MeshPickingSettings {
            require_markers: flags & 1 != 0,
            ray_cast_visibility: vis,
        });
        if flags & 2 != 0 {
            w.entity_mut(camera).insert(MeshPickingCamera);
        } else {
            w.entity_mut(camera).remove::<MeshPickingCamera>();
        }
        let layers = match flags / 4 % 4 {
            0 => RenderLayers::default(),
            1 => RenderLayers::from_layers(&[65]),
            2 => RenderLayers::from_layers(&[0, 65]),
            _ => RenderLayers::none(),
        };
        w.entity_mut(camera).insert(layers);
        let ray = if flags & 16 == 0 {
            Ray3d::new(
                Vec3::new(0.25, 0.25, if flags & 512 == 0 { 40. } else { 15.5 }),
                Dir3::NEG_Z,
            )
        } else {
            Ray3d::new(
                Vec3::new(0.25, 0.25, if flags & 512 == 0 { -2. } else { 15.5 }),
                Dir3::Z,
            )
        };
        w.resource_mut::<RayMap>()
            .map
            .insert(RayId::new(camera, PointerId::Mouse), ray);
        for (n, &id) in ids.iter().enumerate() {
            let kind = (n + flags / 32) % 7;
            if kind == 0 {
                w.entity_mut(id).remove::<Pickable>();
            } else {
                w.entity_mut(id).insert(Pickable {
                    is_hoverable: kind != 2,
                    should_block_lower: kind <= 2 && flags & 256 == 0,
                });
            }
        }
        w.run_system(system).unwrap();
        let mut messages = w.resource_mut::<Messages<PointerHits>>();
        let mut stream = messages.drain();
        if let Some(batch) = stream.next() {
            assert_eq!(batch.pointer, PointerId::Mouse);
            assert!(!batch.picks.is_empty());
            out.write_all(&[batch.picks.len() as u8])?;
            out.write_all(&batch.order.to_le_bytes())?;
            for (id, h) in batch.picks {
                assert_eq!(h.camera, camera);
                out.write_all(&[ids.iter().position(|&e| e == id).unwrap() as u8])?;
                out.write_all(&h.depth.to_le_bytes())?;
                for v in [h.position.unwrap(), h.normal.unwrap()] {
                    for f in v.to_array() {
                        out.write_all(&f.to_le_bytes())?;
                    }
                }
            }
        } else {
            out.write_all(&[0])?;
        }
        assert!(stream.next().is_none());
    }
    out.flush()
}
