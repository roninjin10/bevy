use bevy_app::{App, TaskPoolPlugin};
use bevy_asset::AssetPlugin;
use bevy_ecs::prelude::*;
use bevy_scene::{Ready, ScenePlugin, prelude::*};
use std::io::{self, Write};

#[derive(Resource, Default)]
struct Trace(Vec<Entity>);

fn record(out: &mut impl Write, data: &[u8]) -> io::Result<()> {
    out.write_all(&u16::try_from(data.len()).unwrap().to_le_bytes())?;
    out.write_all(data)
}

fn main() -> io::Result<()> {
    let mut app = App::new();
    app.add_plugins((
        TaskPoolPlugin::default(),
        AssetPlugin::default(),
        ScenePlugin,
    ))
    .init_resource::<Trace>()
    .add_observer(|ready: On<Ready>, mut trace: ResMut<Trace>| trace.0.push(ready.entity));
    app.finish();
    app.cleanup();
    let mut out = io::stdout().lock();
    for case in 0..128 {
        let roots = case % 4;
        let branches = (case / 4) % 4;
        let leaves = (case / 16) % 4;
        let leaf = vec!["#Leaf"; leaves].join(" -- ");
        let branch = format!("#Branch Children[{leaf}]");
        let mut children = vec![branch; branches];
        children.push("#Tail".into());
        let root = format!("#Root Children[{}]", children.join(" -- "));
        let source = format!("[{}]", vec![root; roots].join(" -- "));
        let scenes = (0..roots)
            .map(|_| {
                let sub = (0..branches)
                    .map(|_| {
                        let tips = (0..leaves).map(|_| bsn! { #Leaf }).collect::<Vec<_>>();
                        bsn! { #Branch Children[ {tips} ] }
                    })
                    .collect::<Vec<_>>();
                bsn! { #Root Children[ {sub} -- #Tail ] }
            })
            .collect::<Vec<_>>();
        if case < 64 {
            let ids = app.world_mut().spawn_scene_list(scenes).unwrap();
            assert_eq!(ids.len(), roots);
        } else {
            app.world_mut().queue_spawn_scene_list(scenes);
            assert!(app.world().resource::<Trace>().0.is_empty());
            app.update();
        }
        let world = app.world_mut();
        let events = std::mem::take(&mut world.resource_mut::<Trace>().0);
        assert_eq!(events.len(), roots * (2 + branches * (1 + leaves)));
        let index = |e: Entity| u8::try_from(events.iter().position(|&x| x == e).unwrap()).unwrap();
        let mut trace = Vec::new();
        for &id in &events {
            let entity = world.entity(id);
            let name = entity.get::<Name>().unwrap();
            trace.extend_from_slice(name.as_str().as_bytes());
            trace.push(0);
            trace.push(entity.get::<ChildOf>().map_or(255, |p| index(p.parent())));
            if let Some(children) = entity.get::<Children>() {
                trace.extend(children.iter().map(index));
            }
            trace.push(255);
        }
        record(&mut out, source.as_bytes())?;
        record(&mut out, &trace)?;
        for id in events {
            if world.entity(id).get::<ChildOf>().is_none() {
                world.despawn(id);
            }
        }
    }
    Ok(())
}
