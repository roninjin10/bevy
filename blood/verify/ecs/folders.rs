mod scene;
use bevy_asset::{
    AssetLoadError, AssetLoadFailedEvent, AssetServer, Assets, LoadState, LoadedFolder,
};
use bevy_ecs::prelude::Messages;
use scene::*;
use std::{
    io::{self, Write},
    path::Path,
};

fn category(error: &AssetLoadError) -> &'static str {
    match error {
        AssetLoadError::MissingAssetLoader(_) => "loader",
        AssetLoadError::MissingAssetLoaderForTypeName(_) => "name",
        AssetLoadError::CannotLoadIgnoredAsset { .. } => "ignore",
        AssetLoadError::DeserializeMeta { .. } => "meta",
        AssetLoadError::AssetLoaderError(_) => "decode",
        AssetLoadError::UnapprovedPath(_) => "path",
        other => panic!("unexpected failure {other:?}"),
    }
}

fn main() -> io::Result<()> {
    let mut out = io::BufWriter::new(io::stdout().lock());
    let (mut app, root) = scene();
    let server = app.world().resource::<AssetServer>().clone();
    for i in 0..144u32 {
        let base = format!("scene{i}");
        let leaf = format!("{base}/dir/sub/a.bundle");
        let target = format!("{base}/b.bundle");
        let case = i % 12;
        if case != 0 {
            root.insert_asset(Path::new(&leaf), vec![i as u8 % 100]);
            root.insert_asset(Path::new(&target), vec![10]);
            root.insert_meta_text(Path::new(&format!("{base}/orphan.bundle")), "invalid");
        }
        match case {
            2 => root.insert_asset(Path::new(&format!("{base}/m.unknown")), vec![1]),
            3 => root.insert_meta_text(
                Path::new(&target),
                r#"(asset:Load(loader:"absent",settings:()))"#,
            ),
            4 => root.insert_meta_text(Path::new(&target), "(asset:Ignore)"),
            5 => root.insert_meta_text(Path::new(&target), "bad metadata"),
            6 => root.insert_asset(Path::new(&target), vec![128]),
            7 => root.insert_asset(Path::new(&format!("{base}/dir/c.bundle")), vec![20]),
            8 => root.insert_asset(
                Path::new(&format!("{base}/dir/sub/nested/deep.bundle")),
                vec![25],
            ),
            9 => root.insert_asset(
                Path::new(&format!("{base}/dir/sub/second.bundle")),
                vec![30],
            ),
            10 => root.insert_asset(Path::new(&format!("{base}/dir/peer/d.bundle")), vec![35]),
            _ => (),
        }
        let request = if case == 11 { &target } else { &base };
        let first = server.load_folder(request.clone());
        let other = server.load_folder(request.clone());
        assert_eq!(first.id(), other.id());
        drop(other);
        for _ in 0..1000 {
            app.update();
            if !server.load_state(&first).is_loading() {
                break;
            }
            std::thread::yield_now();
        }
        let value = match server.load_state(&first) {
            LoadState::Loaded => {
                assert!(server.is_loaded_with_dependencies(&first));
                let folder = app
                    .world()
                    .resource::<Assets<LoadedFolder>>()
                    .get(&first)
                    .unwrap();
                let items = app.world().resource::<Assets<Node>>();
                let mut paths = vec![];
                for h in &folder.handles {
                    let child = h.clone().typed::<Node>();
                    assert_eq!(server.get_id_handle(child.id()).unwrap().id(), child.id());
                    paths.push(format!(
                        "{}={}",
                        h.path().unwrap(),
                        items.get(&child).unwrap().0
                    ));
                }
                paths.sort();
                format!("ok:{}", paths.join(","))
            }
            LoadState::Failed(err) => category(&err).to_string(),
            other => panic!("unresolved folder {other:?}"),
        };
        let child_failures = app
            .world_mut()
            .resource_mut::<Messages<AssetLoadFailedEvent<Node>>>()
            .drain()
            .map(|e| category(&e.error))
            .collect::<Vec<_>>()
            .join(",");
        let _ = events(&mut app);
        drop(first);
        for _ in 0..3 {
            app.update();
        }
        assert!(app.world().resource::<Assets<Node>>().is_empty());
        assert!(app.world().resource::<Assets<LoadedFolder>>().is_empty());
        writeln!(out, "{i}\t{value}\t{child_failures}")?;
    }
    out.flush()
}
