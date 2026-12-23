use bevy_app::{App, TaskPoolPlugin};
use bevy_asset::{
    io::{memory::MemoryAssetReader, AssetSourceBuilder, AssetSourceId},
    Asset, AssetApp, AssetPlugin, AssetServer, UntypedAssetId, UntypedHandle,
};
use bevy_reflect::TypePath;
use std::{
    any::TypeId,
    io::{self, Write},
};

#[derive(Asset, TypePath)]
struct Clip;
#[derive(Asset, TypePath)]
struct Photo;

fn snapshot(
    server: &AssetServer,
    a: UntypedAssetId,
    b: UntypedAssetId,
    out: &mut impl Write,
) -> io::Result<()> {
    let ids = server.get_path_ids("mix");
    let handles = server.get_handles_untyped("mix");
    let mut flags = 0;
    for h in &handles {
        assert_eq!(h.path().unwrap().to_string(), "mix");
        if h.clone().try_typed::<Clip>().is_ok() {
            flags |= 1;
        }
        if h.clone().try_typed::<Photo>().is_ok() {
            flags |= 2;
        }
        if h.id() == a {
            flags |= 4;
        }
        if h.id() == b {
            flags |= 8;
        }
    }
    for (i, id) in [a, b].into_iter().enumerate() {
        if server.get_id_handle_untyped(id).is_some() {
            flags |= 16 << i;
        }
        if server
            .get_path_and_type_id_handle(&"mix".into(), id.type_id())
            .is_some()
        {
            flags |= 64 << i;
        }
    }
    out.write_all(&[ids.len() as u8, handles.len() as u8, flags])
}

fn main() -> io::Result<()> {
    let mut out = io::BufWriter::new(io::stdout().lock());
    let mut app = App::new();
    app.register_asset_source(
        AssetSourceId::Default,
        AssetSourceBuilder::new(|| Box::new(MemoryAssetReader::default())),
    )
    .add_plugins((TaskPoolPlugin::default(), AssetPlugin::default()))
    .init_asset::<Clip>()
    .init_asset::<Photo>();
    let server = app.world().resource::<AssetServer>().clone();
    let default = UntypedHandle::default_for_type(TypeId::of::<Clip>());
    assert!(default.clone().try_typed::<Photo>().is_err());
    assert!(default.try_typed::<Clip>().is_ok());
    for mode in 0..64 {
        let left = server.add_with_path("mix", Clip).untyped();
        let right = server
            .add_with_path(if mode & 1 == 0 { "mix" } else { "other" }, Photo)
            .untyped();
        let (a, b) = (left.id(), right.id());
        assert_ne!(a, b);
        assert!(a.try_typed::<Photo>().is_err() && b.try_typed::<Clip>().is_err());
        let keep_a = (mode & 2 != 0).then(|| left.clone().typed::<Clip>());
        let keep_b = (mode & 4 != 0).then(|| right.clone());
        app.update();
        snapshot(&server, a, b, &mut out)?;
        if mode & 8 == 0 {
            drop(left);
        } else {
            assert!(left.try_typed::<Photo>().is_err());
        }
        if mode & 16 == 0 {
            drop(right);
        } else {
            assert!(right.try_typed::<Clip>().is_err());
        }
        app.update();
        snapshot(&server, a, b, &mut out)?;
        let fresh = (mode & 32 != 0).then(|| server.add_with_path("mix", Clip));
        app.update();
        snapshot(&server, a, b, &mut out)?;
        drop((keep_a, keep_b, fresh));
        app.update();
        snapshot(&server, a, b, &mut out)?;
    }
    out.flush()
}
