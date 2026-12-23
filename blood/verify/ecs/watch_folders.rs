mod decoder;
mod watched;
use bevy_asset::{
    io::AssetSourceEvent::*, AssetApp, AssetEvent, AssetServer, Assets, LoadState, LoadedFolder,
};
use bevy_ecs::prelude::Messages;
use decoder::{Decoder, Value};
use std::{
    io::{self, Write},
    path::Path,
};
fn main() -> io::Result<()> {
    let (mut app, dir, tx) = watched::watched();
    app.init_asset::<Value>()
        .register_asset_loader(Decoder::<1>);
    let server = app.world().resource::<AssetServer>().clone();
    let mut out = io::BufWriter::new(io::stdout().lock());
    dir.insert_asset(Path::new("world/maps/base.bin"), vec![99]);
    let folders = ["world", "world/maps", "world/art"].map(|p| server.load_folder(p));
    let a = Path::new("world/maps/north/a.bin");
    let b = Path::new("world/art/south/a.bin");
    let bad = Path::new("world/maps/unknown.bad");
    let north = a.parent().unwrap();
    let south = b.parent().unwrap();
    for i in 0..96u8 {
        if i != 0 {
            let event = match i % 12 {
                1 => {
                    dir.insert_asset(a, vec![i]);
                    AddedAsset(a.into())
                }
                2 => {
                    dir.insert_asset(a, vec![i]);
                    ModifiedAsset(a.into())
                }
                3 => {
                    dir.remove_dir(north);
                    dir.insert_asset(b, vec![i]);
                    RenamedFolder {
                        old: north.into(),
                        new: south.into(),
                    }
                }
                4 => {
                    dir.remove_asset(b);
                    RemovedAsset(b.into())
                }
                5 => {
                    dir.insert_asset(b, vec![i]);
                    AddedFolder(south.into())
                }
                6 => {
                    dir.remove_dir(south);
                    RemovedFolder(south.into())
                }
                7 => {
                    dir.insert_asset(bad, vec![i]);
                    AddedAsset(bad.into())
                }
                8 => {
                    dir.remove_asset(bad);
                    RemovedAsset(bad.into())
                }
                9 => {
                    dir.insert_asset(a, vec![i]);
                    RenamedAsset {
                        old: b.into(),
                        new: a.into(),
                    }
                }
                10 => {
                    tx.try_send(AddedAsset(a.into())).unwrap();
                    AddedAsset(a.into())
                }
                11 => {
                    dir.remove_dir(north);
                    RemovedFolder(north.into())
                }
                _ => RemovedUnknown {
                    path: north.into(),
                    is_meta: false,
                },
            };
            tx.try_send(event).unwrap();
        }
        for frame in 0..3 {
            app.update();
            let mut events = String::new();
            for event in app
                .world_mut()
                .resource_mut::<Messages<AssetEvent<LoadedFolder>>>()
                .drain()
            {
                let (tag, id) = match event {
                    AssetEvent::LoadedWithDependencies { id } => ('L', id),
                    AssetEvent::Added { id } => ('A', id),
                    AssetEvent::Modified { id } => ('M', id),
                    other => panic!("unexpected {other:?}"),
                };
                let index = folders.iter().position(|h| h.id() == id).unwrap();
                events.push_str(&format!("{tag}{index}"));
            }
            let mut summary = vec![];
            let files = app.world().resource::<Assets<Value>>();
            for h in &folders {
                let state = match server.load_state(h) {
                    LoadState::Loaded => "ok",
                    LoadState::Failed(_) => "fail",
                    _ => "pending",
                };
                let mut paths = vec![];
                if let Some(folder) = app.world().resource::<Assets<LoadedFolder>>().get(h) {
                    for item in &folder.handles {
                        let file = item.clone().typed::<Value>();
                        paths.push(format!(
                            "{}={}",
                            item.path().unwrap(),
                            files.get(&file).unwrap().0
                        ));
                    }
                }
                paths.sort();
                summary.push(format!("{state}:{}", paths.join(",")));
            }
            writeln!(out, "{i} {frame} {} {events}", summary.join(" "))?;
        }
    }
    drop(folders);
    for _ in 0..4 {
        app.update();
    }
    assert!(app.world().resource::<Assets<Value>>().is_empty());
    out.flush()
}
