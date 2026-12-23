mod decoder;
mod watched;
use bevy_asset::{
    io::AssetSourceEvent::*, AssetApp, AssetEvent, AssetLoadFailedEvent, AssetServer, Assets,
    LoadState,
};
use bevy_ecs::prelude::Messages;
use bevy_reflect::TypePath;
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
    let loader = Decoder::<1>::type_path();
    writeln!(out, "{loader}")?;
    let name = "files/asset.bin";
    let p = Path::new(name);
    let h = server.load::<Value>(name);
    for i in 0..96u8 {
        if i != 0 {
            dir.insert_asset(p, vec![i]);
            dir.remove_metadata(p);
            let extra = "files/new.bin".into();
            let event = match i % 16 {
                0 => RemovedUnknown {
                    path: p.into(),
                    is_meta: false,
                },
                1 => AddedAsset(p.into()),
                2 => ModifiedAsset(p.into()),
                3 => RemovedAsset(p.into()),
                4 => RenamedAsset {
                    old: p.into(),
                    new: extra,
                },
                5 => AddedMeta(p.into()),
                6 => {
                    dir.insert_meta_text(p,&format!(r#"(asset:Load(loader:"{loader}",settings:(bias:4)),meta_format_version:"1.0")"#));
                    ModifiedMeta(p.into())
                }
                7 => RemovedMeta(p.into()),
                8 => RenamedMeta {
                    old: p.into(),
                    new: extra,
                },
                9 => AddedFolder(p.into()),
                10 => RemovedFolder(p.into()),
                11 => RenamedFolder {
                    old: p.into(),
                    new: extra,
                },
                12 => {
                    tx.try_send(ModifiedAsset(p.into())).unwrap();
                    tx.try_send(ModifiedAsset("files/./asset.bin".into()))
                        .unwrap();
                    ModifiedMeta(p.into())
                }
                13 => {
                    dir.insert_meta_text(p, "(asset:Ignore)");
                    ModifiedMeta(p.into())
                }
                14 => {
                    dir.remove_asset(p);
                    ModifiedAsset(p.into())
                }
                _ => ModifiedAsset(p.into()),
            };
            tx.try_send(event).unwrap();
        }
        for frame in 0..3 {
            app.update();
            let state = match server.load_state(&h) {
                LoadState::Loading => "loading",
                LoadState::Loaded => "loaded",
                LoadState::Failed(_) => "failed",
                _ => "unknown",
            };
            let value = app
                .world()
                .resource::<Assets<Value>>()
                .get(&h)
                .map_or(0, |v| v.0);
            let failures = app
                .world_mut()
                .resource_mut::<Messages<AssetLoadFailedEvent<Value>>>()
                .drain()
                .count();
            let mut events = String::new();
            for e in app
                .world_mut()
                .resource_mut::<Messages<AssetEvent<Value>>>()
                .drain()
            {
                events.push(match e {
                    AssetEvent::LoadedWithDependencies { id } if id == h.id() => 'L',
                    AssetEvent::Added { id } if id == h.id() => 'A',
                    AssetEvent::Modified { id } if id == h.id() => 'M',
                    _ => panic!("unexpected event {e:?}"),
                });
            }
            writeln!(out, "{i} {frame} {state} {value} {failures} {events}")?;
        }
    }
    out.flush()
}
