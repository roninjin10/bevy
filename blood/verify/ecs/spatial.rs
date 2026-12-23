use bevy_camera::visibility::{InheritedVisibility, ViewVisibility, Visibility};
use bevy_ecs::prelude::*;
use bevy_transform::components::{GlobalTransform, Transform};
use bevy_world_serialization::{DynamicWorldRoot, WorldAssetRoot};

#[derive(Resource, Default)]
struct Trace(String);

fn snapshot(w: &mut World, id: Entity) {
    let e = w.entity(id);
    let local = e
        .get::<Transform>()
        .map_or(u32::MAX, |v| v.translation.x.to_bits());
    let global = e
        .get::<GlobalTransform>()
        .map_or(u32::MAX, |v| v.translation().x.to_bits());
    let visibility = match e.get::<Visibility>() {
        None => '-',
        Some(Visibility::Inherited) => 'i',
        Some(Visibility::Visible) => 'v',
        Some(Visibility::Hidden) => 'h',
    };
    let inherited = e
        .get::<InheritedVisibility>()
        .map_or(-1, |v| v.get() as i32);
    let view = e.get::<ViewVisibility>().map_or(-1, |v| v.get() as i32);
    let mut ticks = String::new();
    macro_rules! tick {
        ($ty:ty) => {
            ticks.push(match e.get_ref::<$ty>() {
                None => '-',
                Some(r) if r.is_added() => 'a',
                Some(r) if r.is_changed() => 'c',
                Some(_) => '.',
            });
        };
    }
    tick!(Transform);
    tick!(GlobalTransform);
    tick!(Visibility);
    tick!(InheritedVisibility);
    tick!(ViewVisibility);
    let trace = std::mem::take(&mut w.resource_mut::<Trace>().0);
    println!("{local} {global} {visibility} {inherited} {view} {ticks}|{trace}");
    w.clear_trackers();
}
fn main() {
    for i in 0..256 {
        let mut w = World::new();
        let id = w.spawn_empty().id();
        w.init_resource::<Trace>();
        let t = w.register_component::<Transform>();
        let g = w.register_component::<GlobalTransform>();
        let v = w.register_component::<Visibility>();
        let h = w.register_component::<InheritedVisibility>();
        let z = w.register_component::<ViewVisibility>();
        macro_rules! listen {
            ($event:ident,$code:literal) => {
                w.add_observer(
                    move |event: On<
                        $event<(
                            Transform,
                            GlobalTransform,
                            Visibility,
                            InheritedVisibility,
                            ViewVisibility,
                        )>,
                    >,
                          mut trace: ResMut<Trace>| {
                        trace.0.push($code);
                        for &key in event.trigger().components {
                            if key == t {
                                trace.0.push('t')
                            } else if key == g {
                                trace.0.push('g')
                            } else if key == v {
                                trace.0.push('v')
                            } else if key == h {
                                trace.0.push('h')
                            } else if key == z {
                                trace.0.push('z')
                            }
                        }
                    },
                );
            };
        }
        listen!(Add, 'A');
        listen!(Insert, 'I');
        listen!(Discard, 'D');
        listen!(Remove, 'R');
        if i & 1 != 0 {
            w.entity_mut(id).insert(Transform::from_xyz(2., 0., 0.));
        }
        if i & 2 != 0 {
            w.entity_mut(id)
                .insert(GlobalTransform::from_xyz(3., 0., 0.));
        }
        if i & 4 != 0 {
            w.entity_mut(id).insert(Visibility::Hidden);
        }
        if i & 8 != 0 {
            w.entity_mut(id).insert(InheritedVisibility::VISIBLE);
        }
        if i & 16 != 0 {
            w.entity_mut(id).insert(ViewVisibility::VISIBLE);
        }
        snapshot(&mut w, id);
        let insert = |w: &mut World| {
            if i & 32 == 0 {
                w.entity_mut(id).insert(DynamicWorldRoot::default());
            } else {
                w.entity_mut(id).insert(WorldAssetRoot::default());
            }
        };
        insert(&mut w);
        snapshot(&mut w, id);
        if i & 64 != 0 {
            w.entity_mut(id).remove::<GlobalTransform>();
        }
        if i & 128 != 0 {
            w.entity_mut(id).remove::<ViewVisibility>();
        }
        insert(&mut w);
        snapshot(&mut w, id);
        w.entity_mut(id)
            .remove::<DynamicWorldRoot>()
            .remove::<WorldAssetRoot>();
        w.entity_mut(id)
            .insert((Transform::from_xyz(5., 0., 0.), Visibility::Visible));
        snapshot(&mut w, id);
    }
}
