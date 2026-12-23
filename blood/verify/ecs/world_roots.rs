use bevy_app::{App, TaskPoolPlugin};
use bevy_asset::{AssetPlugin, Assets};
use bevy_ecs::prelude::*;
use bevy_world_serialization::{
    DynamicEntity, DynamicWorld, DynamicWorldRoot, WorldAsset, WorldAssetRoot, WorldInstance,
    WorldInstanceReady, WorldInstanceSpawner, WorldSerializationPlugin,
};

#[derive(Resource, Default)]
struct Ready(Vec<WorldInstanceReady>);

fn scene(n: u32) -> DynamicWorld {
    DynamicWorld {
        entities: (0..n)
            .map(|i| DynamicEntity {
                entity: Entity::from_raw_u32(20 + i).unwrap(),
                components: vec![],
            })
            .collect(),
        resources: vec![],
    }
}
fn asset(n: u32) -> WorldAsset {
    let mut w = World::new();
    for _ in 0..n {
        w.spawn_empty();
    }
    WorldAsset::new(w)
}
fn main() {
    for i in 0..64 {
        let mut app = App::new();
        app.add_plugins((
            TaskPoolPlugin::default(),
            AssetPlugin::default(),
            WorldSerializationPlugin,
        ));
        let w = app.world_mut();
        w.init_resource::<Ready>();
        w.add_observer(|event: On<WorldInstanceReady>, mut q: ResMut<Ready>| {
            q.0.push(*event.event())
        });
        let mut parent = w.spawn_empty().id();
        let a = w.resource_mut::<Assets<DynamicWorld>>().add(scene(1));
        let b = w.resource_mut::<Assets<DynamicWorld>>().add(scene(2));
        let c = w.resource_mut::<Assets<WorldAsset>>().add(asset(3));
        let d = w.resource_mut::<Assets<WorldAsset>>().add(asset(4));
        let mut prior = None;
        let mut previous = Vec::new();
        for frame in 0..8 {
            let w = app.world_mut();
            let dynamic = i & 1 == 0;
            let primary = |w: &mut World, e: Entity, second: bool| {
                if dynamic {
                    w.entity_mut(e).insert(DynamicWorldRoot(if second {
                        b.clone()
                    } else {
                        a.clone()
                    }));
                } else {
                    w.entity_mut(e).insert(WorldAssetRoot(if second {
                        d.clone()
                    } else {
                        c.clone()
                    }));
                }
            };
            let other = |w: &mut World, e: Entity| {
                if dynamic {
                    w.entity_mut(e).insert(WorldAssetRoot(c.clone()));
                } else {
                    w.entity_mut(e).insert(DynamicWorldRoot(a.clone()));
                }
            };
            let remove = |w: &mut World, e: Entity, is_dynamic: bool| {
                if is_dynamic {
                    w.entity_mut(e).remove::<DynamicWorldRoot>();
                } else {
                    w.entity_mut(e).remove::<WorldAssetRoot>();
                }
            };
            match frame {
                0 => {
                    primary(w, parent, false);
                    if i & 2 != 0 {
                        other(w, parent);
                    }
                }
                1 => remove(w, parent, !dynamic),
                2 => primary(w, parent, i & 4 != 0),
                3 if i & 8 != 0 => remove(w, parent, dynamic),
                4 => other(w, parent),
                5 => {
                    remove(w, parent, dynamic);
                    if i & 16 != 0 {
                        other(w, parent);
                    }
                }
                6 if i & 32 != 0 => {
                    w.despawn(parent);
                    parent = w.spawn_empty().id();
                }
                6 => remove(w, parent, !dynamic),
                7 => primary(w, parent, false),
                _ => {}
            }
            app.update();
            let w = app.world_mut();
            let s = w.resource::<WorldInstanceSpawner>();
            let id = w.get::<WorldInstance>(parent).map(|instance| **instance);
            let events = &w.resource::<Ready>().0;
            for event in events {
                assert_eq!(event.entity, parent);
                assert_eq!(Some(event.instance_id), id);
            }
            let children = w.get::<Children>(parent);
            let kept = previous
                .iter()
                .filter(|&&e| w.entities().contains(e))
                .count();
            println!(
                "{} {} {} {} {} {} {} {}",
                events.len(),
                id.is_some(),
                prior == id,
                id.is_some_and(|v| s.instance_is_ready(v)),
                prior.is_some_and(|v| s.instance_is_ready(v)),
                id.map_or(0, |v| s.iter_instance_entities(v).count()),
                children.map_or(0, |c| c.len()),
                kept
            );
            previous = children.map_or_else(Vec::new, |c| c.iter().collect());
            prior = id;
            w.resource_mut::<Ready>().0.clear();
        }
    }
}
