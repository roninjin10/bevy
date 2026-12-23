mod decoder;
use bevy_app::{App, TaskPoolPlugin};
use bevy_asset::{
    io::{memory::MemoryAssetReader, AssetSourceBuilder, AssetSourceId},
    AssetApp, AssetPlugin, AssetServer, Assets, LoadState,
};
use decoder::{Decoder, Settings, Value};
use std::{
    io::{self, Write},
    path::Path,
    sync::Arc,
};

fn main() -> io::Result<()> {
    let mut out = io::BufWriter::new(io::stdout().lock());
    for mode in 0..32 {
        let reader = MemoryAssetReader::default();
        let root = reader.root.clone();
        let mut app = App::new();
        app.register_asset_source(
            AssetSourceId::Default,
            AssetSourceBuilder::new(move || Box::new(reader.clone())),
        )
        .add_plugins((TaskPoolPlugin::default(), AssetPlugin::default()))
        .init_asset::<Value>()
        .preregister_asset_loader::<Decoder<1>>(&["bin"]);
        if mode & 1 != 0 {
            app.register_asset_loader(Decoder::<1>);
        }
        let server = app.world().resource::<AssetServer>().clone();
        let path = if mode & 2 == 0 {
            "first.bin"
        } else {
            "first.bin#unknown"
        };
        if mode & 4 == 0 {
            root.insert_asset(Path::new("first.bin"), vec![15]);
        }
        root.insert_asset(Path::new("other.bin"), vec![7]);
        let replaced = Arc::new(());
        let group = Arc::new(());
        let duplicate = Arc::new(());
        let next = Arc::new(());
        let builder = server
            .load_builder()
            .with_guard(replaced.clone())
            .with_guard(group.clone());
        let h = builder
            .with_settings(move |s: &mut Settings| {
                if mode & 8 != 0 {
                    s.bias = 77
                }
            })
            .load::<Value>(path);
        let copy = server
            .load_builder()
            .with_guard(duplicate.clone())
            .load::<Value>(path);
        assert_eq!(h.id(), copy.id());
        let other = server
            .load_builder()
            .with_guard(group.clone())
            .load::<Value>("other.bin");
        let id = h.id();
        drop(copy);
        let held = (mode & 16 == 0).then_some(h);
        let snapshot = |out: &mut dyn Write| -> io::Result<()> {
            let mut bits = 0;
            for (i, barrier) in [&replaced, &group, &duplicate, &next]
                .into_iter()
                .enumerate()
            {
                if Arc::strong_count(barrier) == 1 {
                    bits |= 1 << i;
                }
            }
            let status = match server.load_state(id) {
                LoadState::NotLoaded => 0,
                LoadState::Loading => 1,
                LoadState::Loaded => 2,
                LoadState::Failed(_) => 3,
            };
            out.write_all(&[bits, status])
        };
        snapshot(&mut out)?;
        for _ in 0..4 {
            app.update();
        }
        snapshot(&mut out)?;
        if mode & 1 == 0 {
            app.register_asset_loader(Decoder::<1>);
        }
        for _ in 0..4 {
            app.update();
        }
        snapshot(&mut out)?;
        let retry = server
            .load_builder()
            .with_guard(next.clone())
            .load::<Value>(path);
        snapshot(&mut out)?;
        for _ in 0..4 {
            app.update();
        }
        snapshot(&mut out)?;
        assert_eq!(
            app.world()
                .resource::<Assets<Value>>()
                .get(&other)
                .unwrap()
                .0,
            100_007
        );
        drop((retry, other, held));
    }
    out.flush()
}
