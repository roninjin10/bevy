use bevy_app::{App, TaskPoolPlugin};
use bevy_asset::{
    io::{memory::MemoryAssetReader, AssetSourceBuilder, AssetSourceId},
    Asset, AssetApp, AssetEvent, AssetPlugin, AssetServer, DependencyLoadState, Handle, LoadState,
    RecursiveDependencyLoadState, WaitForAssetError,
};
use bevy_ecs::prelude::Messages;
use bevy_reflect::TypePath;
use std::{
    io::{self, Write},
    pin::pin,
    task::{Context, Poll, Waker},
};

#[derive(Asset, TypePath)]
struct Item {
    #[dependency]
    children: Vec<Handle<Item>>,
}

fn snapshot(app: &mut App, items: &[Handle<Item>], out: &mut impl Write) -> io::Result<()> {
    let server = app.world().resource::<AssetServer>();
    for handle in items {
        let (own, direct, recursive) = server.get_load_states(handle).unwrap();
        let mut future = pin!(server.wait_for_asset(handle));
        let mut context = Context::from_waker(Waker::noop());
        let status = match future.as_mut().poll(&mut context) {
            Poll::Pending => 0,
            Poll::Ready(Ok(())) => 1,
            Poll::Ready(Err(WaitForAssetError::NotLoaded)) => 2,
            Poll::Ready(Err(WaitForAssetError::Failed(_))) => 3,
            Poll::Ready(Err(WaitForAssetError::DependencyFailed(_))) => 4,
        };
        out.write_all(&[
            match own {
                LoadState::NotLoaded => 0,
                LoadState::Loading => 1,
                LoadState::Loaded => 2,
                LoadState::Failed(_) => 3,
            },
            match direct {
                DependencyLoadState::NotLoaded => 0,
                DependencyLoadState::Loading => 1,
                DependencyLoadState::Loaded => 2,
                DependencyLoadState::Failed(_) => 3,
            },
            match recursive {
                RecursiveDependencyLoadState::NotLoaded => 0,
                RecursiveDependencyLoadState::Loading => 1,
                RecursiveDependencyLoadState::Loaded => 2,
                RecursiveDependencyLoadState::Failed(_) => 3,
            },
            status,
            u8::from(server.are_direct_dependencies_loaded(handle)),
            u8::from(server.are_dependencies_loaded(handle)),
        ])?;
    }
    let mut ready = 0u8;
    for event in app
        .world_mut()
        .resource_mut::<Messages<AssetEvent<Item>>>()
        .drain()
    {
        if let AssetEvent::LoadedWithDependencies { id } = event {
            let bit = 1 << items.iter().position(|item| item.id() == id).unwrap();
            assert_eq!(ready & bit, 0);
            ready |= bit;
        }
    }
    out.write_all(&[ready])
}

fn main() -> io::Result<()> {
    let mut app = App::new();
    app.register_asset_source(
        AssetSourceId::Default,
        AssetSourceBuilder::new(|| Box::new(MemoryAssetReader::default())),
    )
    .add_plugins((TaskPoolPlugin::default(), AssetPlugin::default()))
    .init_asset::<Item>();
    let server = app.world().resource::<AssetServer>().clone();
    let mut out = io::BufWriter::new(io::stdout().lock());
    for round in 0..64usize {
        let mut sends = Vec::new();
        let mut items = Vec::new();
        for _ in 0..8 {
            let (send, recv) = async_channel::bounded::<io::Result<Item>>(1);
            sends.push(send);
            items.push(server.add_async(async move { recv.recv().await.unwrap() }));
        }
        snapshot(&mut app, &items, &mut out)?;
        for step in 0..8 {
            let i = (round / 4 + (2 * round + 1) * step) % 8;
            let result = if round % 4 != 0 && i == (round / 2) % 8 {
                Err(io::Error::other("fixture load failure"))
            } else {
                let children = (i + 1..8)
                    .filter(|j| *j == i + 1 || (round + i + j) % 3 == 0)
                    .map(|j| items[j].clone())
                    .collect();
                Ok(Item { children })
            };
            sends[i].try_send(result).unwrap();
            for _ in 0..1000 {
                app.update();
                if !server.load_state(&items[i]).is_loading() {
                    break;
                }
                std::thread::yield_now();
            }
            assert!(
                !server.load_state(&items[i]).is_loading(),
                "round {round}, step {step} did not resolve"
            );
            snapshot(&mut app, &items, &mut out)?;
        }
        drop(items);
        for _ in 0..8 {
            app.update();
        }
    }
    out.flush()
}
