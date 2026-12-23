use bevy_app::{App, TaskPoolPlugin};
use bevy_asset::{
    io::{memory::MemoryAssetReader, AssetSourceBuilder, AssetSourceId},
    AssetApp, AssetEvent, AssetLoadError, AssetLoadFailedEvent, AssetPlugin, AssetServer, Assets,
    LoadState,
};
use bevy_ecs::{prelude::Messages, reflect::AppTypeRegistry};
use bevy_world_serialization::{DynamicWorld, WorldAssetLoader};
use std::path::Path;

fn main() {
    for path in ["room.scn", "level.v2.scn.ron"] {
        let reader = MemoryAssetReader::default();
        let root = reader.root.clone();
        let mut app = App::new();
        app.register_asset_source(
            AssetSourceId::Default,
            AssetSourceBuilder::new(move || Box::new(reader.clone())),
        )
        .add_plugins((TaskPoolPlugin::default(), AssetPlugin::default()))
        .init_asset::<DynamicWorld>()
        .init_asset_loader::<WorldAssetLoader>();
        app.world()
            .resource::<AppTypeRegistry>()
            .write()
            .register::<u32>();
        let server = app.world().resource::<AssetServer>().clone();
        let base = Path::new(path);
        root.insert_asset_text(base, "(entities:{},resources:{})");
        let handle = server.load::<DynamicWorld>(path);
        let id = handle.id();
        for i in 0..64 {
            if i != 0 {
                match i % 8 {
                    1 => root.insert_asset(base, vec![255]),
                    3 => root.insert_asset_text(base, "(entities:{},resources:{\"Unknown\":()})"),
                    5 => {
                        root.remove_asset(base);
                    }
                    7 => root.insert_asset_text(base, "(entities:"),
                    _ => root.insert_asset_text(
                        base,
                        &format!(
                            "(entities:{{\"{i}v1\":(components:{{}})}},resources:{{\"u32\":{i}}})"
                        ),
                    ),
                };
                server.reload(path);
            }
            let mut events = String::new();
            let mut errors = String::new();
            for _ in 0..1000 {
                app.update();
                for event in app
                    .world_mut()
                    .resource_mut::<Messages<AssetEvent<DynamicWorld>>>()
                    .drain()
                {
                    events.push(match event {
                        AssetEvent::Added { id: x } if x == id => 'A',
                        AssetEvent::Modified { id: x } if x == id => 'M',
                        AssetEvent::LoadedWithDependencies { id: x } if x == id => 'L',
                        e => panic!("{e:?}"),
                    });
                }
                for event in app
                    .world_mut()
                    .resource_mut::<Messages<AssetLoadFailedEvent<DynamicWorld>>>()
                    .drain()
                {
                    assert_eq!(event.id, id);
                    errors.push(match event.error {
                        AssetLoadError::AssetLoaderError(_) => 'D',
                        AssetLoadError::AssetReaderError(_) => 'R',
                        e => panic!("{e:?}"),
                    });
                }
                if !errors.is_empty() || !events.is_empty() {
                    break;
                }
                std::thread::yield_now();
            }
            let scene = app
                .world()
                .resource::<Assets<DynamicWorld>>()
                .get(id)
                .unwrap();
            let entity = scene.entities.first().map_or(0, |e| e.entity.to_bits());
            let n = scene
                .resources
                .first()
                .map_or(0, |v| *v.try_downcast_ref::<u32>().unwrap());
            println!(
                "{path} {i} {} {entity} {n} {errors} {events}",
                matches!(server.load_state(id), LoadState::Loaded)
            );
        }
    }
}
