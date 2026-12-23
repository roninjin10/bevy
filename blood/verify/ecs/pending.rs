mod scene;
use bevy_app::App;
use bevy_asset::{
    io::Reader, AssetApp, AssetLoader, AssetServer, Assets, LoadContext, LoadedFolder,
};
use bevy_reflect::TypePath;
use scene::*;
use std::{
    io::{self, Write},
    path::Path,
    sync::{
        atomic::{AtomicU32, Ordering},
        Arc,
    },
};

#[derive(TypePath)]
struct Slow(Arc<AtomicU32>);
impl AssetLoader for Slow {
    type Asset = Node;
    type Settings = ();
    type Error = io::Error;
    async fn load(
        &self,
        reader: &mut dyn Reader,
        _: &(),
        _: &mut LoadContext<'_>,
    ) -> io::Result<Node> {
        self.0.fetch_add(1, Ordering::SeqCst);
        let mut data = vec![];
        reader.read_to_end(&mut data).await?;
        if data[0] == 0 {
            return Err(io::Error::other("failed read"));
        }
        Ok(Node(data[0] as u32))
    }
    fn extensions(&self) -> &[&str] {
        &["slow"]
    }
}

fn snapshot(
    app: &mut App,
    mode: u32,
    phase: u32,
    count: &AtomicU32,
    out: &mut impl Write,
) -> io::Result<()> {
    for _ in 0..5 {
        app.update();
    }
    let server = app.world().resource::<AssetServer>();
    let assets = app.world().resource::<Assets<Node>>();
    let mut row = vec![];
    for path in ["x.slow", "set/sub/a.bundle", "set/y.slow"] {
        row.push(match server.get_handle::<Node>(path) {
            Some(h) => match assets.get(&h) {
                Some(value) => value.0.to_string(),
                None if server.load_state(&h).is_loading() => "loading".to_string(),
                None => "failed".to_string(),
            },
            None => "gone".to_string(),
        });
    }
    let folder = server.get_handle::<LoadedFolder>("set");
    let state = match folder {
        None => "gone",
        Some(h) if server.load_state(&h).is_loading() => "loading",
        Some(h) if server.load_state(&h).is_loaded() => "loaded",
        Some(_) => "failed",
    };
    let _ = events(app);
    writeln!(
        out,
        "{mode} {phase} {} {state} {}",
        row.join(" "),
        count.load(Ordering::SeqCst)
    )
}

fn main() -> io::Result<()> {
    let mut out = io::BufWriter::new(io::stdout().lock());
    for mode in 0..32 {
        let (mut app, root) = scene();
        let count = Arc::new(AtomicU32::new(0));
        app.preregister_asset_loader::<Slow>(&["slow"]);
        root.insert_asset(Path::new("set/sub/a.bundle"), vec![5]);
        root.insert_asset(
            Path::new("x.slow"),
            vec![if mode & 8 == 0 { 10 } else { 0 }],
        );
        root.insert_asset(
            Path::new("set/y.slow"),
            vec![if mode & 16 == 0 { 11 } else { 0 }],
        );
        let server = app.world().resource::<AssetServer>().clone();
        let mut folder = Some(server.load_folder("set"));
        let mut direct = Some(server.load::<Node>("x.slow"));
        snapshot(&mut app, mode, 0, &count, &mut out)?;
        let member = if mode & 4 != 0 {
            server.get_handle::<Node>("set/sub/a.bundle")
        } else {
            None
        };
        if mode & 1 == 0 {
            folder.take();
        }
        if mode & 2 == 0 {
            direct.take();
        }
        snapshot(&mut app, mode, 1, &count, &mut out)?;
        app.register_asset_loader(Slow(count.clone()));
        snapshot(&mut app, mode, 2, &count, &mut out)?;
        drop((folder, direct, member));
        snapshot(&mut app, mode, 3, &count, &mut out)?;
    }
    out.flush()
}
