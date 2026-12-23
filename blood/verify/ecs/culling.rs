use bevy_app::{App, Last, TaskPoolPlugin};
use bevy_camera::{
    primitives::{Aabb, Frustum, Sphere},
    visibility::{
        NoCpuCulling, NoFrustumCulling, RenderLayers, ViewVisibility, Visibility, VisibilityClass,
        VisibilityPlugin, VisibilityRange, VisibilityRangePlugin, VisibleEntities,
    },
    Camera,
};
use bevy_ecs::prelude::*;
use bevy_math::{Mat4, Vec3, Vec3A};
use bevy_shape::ViewFrustum;
use bevy_transform::{components::Transform, TransformPlugin};
use std::any::TypeId;

#[derive(Resource)]
struct Scene {
    ids: Vec<Entity>,
    views: [Entity; 2],
}
fn snapshot(scene: Res<Scene>, q: Query<Ref<ViewVisibility>>, lists: Query<&VisibleEntities>) {
    let mut visible = 0;
    let mut changed = 0;
    for (i, id) in scene.ids.iter().enumerate() {
        let v = q.get(*id).unwrap();
        if v.get() {
            visible |= 1 << i;
        }
        if v.is_changed() {
            changed |= 1 << i;
        }
    }
    print!("{visible} {changed}");
    for id in scene.views {
        let list = lists.get(id).unwrap();
        for class in [TypeId::of::<u32>(), TypeId::of::<String>()] {
            let mut mask = 0;
            for e in list.get(class) {
                mask |= 1 << scene.ids.iter().position(|a| a == e).unwrap();
            }
            print!(" {mask}");
        }
    }
    println!();
}
fn main() {
    for case in 0..64 {
        let mut app = App::new();
        app.add_plugins((
            TaskPoolPlugin::default(),
            bevy_asset::AssetPlugin::default(),
            bevy_mesh::MeshPlugin,
            TransformPlugin,
            VisibilityPlugin,
        ));
        if case & 32 != 0 {
            app.add_plugins(VisibilityRangePlugin);
        }
        app.add_systems(Last, snapshot);
        let w = app.world_mut();
        let f = Frustum(ViewFrustum::from_clip_from_world(&Mat4::IDENTITY));
        let a = w.spawn((Camera::default(), f)).id();
        let b = w
            .spawn((Camera::default(), f, RenderLayers::from_layers(&[65, 130])))
            .id();
        let mut ids = Vec::new();
        for j in 0..10 {
            let mut object = w.spawn((
                Transform::from_xyz(if j & 1 == 0 { 0. } else { 4. }, 0., 0.),
                Visibility::Inherited,
            ));
            if j != 9 {
                let mut classes = VisibilityClass::default();
                classes.push(TypeId::of::<u32>());
                if j % 3 == 0 {
                    classes.push(TypeId::of::<String>());
                }
                object.insert(classes);
            }
            if j != 0 && j != 8 {
                object.insert(RenderLayers::from_layers(&[if j % 3 == 1 {
                    65
                } else if j % 3 == 2 {
                    130
                } else {
                    0
                }]));
            }
            if j < 6 {
                object.insert(Aabb::from_min_max(Vec3::splat(-0.25), Vec3::splat(0.25)));
            }
            if j >= 5 && j <= 7 {
                object.insert(Sphere {
                    center: if j == 6 { Vec3A::Y * 2. } else { Vec3A::ZERO },
                    radius: 0.25,
                });
            }
            if j == 1 && case & 1 != 0 {
                object.insert(NoFrustumCulling);
            }
            if j == 3 && case & 2 != 0 {
                object.insert(NoCpuCulling);
            }
            if j % 2 == 0 || j == 9 {
                object.insert(VisibilityRange {
                    start_margin: 1.0..1.25,
                    end_margin: 3.75..4.0,
                    use_aabb: j % 4 == 0,
                });
            }
            if j == 4 {
                object.insert(Aabb::from_min_max(
                    Vec3::splat(-0.5),
                    Vec3::new(1.5, 0.5, 0.5),
                ));
            }
            ids.push(object.id());
        }
        if case & 4 != 0 {
            w.entity_mut(b).insert(NoCpuCulling);
        }
        w.insert_resource(Scene {
            ids: ids.clone(),
            views: [a, b],
        });
        for frame in 0..16 {
            let w = app.world_mut();
            w.get_mut::<Camera>(a).unwrap().is_active = frame % 5 != 2;
            w.get_mut::<Camera>(b).unwrap().is_active = frame % 4 != 1;
            w.get_mut::<Transform>(a).unwrap().translation.x = (frame % 6) as f32;
            w.get_mut::<Transform>(b).unwrap().translation.x = (frame % 8) as f32 * 0.5;
            let active = if (frame + case) % 4 == 0 {
                RenderLayers::none()
            } else if frame & 2 == 0 {
                RenderLayers::default()
            } else {
                RenderLayers::from_layers(&[0, 65])
            };
            w.entity_mut(a).insert(active);
            if frame == 3 {
                w.entity_mut(ids[2]).insert(Visibility::Hidden);
            }
            if frame == 5 {
                w.entity_mut(ids[2]).insert(Visibility::Visible);
            }
            if frame == 6 {
                w.entity_mut(ids[0])
                    .insert(Transform::from_xyz(1.25, 0., 0.));
            }
            if frame == 8 && case & 8 != 0 {
                w.entity_mut(ids[4])
                    .insert(Transform::from_xyz(0., 0., -9.));
            }
            if frame == 9 && case & 16 != 0 {
                w.entity_mut(ids[1])
                    .insert(RenderLayers::from_layers(&[0, 130]));
            }
            if frame == 11 && case & 32 != 0 {
                w.entity_mut(ids[6]).insert(NoFrustumCulling);
            }
            if frame == 13 {
                w.entity_mut(ids[3]).remove::<NoCpuCulling>();
            }
            app.update();
        }
    }
}
