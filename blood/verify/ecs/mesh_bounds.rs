use bevy_app::{App, Last, TaskPoolPlugin};
use bevy_asset::{AssetPlugin, Assets, RenderAssetUsages};
use bevy_camera::{
    primitives::Aabb,
    visibility::{NoAutoAabb, NoFrustumCulling, VisibilityClass, VisibilityPlugin},
};
use bevy_ecs::prelude::*;
use bevy_math::Vec3;
use bevy_mesh::{Mesh, Mesh2d, Mesh3d, MeshPlugin, PrimitiveTopology};
use bevy_sprite::SpritePlugin;
use bevy_transform::TransformPlugin;
use std::{
    any::TypeId,
    io::{self, Write},
};

#[derive(Resource, Default)]
struct Scene {
    ids: Vec<Entity>,
    bytes: Vec<u8>,
}

fn snapshot(
    mut scene: ResMut<Scene>,
    q: Query<(
        Option<Ref<Mesh2d>>,
        Option<Ref<Mesh3d>>,
        Option<Ref<Aabb>>,
        &VisibilityClass,
    )>,
) {
    let Scene { ids, bytes } = &mut *scene;
    for id in ids {
        let (flat, solid, bounds, classes) = q.get(*id).unwrap();
        let (key, added, changed) = if let Some(m) = flat {
            (TypeId::of::<Mesh2d>(), m.is_added(), m.is_changed())
        } else {
            let m = solid.unwrap();
            (TypeId::of::<Mesh3d>(), m.is_added(), m.is_changed())
        };
        assert!(classes.contains(&key));
        let mut flags = (added as u8) | ((changed as u8) << 1);
        if let Some(b) = bounds {
            flags |= 4 | ((b.is_added() as u8) << 3) | ((b.is_changed() as u8) << 4);
            bytes.push(flags);
            for v in [b.center, b.half_extents] {
                for f in v.to_array() {
                    bytes.extend(f.to_le_bytes());
                }
            }
        } else {
            bytes.push(flags);
        }
    }
}
fn make(i: u32) -> Mesh {
    let mut m = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    );
    if i % 11 != 0 {
        m.insert_attribute(
            Mesh::ATTRIBUTE_POSITION,
            vec![[-1., 2., -3.], [i as f32, 4., 0.], [0., -2., 3.]],
        );
    }
    m
}
fn run(out: &mut impl Write, early: bool) -> io::Result<()> {
    use bevy_camera::visibility::VisibilitySystems::CalculateBounds;
    use bevy_mesh::mark_3d_meshes_as_changed_if_their_assets_changed as mark;

    let mut app = App::new();
    app.add_plugins((
        TaskPoolPlugin::default(),
        AssetPlugin::default(),
        MeshPlugin,
        TransformPlugin,
        VisibilityPlugin,
        SpritePlugin,
    ));
    // VisibilityPlugin declares this pair ambiguous. Exercise each legal
    // order explicitly, independent of the scheduler's tie breaking.
    if early {
        app.configure_sets(bevy_app::PostUpdate, CalculateBounds.before(mark));
    } else {
        app.configure_sets(bevy_app::PostUpdate, CalculateBounds.after(mark));
    }
    app.init_resource::<bevy_picking::backend::ray::RayMap>()
        .add_message::<bevy_picking::backend::PointerHits>()
        .init_resource::<Assets<bevy_image::Image>>()
        .add_systems(Last, snapshot);
    let handles: Vec<_> = (0..64)
        .map(|i| app.world_mut().resource_mut::<Assets<Mesh>>().add(make(i)))
        .collect();
    let mut ids = Vec::new();
    for i in 0..1024 {
        let h = handles[(i / 2) % 64].clone();
        let mut e = app.world_mut().spawn_empty();
        if i % 2 == 0 {
            e.insert(Mesh2d(h));
        } else {
            e.insert(Mesh3d(h));
        }
        match i / 128 {
            1 => {
                e.insert(NoAutoAabb);
            }
            2 => {
                e.insert(NoFrustumCulling);
            }
            _ => {}
        }
        ids.push(e.id());
    }
    app.insert_resource(Scene {
        ids: ids.clone(),
        bytes: Vec::new(),
    });
    for frame in 0..5 {
        if frame == 1 {
            let mut assets = app.world_mut().resource_mut::<Assets<Mesh>>();
            for (i, h) in handles.iter().enumerate() {
                match i % 4 {
                    0 => assets.get_mut(h).unwrap().translate_by(Vec3::Z),
                    1 => assets.get_mut(h).unwrap().translate_by(Vec3::ZERO),
                    2 => {
                        *assets.get_mut(h).unwrap() = make(5);
                    }
                    _ => {}
                }
            }
        }
        if frame == 2 {
            for (i, id) in ids.iter().enumerate() {
                let mut e = app.world_mut().entity_mut(*id);
                match i / 128 {
                    1 => {
                        e.remove::<NoAutoAabb>();
                    }
                    2 => {
                        e.remove::<NoFrustumCulling>();
                    }
                    3 => {
                        e.remove::<Aabb>();
                    }
                    4 | 5 => {
                        let h = handles[if i / 128 == 4 { 4 } else { i / 2 % 64 }].clone();
                        if i % 2 == 0 {
                            e.insert(Mesh2d(h));
                        } else {
                            e.insert(Mesh3d(h));
                        }
                    }
                    _ => {}
                }
            }
        }
        app.update();
    }
    out.write_all(&app.world().resource::<Scene>().bytes)
}

fn main() -> io::Result<()> {
    let mut out = io::BufWriter::new(io::stdout().lock());
    run(&mut out, true)?;
    run(&mut out, false)?;
    out.flush()
}
