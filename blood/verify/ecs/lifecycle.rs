use bevy_ecs::reflect::{ReflectBundle, ReflectCommandExt};
use bevy_ecs::{archetype::Archetype, prelude::*};
use bevy_reflect::{PartialReflect, Reflect, TypePath};
use std::fmt::Write;
#[derive(Bundle, Reflect)]
#[reflect(Bundle)]
struct Pair {
    dense: A,
    sparse: S,
}

#[derive(Component, Reflect)]
#[reflect(Component)]
struct A(u32);
#[derive(Component, Reflect)]
#[reflect(Component)]
#[component(storage = "SparseSet")]
struct S(u32);
#[derive(Resource, Default)]
struct Trace(String);

fn snapshot(w: &mut World, e: Entity) {
    let a = w.get::<A>(e).map_or(0, |a| a.0);
    let s = w.get::<S>(e).map_or(0, |s| s.0);
    println!("{a}{s}{}", std::mem::take(&mut w.resource_mut::<Trace>().0));
}
fn main() {
    let types = AppTypeRegistry::default();
    types.write().register::<Pair>();
    for n in 0..256 {
        let mut w = World::new();
        w.init_resource::<Trace>();
        w.insert_resource(types.clone());
        let a = w.register_component::<A>();
        let s = w.register_component::<S>();
        let mask = move |arch: Option<&Archetype>| {
            arch.map_or(9, |ar| {
                u8::from(ar.contains(a)) + 2 * u8::from(ar.contains(s))
            })
        };
        macro_rules! listener {
            ($pattern:ty, $code:literal) => {
                move |on: On<$pattern>,
                      q: Query<(Option<&A>, Option<&S>)>,
                      mut trace: ResMut<Trace>| {
                    let ev = on.trigger();
                    let mut keys = 0;
                    for &key in ev.components {
                        if key == a {
                            keys = keys * 10 + 1;
                        }
                        if key == s {
                            keys = keys * 10 + 2;
                        }
                    }
                    let (x, y) = q.get(on.entity).unwrap();
                    write!(
                        trace.0,
                        " {}{}-{}{}-{}{}",
                        $code,
                        keys,
                        mask(ev.old_archetype),
                        mask(ev.new_archetype),
                        x.map_or(0, |v| v.0),
                        y.map_or(0, |v| v.0)
                    )
                    .unwrap();
                }
            };
        }
        w.add_observer(listener!(Add<(A, S)>, "A"));
        w.add_observer(listener!(Insert<(A, S)>, "I"));
        w.add_observer(listener!(Discard<(A, S)>, "D"));
        w.add_observer(listener!(Remove<(A, S)>, "R"));
        w.add_observer(listener!(Despawn<(A, S)>, "X"));
        w.add_observer(listener!(bevy_ecs::lifecycle::AddEvent, "a"));
        w.add_observer(listener!(bevy_ecs::lifecycle::DiscardEvent, "d"));
        w.add_observer(listener!(bevy_ecs::lifecycle::RemoveEvent, "r"));
        w.add_observer(listener!(bevy_ecs::lifecycle::DespawnEvent, "x"));
        w.add_observer(listener!(bevy_ecs::lifecycle::InsertEvent, "i"));
        let e = match n & 3 {
            0 => w.spawn_empty().id(),
            1 => w.spawn(A(1)).id(),
            2 => w.spawn(S(2)).id(),
            _ => w.spawn((S(2), A(1))).id(),
        };
        snapshot(&mut w, e);
        if n & 128 != 0 {
            w.spawn(Observer::new(listener!(Insert<(A, S)>, "L")).with_entity(e));
            w.flush();
            // Only record operations on the gameplay bundles.
            w.resource_mut::<Trace>().0.clear();
        }
        match (n >> 2) & 3 {
            0 => w.entity_mut(e).insert((A(3), S(4))),
            1 => w.entity_mut(e).insert((S(4), A(3))),
            2 => w.entity_mut(e).insert(A(3)),
            _ => w.entity_mut(e).insert(S(4)),
        };
        snapshot(&mut w, e);
        match (n >> 4) & 7 {
            0 => {}
            1 => {
                w.entity_mut(e).remove::<A>();
            }
            2 => {
                w.entity_mut(e).remove::<S>();
            }
            3 => {
                w.entity_mut(e).remove::<(S, A)>();
            }
            4 => {
                let _ = w.entity_mut(e).take::<(A, S)>();
            }
            5 => {
                let _ = w.entity_mut(e).take::<(S, A)>();
            }
            6 => {
                let _ = w.entity_mut(e).take::<A>();
            }
            _ => {
                w.entity_mut(e).insert(A(5));
            }
        }
        snapshot(&mut w, e);
        w.despawn(e);
        snapshot(&mut w, e);
        let mut commands = w.commands();
        let next = match n & 3 {
            0 => commands.spawn_empty().id(),
            1 => commands.spawn(A(1)).id(),
            2 => commands.spawn(S(2)).id(),
            _ => commands.spawn((A(1), S(2))).id(),
        };
        let mut queued = commands.entity(next);
        if n & 4 != 0 {
            queued.try_insert_if_new(A(3));
        } else {
            queued.try_insert(A(3));
        }
        if n & 8 != 0 {
            queued.try_remove::<S>();
        }
        if n & 16 != 0 {
            queued.try_insert((A(5), S(6)));
        }
        if n & 32 != 0 {
            queued.try_remove::<(S, A)>();
        }
        if n & 64 != 0 {
            queued.try_despawn();
        }
        if n & 128 != 0 {
            queued.try_insert(S(7));
        }
        w.flush();
        snapshot(&mut w, next);
        let target = if n & 64 == 0 {
            next
        } else {
            w.spawn_empty().id()
        };
        let mut cmds = w.commands();
        let mut entity = cmds.entity(target);
        if n & 1 != 0 {
            entity.insert_reflect(Box::new(A(5)));
        }
        if n & 2 != 0 {
            entity.remove_reflect(S::type_path());
        }
        if n & 4 != 0 {
            entity.insert_reflect(
                Pair {
                    dense: A(8),
                    sparse: S(9),
                }
                .to_dynamic()
                .unwrap(),
            );
        }
        if n & 8 != 0 {
            entity.try_insert(S(3));
        }
        if n & 16 != 0 {
            entity.remove_reflect(A::type_path());
        }
        if n & 32 != 0 {
            entity.remove_reflect(Pair::type_path());
        }
        w.flush();
        snapshot(&mut w, target);
        if n & 128 != 0 {
            let _ = w.entity_mut(target).take_reflect(Pair::type_path().into());
        } else {
            w.entity_mut(target).remove_reflect(S::type_path().into());
        }
        snapshot(&mut w, target);
    }
}
