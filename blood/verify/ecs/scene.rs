use bevy_app::{App, TaskPoolPlugin};
use bevy_asset::{
    io::{
        memory::{Dir, MemoryAssetReader},
        AssetSourceBuilder, AssetSourceId, Reader,
    },
    Asset, AssetApp, AssetEvent, AssetId, AssetLoader, AssetPlugin, LoadContext,
};
use bevy_ecs::prelude::Messages;
use bevy_reflect::TypePath;
use std::io;

#[derive(Asset, TypePath)]
pub struct Node(pub u32);

#[derive(TypePath)]
pub struct Loader;

impl AssetLoader for Loader {
    type Asset = Node;
    type Settings = ();
    type Error = io::Error;
    async fn load(
        &self,
        reader: &mut dyn Reader,
        _: &(),
        context: &mut LoadContext<'_>,
    ) -> io::Result<Node> {
        assert!(context.path().label().is_none());
        let mut bytes = Vec::new();
        reader.read_to_end(&mut bytes).await?;
        let i = u32::from(bytes[0]);
        if i >= 128 {
            return Err(io::Error::other("fixture rejection"));
        }
        if i % 5 != 0 {
            context.add_labeled_asset("Z", Node(i + 100));
            context.add_labeled_asset("A", Node(i + 200));
            if i % 2 == 0 {
                context.add_labeled_asset("Z", Node(i + 300));
            }
            if i % 3 == 0 {
                context.add_labeled_asset("Leaf", Node(i + 400));
            }
        }
        Ok(Node(i + 1))
    }
    fn extensions(&self) -> &[&str] {
        &["bundle"]
    }
}

pub fn bits(id: AssetId<Node>) -> u64 {
    let AssetId::Index { index, .. } = id else {
        unreachable!()
    };
    index.to_bits()
}

pub fn events(app: &mut App) -> String {
    let mut trace = String::new();
    for event in app
        .world_mut()
        .resource_mut::<Messages<AssetEvent<Node>>>()
        .drain()
    {
        let (tag, key) = match event {
            AssetEvent::Added { id } => ("A", id),
            AssetEvent::Modified { id } => ("M", id),
            AssetEvent::Unused { id } => ("U", id),
            AssetEvent::Removed { id } => ("R", id),
            AssetEvent::LoadedWithDependencies { id } => ("L", id),
        };
        trace.push_str(&format!("{}{},", tag, bits(key)));
    }
    trace
}

pub fn scene() -> (App, Dir) {
    let reader = MemoryAssetReader::default();
    let root = reader.root.clone();
    let mut app = App::new();
    app.register_asset_source(
        AssetSourceId::Default,
        AssetSourceBuilder::new(move || Box::new(reader.clone())),
    )
    .add_plugins((TaskPoolPlugin::default(), AssetPlugin::default()))
    .init_asset::<Node>()
    .register_asset_loader(Loader);
    (app, root)
}
