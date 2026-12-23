use bevy_asset::{AssetEvent, Assets};
use bevy_ecs::{prelude::*, reflect::AppTypeRegistry};
use bevy_world_serialization::{
    world_instance_spawner_system, DynamicEntity, DynamicWorld, WorldAsset, WorldInstanceReady,
    WorldInstanceSpawner,
};

#[derive(Component, bevy_reflect::Reflect)]
#[reflect(Component)]
struct Link {
    #[entities]
    target: Entity,
}

#[derive(Resource, Default)]
struct Trace(String);

#[derive(Resource, Default)]
struct Ready(Vec<WorldInstanceReady>);

fn scene(n: u32) -> DynamicWorld {
    DynamicWorld {
        entities: (0..n)
            .map(|i| DynamicEntity {
                entity: Entity::from_raw_u32(20 + i).unwrap(),
                components: vec![Box::new(Link {
                    target: Entity::from_raw_u32(20 + i).unwrap(),
                })],
            })
            .collect(),
        resources: vec![],
    }
}
fn asset(n: u32) -> WorldAsset {
    let mut w = World::new();
    for _ in 0..n {
        let id = w.spawn_empty().id();
        w.entity_mut(id).insert(Link { target: id });
    }
    WorldAsset::new(w)
}
fn main() {
    for i in 0..64 {
        let mut w = World::new();
        let mut s = WorldInstanceSpawner::default();
        let mut d = Assets::<DynamicWorld>::default();
        let mut c = Assets::<WorldAsset>::default();
        let parent = w.spawn_empty().id();
        let h = d.reserve_handle();
        let k = c.add(asset(1));
        let key = h.id();
        let other = k.id();
        if i & 4 == 0 {
            d.insert(key, scene(2)).unwrap();
        }
        let b = if i & 2 != 0 {
            s.spawn_as_child(k, parent)
        } else {
            s.spawn(k)
        };
        let a = if i & 1 != 0 {
            s.spawn_dynamic_as_child(h, parent)
        } else {
            s.spawn_dynamic(h)
        };
        let registry = AppTypeRegistry::default();
        registry.write().register::<Link>();
        w.insert_resource(registry);
        w.init_resource::<Trace>();
        macro_rules! watch {
            ($event:ty,$kind:literal) => {
                w.add_observer(|e: On<$event>, q: Query<&Link>, mut t: ResMut<Trace>| {
                    assert_eq!(q.get(e.entity).unwrap().target, e.entity);
                    t.0.push($kind);
                });
            };
        }
        watch!(Add<Link>, 'A');
        watch!(Insert<Link>, 'I');
        watch!(Despawn<Link>, 'X');
        watch!(Discard<Link>, 'D');
        watch!(Remove<Link>, 'R');
        w.insert_resource(d);
        w.insert_resource(c);
        w.insert_resource(s);
        w.init_resource::<Ready>();
        w.init_resource::<Messages<AssetEvent<DynamicWorld>>>();
        w.init_resource::<Messages<AssetEvent<WorldAsset>>>();
        w.add_observer(
            |ev: On<WorldInstanceReady>,
             mut q: ResMut<Ready>,
             s: Res<WorldInstanceSpawner>,
             mut t: ResMut<Trace>| {
                assert!(s.instance_is_ready(ev.event().instance_id));
                q.0.push(*ev.event());
                t.0.push('Q');
            },
        );
        w.flush();
        for frame in 0..12 {
            if frame == 0 {
                w.write_message(AssetEvent::Added { id: other });
                w.write_message(AssetEvent::Added { id: key });
            }
            if frame == 1 && i & 8 != 0 {
                w.despawn(parent);
            }
            if frame == 2 && i & 4 != 0 {
                w.resource_mut::<Assets<DynamicWorld>>()
                    .insert(key, scene(2))
                    .unwrap();
            }
            if frame == 3 && i & 16 != 0 {
                w.write_message(AssetEvent::Modified { id: key });
            }
            if frame == 4 || frame == 5 || frame == 9 {
                w.resource_mut::<Assets<DynamicWorld>>()
                    .insert(key, scene(if frame == 4 { 3 } else { 1 }))
                    .unwrap();
                w.resource_mut::<Assets<WorldAsset>>()
                    .insert(other, asset(if frame == 4 { 2 } else { 3 }))
                    .unwrap();
                w.write_message(AssetEvent::Modified { id: key });
                w.write_message(AssetEvent::Modified { id: other });
                w.write_message(AssetEvent::Modified { id: key });
            }
            if frame == 9 && i & 32 != 0 {
                let mut s = w.resource_mut::<WorldInstanceSpawner>();
                s.despawn_dynamic(key);
                s.despawn_instance(b);
            }
            if frame == 11 {
                let mut s = w.resource_mut::<WorldInstanceSpawner>();
                s.despawn(other);
                s.despawn_instance(a);
            }
            world_instance_spawner_system(&mut w);
            w.flush();
            let s = w.resource::<WorldInstanceSpawner>();
            let mut code = 0;
            for event in &w.resource::<Ready>().0 {
                let kind = if event.instance_id == a {
                    1
                } else {
                    assert_eq!(event.instance_id, b);
                    3
                };
                assert!(event.entity == parent || event.entity == Entity::PLACEHOLDER);
                code = code * 10 + kind + (event.entity == parent) as usize;
            }
            let children = w.get::<Children>(parent).map_or(0, |c| c.len());
            print!("{code} {children}");
            for id in [a, b] {
                let count = s.iter_instance_entities(id).count();
                let live = s
                    .iter_instance_entities(id)
                    .filter(|&e| w.entities().contains(e))
                    .count();
                print!(" {} {count} {live}", s.instance_is_ready(id));
            }
            println!("|{}", std::mem::take(&mut w.resource_mut::<Trace>().0));
            w.resource_mut::<Ready>().0.clear();
        }
    }
}
