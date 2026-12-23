use bevy_app::{App, TaskPoolPlugin};
use bevy_asset::{
    io::{memory::MemoryAssetReader, AssetSourceBuilder, AssetSourceId},
    Asset, AssetApp, AssetPlugin, AssetServer, UnapprovedPathMode,
};
use bevy_reflect::TypePath;
use std::io::{self, Write};

#[derive(Asset, TypePath)]
struct Probe;

fn main() -> io::Result<()> {
    let mut out = io::BufWriter::new(io::stdout().lock());
    use UnapprovedPathMode::*;
    for mode in [Forbid, Deny, Allow] {
        let mut app = App::new();
        app.register_asset_source(
            AssetSourceId::Default,
            AssetSourceBuilder::new(|| Box::new(MemoryAssetReader::default())),
        )
        .add_plugins((
            TaskPoolPlugin::default(),
            AssetPlugin {
                unapproved_path_mode: mode,
                ..Default::default()
            },
        ))
        .init_asset::<Probe>();
        let server = app.world().resource::<AssetServer>();
        let mut keep = vec![];
        for path in [
            "",
            "#name",
            "unit.bin",
            "/unit.bin",
            "/",
            "../x",
            "./../x",
            "a/..",
            "a/b/../../foo.bin",
            "a/../../escape.bin",
            "a//b/./../ok",
            "a#../x",
            "n://../escape",
            "n://ok",
            "n://#label",
            "n:///abs",
        ] {
            for allow in [true, false] {
                let load = server.load_builder();
                let h = if allow {
                    load.override_unapproved()
                } else {
                    load
                }
                .load::<Probe>(path);
                writeln!(out, "{path}\t{}", u8::from(h.path().is_some()))?;
                keep.push(h);
            }
        }
    }
    out.flush()
}
