mod decoder;
use bevy_app::{App, TaskPoolPlugin};
use bevy_asset::{
    io::{memory::MemoryAssetReader, AssetSourceBuilder, AssetSourceId},
    AssetApp, AssetEvent, AssetLoadFailedEvent, AssetPlugin, AssetServer, Assets, Handle,
    LoadState,
};
use bevy_ecs::prelude::Messages;
use bevy_reflect::TypePath;
use decoder::{Decoder, Settings, Value};
use std::{
    io::{self, Write},
    path::Path,
};

fn snapshot(
    app: &mut App,
    h: &Handle<Value>,
    i: u16,
    phase: u8,
    out: &mut impl Write,
) -> io::Result<()> {
    let mut errors = 0;
    let mut changes = String::new();
    for _ in 0..4 {
        app.update();
        for event in app
            .world_mut()
            .resource_mut::<Messages<AssetEvent<Value>>>()
            .drain()
        {
            changes.push(match event {
                AssetEvent::Added { .. } => 'A',
                AssetEvent::Modified { .. } => 'M',
                AssetEvent::LoadedWithDependencies { .. } => 'L',
                other => panic!("unexpected {other:?}"),
            });
        }
        errors += app
            .world_mut()
            .resource_mut::<Messages<AssetLoadFailedEvent<Value>>>()
            .drain()
            .count();
    }
    let state = match app.world().resource::<AssetServer>().load_state(h) {
        LoadState::Loaded => "ok",
        LoadState::Failed(_) => "failed",
        other => panic!("{other:?}"),
    };
    let value = app
        .world()
        .resource::<Assets<Value>>()
        .get(h)
        .map_or(0, |v| v.0);
    writeln!(out, "{i} {phase} {state} {value} {errors} {changes}")
}

fn main() -> io::Result<()> {
    let mut out = io::BufWriter::new(io::stdout().lock());
    let reader = MemoryAssetReader::default();
    let root = reader.root.clone();
    let mut app = App::new();
    app.register_asset_source(
        AssetSourceId::Default,
        AssetSourceBuilder::new(move || Box::new(reader.clone())),
    )
    .add_plugins((TaskPoolPlugin::default(), AssetPlugin::default()))
    .init_asset::<Value>()
    .register_asset_loader(Decoder::<1>);
    let server = app.world().resource::<AssetServer>().clone();
    let loader = Decoder::<1>::type_path();
    writeln!(out, "{loader}")?;
    for i in 0..80u16 {
        let path = format!("value{i}.bin");
        let p = Path::new(&path);
        let meta = |bias: u16| {
            format!(
                r#"(asset:Load(loader:"{loader}",settings:(bias:{bias})),meta_format_version:"1.0")"#
            )
        };
        root.insert_asset(p, vec![i as u8]);
        if i % 2 == 1 {
            root.insert_meta_text(p, &meta(i));
        }
        let builder = server.load_builder();
        let builder = match i % 5 {
            0 => builder
                .with_settings(move |s: &mut Settings| s.bias += i)
                .with_settings(|s: &mut Settings| s.bias *= 3),
            1 => builder
                .with_settings(|s: &mut Settings| s.bias *= 3)
                .with_settings(move |s: &mut Settings| s.bias += i),
            2 => builder.with_settings(|s: &mut Settings| s.bias = 77),
            3 => builder.with_settings(|_: &mut ()| {}),
            _ => builder,
        };
        let h = builder.load::<Value>(path.clone());
        let copy = server
            .load_builder()
            .with_settings(|s: &mut Settings| s.bias = 999)
            .load::<Value>(path.clone());
        assert_eq!(h.id(), copy.id());
        snapshot(&mut app, &h, i, 0, &mut out)?;
        root.insert_meta_text(p, &meta(i + 10));
        server.reload(path.clone());
        snapshot(&mut app, &h, i, 1, &mut out)?;
        drop((h, copy));
        app.update();
        app.world_mut()
            .resource_mut::<Messages<AssetEvent<Value>>>()
            .clear();
        let fresh = server.load::<Value>(path);
        snapshot(&mut app, &fresh, i, 2, &mut out)?;
        drop(fresh);
        app.update();
        app.world_mut()
            .resource_mut::<Messages<AssetEvent<Value>>>()
            .clear();
    }
    out.flush()
}
