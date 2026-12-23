use bevy_asset::Assets;
use bevy_ecs::{prelude::*, reflect::AppTypeRegistry};
use bevy_reflect::Reflect;
use bevy_world_serialization::{
    DynamicEntity, DynamicWorld, InstanceId, WorldAsset, WorldInstanceSpawner,
};

#[derive(Component, Reflect)]
#[reflect(Component)]
struct Link {
    #[entities]
    target: Entity,
}

fn scene(n: u32, external: bool) -> DynamicWorld {
    DynamicWorld {
        resources: vec![],
        entities: (0..n)
            .map(|i| {
                let entity = Entity::from_raw_u32(100 + i).unwrap();
                let target = if external && i == 0 {
                    Entity::from_raw_u32(900).unwrap()
                } else {
                    entity
                };
                DynamicEntity {
                    entity,
                    components: vec![Box::new(Link { target })],
                }
            })
            .collect(),
    }
}

#[derive(Default, Resource)]
struct Trace(String);

fn sample(w: &World, s: &WorldInstanceSpawner, ids: [InstanceId; 3], old: &[Entity]) {
    let mut fields = Vec::new();
    for id in ids {
        let mut live = 0;
        let mut same = 0;
        let mut dead = 0;
        let mut total = 0;
        for e in s.iter_instance_entities(id) {
            total += 1;
            if w.entities().contains(e) {
                live += 1;
            }
            if let Some(link) = w.get::<Link>(e) {
                if link.target == e {
                    same += 1;
                }
                if !w.entities().contains(link.target) {
                    dead += 1;
                }
            }
        }
        fields.push(format!(
            "{} {total} {live} {same} {dead}",
            s.instance_is_ready(id)
        ));
    }
    println!(
        "{} {} {}",
        fields.join(" "),
        old.iter().filter(|&&e| w.entities().contains(e)).count(),
        w.resource::<Trace>().0
    );
}

fn main() {
    let reg = AppTypeRegistry::default();
    reg.write().register::<Link>();
    for i in 0..128 {
        let mut w = World::new();
        let mut s = WorldInstanceSpawner::default();
        w.insert_resource(reg.clone());
        w.init_resource::<Trace>();
        macro_rules! watch {
            ($event:ty,$kind:literal) => {
                w.add_observer(|e: On<$event>, q: Query<&Link>, mut t: ResMut<Trace>| {
                    assert!(q.get(e.entity).is_ok());
                    t.0.push($kind);
                });
            };
        }
        watch!(Add<Link>, 'A');
        watch!(Insert<Link>, 'I');
        watch!(Despawn<Link>, 'X');
        watch!(Discard<Link>, 'D');
        watch!(Remove<Link>, 'R');
        let mut d = Assets::<DynamicWorld>::default();
        let mut c = Assets::<WorldAsset>::default();
        let h = d.add(scene(i % 4, i & 4 != 0));
        let mut src = World::new();
        for _ in 0..(1 + i % 3) {
            let e = src.spawn_empty().id();
            src.entity_mut(e).insert(Link { target: e });
        }
        let k = c.add(WorldAsset::new(src));
        w.insert_resource(d);
        w.insert_resource(c);
        let a = s.spawn_dynamic_sync(&mut w, h.id()).unwrap();
        let b = s.spawn_dynamic_sync(&mut w, h.id()).unwrap();
        let z = s.spawn_sync(&mut w, k.id()).unwrap();
        let ids = [a, b, z];
        let old = ids
            .iter()
            .flat_map(|&id| s.iter_instance_entities(id))
            .collect::<Vec<_>>();
        sample(&w, &s, ids, &old);
        if i & 8 != 0 {
            s.unregister_instance(a);
        } else {
            s.despawn_instance_sync(&mut w, &a);
        }
        if i & 16 != 0 {
            s.despawn_instance_sync(&mut w, &z);
        }
        sample(&w, &s, ids, &old);
        w.resource_mut::<Assets<DynamicWorld>>()
            .insert(h.id(), scene(3 - i % 4, i & 4 == 0))
            .unwrap();
        if i & 32 != 0 {
            s.update_spawned_dynamic_worlds(&mut w, &[h.id()]).unwrap();
        }
        if i & 64 != 0 {
            s.update_spawned_instances(&mut w, &[k.id()]).unwrap();
        }
        sample(&w, &s, ids, &old);
        s.despawn_dynamic_sync(&mut w, h.id()).unwrap();
        s.despawn_sync(&mut w, k.id()).unwrap();
        sample(&w, &s, ids, &old);
    }
}
