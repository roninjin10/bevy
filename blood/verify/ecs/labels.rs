mod scene;
use bevy_asset::{AssetLoadError, AssetServer, Assets, LoadState};
use scene::*;
use std::{
    io::{self, Write},
    path::Path,
};

fn main() -> io::Result<()> {
    let mut out = io::BufWriter::new(io::stdout().lock());
    let (mut app, root) = scene();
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
