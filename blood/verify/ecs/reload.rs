mod scene;
use bevy_asset::{AssetLoadError, AssetLoadFailedEvent, AssetServer, Assets, LoadState};
use bevy_ecs::prelude::Messages;
use scene::*;
use std::{
    io::{self, Write},
    path::Path,
};

fn main() -> io::Result<()> {
    let mut out = io::BufWriter::new(io::stdout().lock());
    for path in ["root.bundle", "root.bundle#Z"] {
        let (mut app, root) = scene();
        let server = app.world().resource::<AssetServer>().clone();
        let base = Path::new("root.bundle");
        root.insert_asset(base, vec![1]);
        let handle = server.load::<Node>(path);
        let id = handle.id();
        for i in 0..96u8 {
            if i != 0 {
                root.remove_metadata(base);
                root.insert_asset(base, vec![i]);
                match i % 12 {
                    1 => {
                        root.remove_asset(base);
                    }
                    3 => {
                        root.insert_asset(base, vec![128]);
                    }
                    6 => {
                        root.insert_meta_text(base, "(asset: Ignore)");
                    }
                    _ => (),
                }
                server.reload(path);
            }
            let mut changes = String::new();
            let mut errors = String::new();
            for _ in 0..1000 {
                app.update();
                changes.push_str(&events(&mut app));
                for event in app
                    .world_mut()
                    .resource_mut::<Messages<AssetLoadFailedEvent<Node>>>()
                    .drain()
                {
                    assert_eq!(event.id, id);
                    errors.push(match event.error {
                        AssetLoadError::AssetLoaderError(_) => 'D',
                        AssetLoadError::MissingLabel { .. } => 'L',
                        AssetLoadError::AssetReaderError(_) => 'R',
                        AssetLoadError::CannotLoadIgnoredAsset { .. } => 'I',
                        other => panic!("unexpected failure {other:?}"),
                    });
                }
                if !changes.is_empty() || !errors.is_empty() {
                    break;
                }
                std::thread::yield_now();
            }
            let state = match server.load_state(id) {
                LoadState::Loaded => "ok",
                LoadState::Failed(_) => "error",
                state => panic!("{state:?}"),
            };
            let value = app.world().resource::<Assets<Node>>().get(id).unwrap().0;
            writeln!(
                out,
                "{path}\t{i}\t{}\t{state}\t{value}\t{errors}\t{changes}",
                bits(id)
            )?;
        }
    }
    out.flush()
}
