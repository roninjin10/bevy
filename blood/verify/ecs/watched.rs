use async_channel::Sender;
use bevy_app::{App, TaskPoolPlugin};
use bevy_asset::{
    io::{
        memory::{Dir, MemoryAssetReader},
        AssetSourceBuilder, AssetSourceEvent, AssetSourceId, AssetWatcher,
    },
    AssetApp, AssetPlugin,
};
use std::sync::mpsc;

struct Watcher;
impl AssetWatcher for Watcher {}

pub fn watched() -> (App, Dir, Sender<AssetSourceEvent>) {
    let mut app = App::new();
    let reader = MemoryAssetReader::default();
    let dir = reader.root.clone();
    let (tx, rx) = mpsc::sync_channel(1);
    app.register_asset_source(
        AssetSourceId::Default,
        AssetSourceBuilder::new(move || Box::new(reader.clone())).with_watcher(move |sender| {
            tx.send(sender).unwrap();
            Some(Box::new(Watcher))
        }),
    )
    .add_plugins((
        TaskPoolPlugin::default(),
        AssetPlugin {
            watch_for_changes_override: Some(true),
            use_asset_processor_override: Some(false),
            ..Default::default()
        },
    ));
    (app, dir, rx.try_recv().unwrap())
}
