use bevy_app::{App, Last, PostUpdate, TaskPoolPlugin};
use bevy_camera::visibility::{
    InheritedVisibility, NoCpuCulling, SetViewVisibility, ViewVisibility, Visibility,
    VisibilityPlugin, VisibilitySystems,
};
use bevy_ecs::prelude::*;
use bevy_transform::{
    components::{GlobalTransform, Transform},
    TransformPlugin,
};
use std::fmt::Write;
#[derive(Resource)]
struct Scene {
    ids: [Entity; 4],
    frame: u32,
    case: u32,
}
fn mark(state: Res<Scene>, mut q: Query<&mut ViewVisibility, Without<NoCpuCulling>>) {
    for (i, &id) in state.ids.iter().enumerate() {
        let Ok(mut v) = q.get_mut(id) else { continue };
        for j in 0..2 {
            if (state.frame + state.case + i as u32 + j) % 5 < 2 {
                v.set_visible();
            }
        }
    }
}
fn snapshot(
    state: Res<Scene>,
    q: Query<(
        Ref<GlobalTransform>,
        Ref<InheritedVisibility>,
        Ref<ViewVisibility>,
    )>,
) {
    let mut row = String::new();
    for &id in &state.ids {
        let (t, h, v) = q.get(id).unwrap();
        write!(
            row,
            "{}:{}{}{}{}{};",
            t.translation().x.to_bits(),
            h.get() as u8,
            v.get() as u8,
            t.is_changed() as u8,
            h.is_changed() as u8,
            v.is_changed() as u8
        )
        .unwrap();
    }
    println!("{row}");
}
fn local(x: f32) -> Transform {
    Transform::from_xyz(x, 0., 0.)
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
        app.add_systems(PostUpdate, mark.in_set(VisibilitySystems::CheckVisibility));
        app.add_systems(Last, snapshot);
        let w = app.world_mut();
        let a = w
            .spawn((
                local(1.),
                if case & 1 != 0 {
                    Visibility::Hidden
                } else {
                    Visibility::Inherited
                },
            ))
            .id();
        let b = w
            .spawn((
                local(2.),
                if case & 2 != 0 {
                    Visibility::Visible
                } else {
                    Visibility::Inherited
                },
            ))
            .id();
        let c = w
            .spawn((
                local(4.),
                if case & 4 != 0 {
                    Visibility::Hidden
                } else {
                    Visibility::Inherited
                },
            ))
            .id();
        let d = w.spawn((local(8.), Visibility::Inherited)).id();
        w.entity_mut(a).add_child(b);
        w.entity_mut(b).add_child(c);
        if case & 8 != 0 {
            w.entity_mut(c).insert(NoCpuCulling);
        }
        w.insert_resource(Scene {
            ids: [a, b, c, d],
            frame: 0,
            case,
        });
        for frame in 0..16 {
            let w = app.world_mut();
            w.resource_mut::<Scene>().frame = frame;
            match frame {
                2 => {
                    w.entity_mut(a).insert((local(3.), Visibility::Hidden));
                }
                3 => {
                    w.entity_mut(b).insert(Visibility::Inherited);
                }
                4 => {
                    w.entity_mut(d).add_child(b);
                }
                5 => {
                    w.entity_mut(b).insert(local(2.));
                    w.entity_mut(d).insert(local(8.));
                }
                6 => {
                    w.entity_mut(b).remove::<ChildOf>();
                }
                7 => {
                    w.entity_mut(c).remove::<NoCpuCulling>();
                    w.entity_mut(c).insert(Visibility::Inherited);
                }
                8 => {
                    w.entity_mut(d).insert((local(11.), Visibility::Hidden));
                    w.entity_mut(d).add_child(b);
                }
                9 if case & 16 != 0 => {
                    w.entity_mut(b).insert((local(5.), Visibility::Visible));
                    w.entity_mut(c).insert(NoCpuCulling);
                }
                10 => {
                    w.entity_mut(c).remove::<ChildOf>();
                }
                11 if case & 32 != 0 => {
                    w.entity_mut(c).insert(local(4.));
                    w.entity_mut(a).add_child(c);
                }
                12 => {
                    w.entity_mut(a).insert(Visibility::Visible);
                    w.entity_mut(d).insert(Visibility::Visible);
                }
                13 => {
                    w.entity_mut(b).add_child(c);
                    w.entity_mut(b).insert((local(9.), Visibility::Hidden));
                }
                14 => {
                    w.entity_mut(b).remove::<ChildOf>();
                    w.entity_mut(b).insert(Visibility::Inherited);
                }
                _ => {}
            }
            app.update();
        }
    }
}
