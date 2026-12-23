use bevy_app::{App, TaskPoolPlugin};
use bevy_asset::{
    io::{memory::MemoryAssetReader, AssetSourceBuilder, AssetSourceId, Reader},
    Asset, AssetApp, AssetEvent, AssetId, AssetLoadError, AssetLoader, AssetPlugin, AssetServer,
    Assets, LoadContext, LoadState,
};
use bevy_ecs::prelude::Messages;
use bevy_reflect::TypePath;
use std::{
    io::{self, Write},
    path::Path,
};

#[derive(Asset, TypePath)]
struct Node(u32);

#[derive(TypePath)]
struct Loader;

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

fn bits(id: AssetId<Node>) -> u64 {
    let AssetId::Index { index, .. } = id else {
        unreachable!()
    };
    index.to_bits()
}

fn events(app: &mut App) -> String {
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
    .init_asset::<Node>()
    .register_asset_loader(Loader);
    let server = app.world().resource::<AssetServer>().clone();
    for i in 0..160 {
        let path = format!("unit/{i}.bundle");
        root.insert_asset(Path::new(&path), vec![i as u8]);
        let target = format!(
            "{}{}",
            path,
            ["", "#Z", "#A", "#Leaf", "#missing", "#Z", "#missing", "#A"][i % 8]
        );
        let handle = server.load::<Node>(target.clone());
        let copy = server.load::<Node>(target.clone());
        assert_eq!(copy.id(), handle.id());
        for _ in 0..1000 {
            app.update();
            if !server.load_state(&handle).is_loading() {
                break;
            }
            std::thread::yield_now();
        }
        let value = match server.load_state(&handle) {
            LoadState::Loaded => app
                .world()
                .resource::<Assets<Node>>()
                .get(&handle)
                .unwrap()
                .0
                .to_string(),
            LoadState::Failed(error) => match error.as_ref() {
                AssetLoadError::MissingLabel {
                    base_path,
                    label,
                    all_labels,
                } => format!("missing:{base_path}#{label}:{}", all_labels.join(",")),
                AssetLoadError::AssetLoaderError(_) => "decode".into(),
                other => panic!("unexpected failure: {other:?}"),
            },
            state => panic!("unresolved: {state:?}"),
        };
        let first = events(&mut app);
        let id = bits(handle.id());
        drop(handle);
        drop(copy);
        app.update();
        let final_events = events(&mut app);
        assert!(app.world().resource::<Assets<Node>>().is_empty());
        writeln!(out, "{target}\t{id}\t{value}\t{first}\t{final_events}")?;
    }
    out.flush()
}
