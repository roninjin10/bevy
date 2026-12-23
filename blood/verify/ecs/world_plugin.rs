use bevy_app::{App, TaskPoolPlugin};
use bevy_asset::{AssetPlugin, Assets};
use bevy_ecs::prelude::*;
use bevy_world_serialization::{
    DynamicEntity, DynamicWorld, WorldAsset, WorldInstanceReady, WorldInstanceSpawner,
    WorldSerializationPlugin,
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
    for i in 0..16 {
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
        let parent = w.spawn_empty().id();
        let h = w.resource_mut::<Assets<DynamicWorld>>().add(scene(1));
        let k = w.resource_mut::<Assets<WorldAsset>>().add(asset(2));
        let mut s = w.resource_mut::<WorldInstanceSpawner>();
        let a = s.spawn_dynamic_as_child(h.clone(), parent);
        let b = s.spawn(k.clone());
        for f in 0..16 {
            if f == 4 + i % 4 || f == 11 {
                app.world_mut()
                    .resource_mut::<Assets<DynamicWorld>>()
                    .insert(h.id(), scene(1 + f % 4))
                    .unwrap();
            }
            if f == 4 + i / 4 || f == 11 {
                app.world_mut()
                    .resource_mut::<Assets<WorldAsset>>()
                    .insert(k.id(), asset(f % 4))
                    .unwrap();
            }
            app.update();
            let w = app.world_mut();
            let mut code = 0;
            for event in w.resource::<Ready>().0.iter() {
                if event.instance_id == a {
                    assert_eq!(event.entity, parent);
                    code = code * 10 + 1;
                } else {
                    assert_eq!(event.instance_id, b);
                    assert_eq!(event.entity, Entity::PLACEHOLDER);
                    code = code * 10 + 2;
                }
            }
            let s = w.resource::<WorldInstanceSpawner>();
            println!(
                "{code} {} {} {}",
                s.iter_instance_entities(a).count(),
                s.iter_instance_entities(b).count(),
                w.get::<Children>(parent).map_or(0, |c| c.len())
            );
            w.resource_mut::<Ready>().0.clear();
        }
    }
}
