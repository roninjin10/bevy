use bevy_app::{App, TaskPoolPlugin};
use bevy_asset::{
    io::{memory::MemoryAssetReader, AssetSourceBuilder, AssetSourceId, Reader},
    Asset, AssetApp, AssetLoadError, AssetLoader, AssetMetaCheck, AssetPath, AssetPlugin,
    AssetServer, Assets, LoadContext, LoadState,
};
use bevy_reflect::TypePath;
use serde::{Deserialize, Serialize};
use std::{
    io::{self, Write},
    path::Path,
};

#[derive(TypePath, Asset)]
struct Value(u32);

#[derive(TypePath)]
struct Decoder<const N: u32>;

#[derive(Default, Serialize, Deserialize)]
struct Settings {
    bias: u16,
}

impl<const N: u32> AssetLoader for Decoder<N> {
    type Asset = Value;
    type Settings = Settings;
    type Error = io::Error;
    async fn load(
        &self,
        reader: &mut dyn Reader,
        settings: &Settings,
        _: &mut LoadContext<'_>,
    ) -> io::Result<Value> {
        let mut data = Vec::new();
        reader.read_to_end(&mut data).await?;
        if settings.bias == 77 {
            return Err(io::Error::other("fixture rejection"));
        }
        Ok(Value(100_000 * N + settings.bias as u32 + data[0] as u32))
    }
    fn extensions(&self) -> &[&str] {
        if N == 1 {
            &["bin"]
        } else {
            &["other"]
        }
    }
}

fn outcome(error: &AssetLoadError) -> &'static str {
    match error {
        AssetLoadError::MissingAssetLoader(_) => "extension",
        AssetLoadError::MissingAssetLoaderForTypeName(_) => "named",
        AssetLoadError::AssetReaderError(_) => "read",
        AssetLoadError::DeserializeMeta { .. } => "metadata",
        AssetLoadError::CannotLoadIgnoredAsset { .. } => "ignore",
        AssetLoadError::CannotLoadProcessedAsset { .. } => "process",
        AssetLoadError::AssetLoaderError(_) => "decode",
        e => panic!("unexpected {e:?}"),
    }
}

fn main() -> io::Result<()> {
    let mut out = io::BufWriter::new(io::stdout().lock());
    let first = Decoder::<1>::type_path();
    let second = Decoder::<2>::type_path();
    writeln!(out, "{first}\t{second}")?;
    let load = |loader: &str, settings: &str| {
        format!(r#"(asset:Load(loader:"{loader}",settings:{settings}),meta_format_version:"1.0")"#)
    };
    let metas = [
        String::new(),
        load(second, "(bias:42)"),
        load(first, "(bias:65535)"),
        load(second, "(bias:0xff)"),
        load(second, "(bias:77)"),
        load(second, "(bias:65536)"),
        load(second, "(bias:-1)"),
        load(second, "()"),
        load(second, "(bias:8,extra:Some(true))"),
        load("unregistered", "(bias:9)"),
        "(asset:Ignore)".into(),
        r#"(asset:Process(processor:"game::Processor"))"#.into(),
        format!(r#"(asset:Load(loader:"{second}"))"#),
        format!(r#"(asset:Load(loader:"{first}"),meta_format_version:"1.0")"#),
        "malformed(".into(),
        r#"(asset:Load(loader:"missing"))"#.into(),
    ];
    for mode in 0..3 {
        let mut app = App::new();
        let reader = MemoryAssetReader::default();
        let root = reader.root.clone();
        let path = |i: usize| format!("demo/{i}.{}", if i % 4 < 2 { "bin" } else { "unknown" });
        let meta_check = match mode {
            0 => AssetMetaCheck::Always,
            1 => AssetMetaCheck::Never,
            _ => AssetMetaCheck::Paths(
                (0..128)
                    .filter(|i| i % 8 < 4)
                    .map(|i| AssetPath::from(path(i)))
                    .collect(),
            ),
        };
        app.register_asset_source(
            AssetSourceId::Default,
            AssetSourceBuilder::new(move || Box::new(reader.clone())),
        )
        .add_plugins((
            TaskPoolPlugin::default(),
            AssetPlugin {
                meta_check,
                ..Default::default()
            },
        ))
        .init_asset::<Value>();
        let server = app.world().resource::<AssetServer>().clone();
        server.register_loader(Decoder::<1>);
        server.register_loader(Decoder::<2>);
        for i in 0..128 {
            let p = path(i);
            let meta = &metas[i / 8];
            if !meta.is_empty() {
                root.insert_meta_text(Path::new(&p), meta);
            }
            if i % 2 == 0 {
                root.insert_asset(Path::new(&p), vec![i as u8]);
            }
            let handle = server.load::<Value>(p.clone());
            for _ in 0..1000 {
                app.update();
                if !server.load_state(&handle).is_loading() {
                    break;
                }
                std::thread::yield_now();
            }
            let result = match server.load_state(&handle) {
                LoadState::Loaded => app
                    .world()
                    .resource::<Assets<Value>>()
                    .get(&handle)
                    .unwrap()
                    .0
                    .to_string(),
                LoadState::Failed(e) => outcome(&e).to_string(),
                state => panic!("unresolved {p}: {state:?}"),
            };
            writeln!(out, "{p}\t{meta}\t{result}")?;
        }
    }
    out.flush()
}
