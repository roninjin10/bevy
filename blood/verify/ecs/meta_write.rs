use bevy_app::{App, TaskPoolPlugin};
use bevy_asset::{
    io::{
        memory::{MemoryAssetReader, MemoryAssetWriter},
        AssetSourceBuilder, AssetSourceId, Reader,
    },
    meta::{AssetAction, AssetMeta, AssetMetaDyn, ProcessDependencyInfo, ProcessedInfo},
    Asset, AssetApp, AssetLoader, AssetPlugin, AssetServer, LoadContext, WriteDefaultMetaError,
};
use bevy_reflect::TypePath;
use futures_lite::future::block_on;
use serde::{Deserialize, Serialize};
use std::{
    io::{self, Write},
    path::Path,
};

#[derive(TypePath, Asset)]
struct Blob(Vec<u8>);

#[derive(TypePath)]
struct Decoder;

#[derive(Default, Serialize, Deserialize)]
struct Settings {
    name: String,
    offset: (u32, i64),
    gain: f64,
    layers: Vec<bool>,
    flag: Option<String>,
}

impl AssetLoader for Decoder {
    type Asset = Blob;
    type Settings = Settings;
    type Error = io::Error;
    async fn load(
        &self,
        reader: &mut dyn Reader,
        _: &Settings,
        _: &mut LoadContext<'_>,
    ) -> io::Result<Blob> {
        let mut blob = Blob(Vec::new());
        reader.read_to_end(&mut blob.0).await?;
        Ok(blob)
    }
    fn extensions(&self) -> &[&str] {
        &["bin", "scene.ron"]
    }
}

fn main() -> io::Result<()> {
    let mut out = io::BufWriter::new(io::stdout().lock());
    let mut app = App::new();
    let reader = MemoryAssetReader::default();
    let root = reader.root.clone();
    let writer = MemoryAssetWriter { root: root.clone() };
    app.register_asset_source(
        AssetSourceId::Default,
        AssetSourceBuilder::new(move || Box::new(reader.clone()))
            .with_writer(move |_| Some(Box::new(writer.clone()))),
    )
    .add_plugins((TaskPoolPlugin::default(), AssetPlugin::default()))
    .init_asset::<Blob>();
    let server = app.world().resource::<AssetServer>().clone();
    server.register_loader(Decoder);
    for path in ["a.bin", "dir/a.scene.ron"] {
        block_on(server.write_default_loader_meta_file_for_path(path)).unwrap();
        assert!(matches!(
            block_on(server.write_default_loader_meta_file_for_path(path)),
            Err(WriteDefaultMetaError::MetaAlreadyExists)
        ));
        out.write_all(root.get_metadata(Path::new(path)).unwrap().value())?;
        out.write_all(b"\n\n")?;
    }
    for i in 0..192u32 {
        let action = match i % 3 {
            0 => AssetAction::Load {
                loader: Decoder::type_path().to_owned(),
                settings: Settings {
                    name: format!("pattern '{i}'\n\\\"é🌲\t"),
                    offset: (i, -(i as i64) - 1),
                    gain: [1.0, 0.025, -0.0, 1e-7, 1e16][i as usize % 5],
                    layers: (0..i % 4).map(|j| j % 2 == 0).collect(),
                    flag: (i % 2 == 0).then_some("λ".into()),
                },
            },
            1 => AssetAction::Process {
                processor: format!("demo::P{i}"),
                settings: (),
            },
            _ => AssetAction::Ignore,
        };
        let mut meta = AssetMeta::<Decoder, ()>::new(action);
        if i % 2 == 0 {
            meta.processed_info = Some(ProcessedInfo {
                hash: [i as u8; 32],
                full_hash: [255 - i as u8; 32],
                process_dependencies: (0..(i / 2) % 3)
                    .map(|j| ProcessDependencyInfo {
                        full_hash: [j as u8; 32],
                        path: format!("mod://terrain/{i}/mesh.bin#{j}").into(),
                    })
                    .collect(),
            });
        }
        out.write_all(&AssetMetaDyn::serialize(&meta))?;
        out.write_all(b"\n\n")?;
    }
    out.flush()
}
