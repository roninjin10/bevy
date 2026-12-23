use bevy_app::{App, TaskPoolPlugin};
use bevy_asset::{
    io::{memory::MemoryAssetReader, AssetSourceBuilder, AssetSourceId},
    Asset, AssetApp, AssetEvent, AssetPlugin, AssetServer, DependencyLoadState, Handle,
    LoadedFolder, RecursiveDependencyLoadState,
};
use bevy_ecs::prelude::Messages;
use bevy_reflect::TypePath;
use std::io::{self, Write};

#[derive(Asset, TypePath)]
struct Item {
    #[dependency]
    child: Option<Handle<Item>>,
}

fn snapshot(app: &mut App, folder: &Handle<LoadedFolder>, out: &mut impl Write) -> io::Result<()> {
    let server = app.world().resource::<AssetServer>();
    let (own, direct, recursive) = server.get_load_states(folder).unwrap();
    assert!(own.is_loaded());
    let mut ready = 0;
    for event in app
        .world_mut()
        .resource_mut::<Messages<AssetEvent<LoadedFolder>>>()
        .drain()
    {
        if let AssetEvent::LoadedWithDependencies { id } = event {
            assert_eq!(id, folder.id());
            ready += 1;
        }
    }
    out.write_all(&[
        match direct {
            DependencyLoadState::NotLoaded => 0,
            DependencyLoadState::Loading => 1,
            DependencyLoadState::Loaded => 2,
            DependencyLoadState::Failed(_) => 3,
        },
        match recursive {
            RecursiveDependencyLoadState::NotLoaded => 0,
            RecursiveDependencyLoadState::Loading => 1,
            RecursiveDependencyLoadState::Loaded => 2,
            RecursiveDependencyLoadState::Failed(_) => 3,
        },
        ready,
    ])
}

fn main() -> io::Result<()> {
    let mut app = App::new();
    app.register_asset_source(
        AssetSourceId::Default,
        AssetSourceBuilder::new(|| Box::new(MemoryAssetReader::default())),
    )
    .add_plugins((TaskPoolPlugin::default(), AssetPlugin::default()))
    .init_asset::<Item>();
    let server = app.world().resource::<AssetServer>().clone();
    let mut out = io::BufWriter::new(io::stdout().lock());
    for round in 0..40usize {
        let mut gates = Vec::new();
        let mut items = Vec::new();
        for _ in 0..4 {
            let (send, recv) = async_channel::bounded::<io::Result<Item>>(1);
            gates.push(send);
            items.push(server.add_async(async move { recv.recv().await.unwrap() }));
        }
        let folder = server.add(LoadedFolder {
            handles: items[0..2].iter().cloned().map(Handle::untyped).collect(),
        });
        app.update();
        snapshot(&mut app, &folder, &mut out)?;
        for step in 0..4 {
            let i = (round / 5 + (if round < 20 { 1 } else { 3 }) * step) % 4;
            let value = if i == round % 5 {
                Err(io::Error::other("fixture"))
            } else {
                Ok(Item {
                    child: items.get(i + 2).cloned(),
                })
            };
            gates[i].try_send(value).unwrap();
            for _ in 0..1000 {
                app.update();
                if !server.load_state(&items[i]).is_loading() {
                    break;
                }
                std::thread::yield_now();
            }
            assert!(!server.load_state(&items[i]).is_loading());
            snapshot(&mut app, &folder, &mut out)?;
        }
        drop(items);
        drop(folder);
        for _ in 0..4 {
            app.update();
        }
    }
    out.flush()
}
