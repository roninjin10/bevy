mod watched;
use bevy_asset::{
    io::{AssetSourceEvent::*, Reader},
    Asset, AssetApp, AssetEvent, AssetLoadFailedEvent, AssetLoader, AssetServer, Assets,
    LoadContext, LoadState,
};
use bevy_ecs::prelude::Messages;
use bevy_reflect::TypePath;
use std::{
    io::{self, Write},
    path::Path,
};
#[derive(Asset, TypePath)]
struct Item(u32);
#[derive(TypePath)]
struct Loader;
impl AssetLoader for Loader {
    type Asset = Item;
    type Settings = ();
    type Error = io::Error;
    async fn load(
        &self,
        reader: &mut dyn Reader,
        _: &(),
        context: &mut LoadContext<'_>,
    ) -> io::Result<Item> {
        let mut data = Vec::new();
        reader.read_to_end(&mut data).await?;
        let input = match context.path().path().to_str().unwrap() {
            "a.bin" if data[0] % 2 == 0 => "other.dat",
            "b.bin" => "a.bin",
            _ => "raw.dat",
        };
        let input = bevy_asset::AssetPath::parse(input);
        let mut extra = context
            .read_asset(input)
            .await
            .map_err(|error| io::Error::other(error.to_string()))?;
        let mut bytes = Vec::new();
        bevy_asset::AsyncReadExt::read_to_end(&mut extra, &mut bytes).await?;
        Ok(Item(data[0] as u32 * 1000 + bytes[0] as u32))
    }
    fn extensions(&self) -> &[&str] {
        &["bin"]
    }
}
fn main() -> io::Result<()> {
    let (mut app, dir, tx) = watched::watched();
    app.init_asset::<Item>().register_asset_loader(Loader);
    let mut out = io::BufWriter::new(io::stdout().lock());
    let paths = ["a.bin", "b.bin", "c.bin", "raw.dat", "other.dat"];
    for (i, p) in paths.iter().enumerate() {
        dir.insert_asset(Path::new(p), vec![i as u8 + 1]);
    }
    let server = app.world().resource::<AssetServer>().clone();
    let handles = ["a.bin", "b.bin", "c.bin"].map(|p| server.load::<Item>(p));
    for i in 0..96u8 {
        if i != 0 {
            let path = match i % 12 {
                2 | 6 => paths[0],
                4 | 9 => paths[4],
                7 => paths[2],
                _ => paths[3],
            };
            let p = Path::new(path);
            let data = if i % 12 == 6 { i + 1 } else { i };
            let event = match i % 12 {
                5 => {
                    dir.remove_asset(p);
                    ModifiedAsset(p.into())
                }
                8 => {
                    dir.insert_asset(p, vec![data]);
                    AddedAsset(p.into())
                }
                11 => {
                    dir.insert_asset(p, vec![data]);
                    tx.try_send(ModifiedAsset(paths[0].into())).unwrap();
                    ModifiedMeta(p.into())
                }
                _ => {
                    dir.insert_asset(p, vec![data]);
                    ModifiedAsset(p.into())
                }
            };
            tx.try_send(event).unwrap();
        }
        for frame in 0..3 {
            app.update();
            let mut trace = [String::new(), String::new(), String::new()];
            for e in app
                .world_mut()
                .resource_mut::<Messages<AssetEvent<Item>>>()
                .drain()
            {
                let (id, tag) = match e {
                    AssetEvent::LoadedWithDependencies { id } => (id, 'L'),
                    AssetEvent::Added { id } => (id, 'A'),
                    AssetEvent::Modified { id } => (id, 'M'),
                    other => panic!("{other:?}"),
                };
                trace[handles.iter().position(|h| h.id() == id).unwrap()].push(tag);
            }
            for e in app
                .world_mut()
                .resource_mut::<Messages<AssetLoadFailedEvent<Item>>>()
                .drain()
            {
                trace[handles.iter().position(|h| h.id() == e.id).unwrap()].push('F');
            }
            let mut values = vec![];
            for (j, h) in handles.iter().enumerate() {
                let state = match server.load_state(h) {
                    LoadState::Loaded => "ok",
                    LoadState::Loading => "loading",
                    LoadState::Failed(_) => "failed",
                    other => panic!("{other:?}"),
                };
                let value = app.world().resource::<Assets<Item>>().get(h).unwrap().0;
                values.push(format!("{state}.{value}.{}", trace[j]));
            }
            writeln!(out, "{i} {frame} {}", values.join(" "))?;
        }
    }
    drop(handles);
    for _ in 0..4 {
        app.update();
    }
    assert!(app.world().resource::<Assets<Item>>().is_empty());
    out.flush()
}
