use bevy_app::{App, TaskPoolPlugin};
use bevy_asset::{
    io::{memory::MemoryAssetReader, AssetSourceBuilder, AssetSourceId, Reader},
    Asset, AssetApp, AssetLoader, AssetPlugin, AssetServer, LoadContext,
};
use bevy_reflect::TypePath;
use std::{
    io::{self, Write},
    pin::pin,
    sync::Arc,
    task::{Context, Poll, Waker},
};

#[derive(Asset, TypePath)]
struct Blob(Vec<u8>);

#[derive(TypePath)]
struct Decoder<const ID: u8>(&'static [&'static str]);

impl<const ID: u8> AssetLoader for Decoder<ID> {
    type Asset = Blob;
    type Settings = ();
    type Error = io::Error;
    async fn load(
        &self,
        reader: &mut dyn Reader,
        _: &(),
        _: &mut LoadContext<'_>,
    ) -> io::Result<Blob> {
        let mut blob = Blob(Vec::new());
        reader.read_to_end(&mut blob.0).await?;
        Ok(blob)
    }
    fn extensions(&self) -> &[&str] {
        self.0
    }
}

fn lookup<E>(query: impl Future<Output = Result<Arc<dyn bevy_asset::ErasedAssetLoader>, E>>) -> u8 {
    let mut future = pin!(query);
    match future
        .as_mut()
        .poll(&mut Context::from_waker(Waker::noop()))
    {
        Poll::Pending => 255,
        Poll::Ready(Err(_)) => 0,
        Poll::Ready(Ok(loader)) => {
            [
                Decoder::<1>::type_path(),
                Decoder::<2>::type_path(),
                Decoder::<3>::type_path(),
            ]
            .iter()
            .position(|name| *name == loader.type_path())
            .unwrap() as u8
                + 1
        }
    }
}

fn main() -> io::Result<()> {
    let mut app = App::new();
    app.register_asset_source(
        AssetSourceId::Default,
        AssetSourceBuilder::new(|| Box::new(MemoryAssetReader::default())),
    )
    .add_plugins((TaskPoolPlugin::default(), AssetPlugin::default()))
    .init_asset::<Blob>();
    let server = app.world().resource::<AssetServer>();
    let mut out = io::BufWriter::new(io::stdout().lock());
    let mut waiting = pin!(server.get_asset_loader_with_extension("ron"));
    for stage in 0..6 {
        match stage {
            0 => {}
            1 => {
                server.preregister_loader::<Decoder<1>>(&["ron", "pack"]);
                assert_eq!(lookup(waiting.as_mut()), 255);
            }
            2 => server.register_loader(Decoder::<2>(&["ron", "txt", ""])),
            3 => {
                server.register_loader(Decoder::<1>(&["different"]));
                assert_eq!(lookup(waiting.as_mut()), 1);
            }
            4 => server.register_loader(Decoder::<3>(&["scene.ron", "many.parts.txt", "pack"])),
            _ => server.register_loader(Decoder::<1>(&["ron", "new"])),
        }
        for name in [
            Decoder::<1>::type_path(),
            Decoder::<2>::type_path(),
            Decoder::<3>::type_path(),
            "Unknown",
        ] {
            out.write_all(&[lookup(server.get_asset_loader_with_type_name(name))])?;
        }
        for ext in [
            "ron",
            "RON",
            "txt",
            "",
            "scene.ron",
            "pack",
            "new",
            "different",
            "many.parts.txt",
            "parts.txt",
            "données",
            "missing",
        ] {
            out.write_all(&[lookup(server.get_asset_loader_with_extension(ext))])?;
            for prefix in [
                "dir.ron/a.",
                ".",
                "src://a.b.",
                "a.scene.",
                "a..",
                "a.many.",
                "a.é.",
                "a",
            ] {
                for suffix in ["", "#Label.txt", "?version=1", "/noext"] {
                    let path = format!("{prefix}{ext}{suffix}");
                    out.write_all(&[lookup(server.get_asset_loader_with_path(path))])?;
                }
            }
        }
    }
    out.flush()
}
