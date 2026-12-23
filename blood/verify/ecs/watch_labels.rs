mod scene;
mod watched;
use bevy_asset::{io::AssetSourceEvent, AssetApp, AssetLoadFailedEvent, AssetServer, Assets};
use bevy_ecs::prelude::Messages;
use scene::*;
use std::{
    io::{self, Write},
    path::Path,
};
fn main() -> io::Result<()> {
    let mut out = io::BufWriter::new(io::stdout().lock());
    for mode in 0..3 {
        let (mut app, root, tx) = if mode == 0 {
            let (app, root) = scene();
            (app, root, None)
        } else {
            let (mut app, root, tx) = watched::watched();
            app.init_asset::<Node>().register_asset_loader(Loader);
            (app, root, Some(tx))
        };
        let server = app.world().resource::<AssetServer>().clone();
        let file = Path::new("root.bundle");
        root.insert_asset(file, vec![1]);
        let h = server.load::<Node>("root.bundle#Z");
        for i in 0..80u8 {
            if i != 0 {
                root.insert_asset(file, vec![if i % 13 == 0 { 128 } else { i }]);
                if i % 17 == 0 {
                    root.remove_asset(file);
                }
                if let Some(sender) = &tx
                    && mode == 2
                {
                    sender
                        .try_send(AssetSourceEvent::ModifiedAsset(file.into()))
                        .unwrap();
                } else {
                    server.reload("root.bundle");
                }
            }
            let mut changes = String::new();
            let mut errors = String::new();
            for _ in 0..3 {
                app.update();
                changes.push_str(&events(&mut app));
                for e in app
                    .world_mut()
                    .resource_mut::<Messages<AssetLoadFailedEvent<Node>>>()
                    .drain()
                {
                    errors.push_str(&format!("{}={},", e.path, bits(e.id)));
                }
            }
            assert!(server.is_loaded_with_dependencies(&h));
            let assets = app.world().resource::<Assets<Node>>();
            assert_eq!(assets.len(), 1);
            let value = assets.get(&h).unwrap().0;
            writeln!(out, "{mode} {i} {value} {changes} {errors}")?;
        }
    }
    out.flush()
}
