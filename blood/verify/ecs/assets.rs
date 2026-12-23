use bevy_app::{App, TaskPoolPlugin};
use bevy_asset::{
    io::{memory::MemoryAssetReader, AssetSourceBuilder, AssetSourceId},
    Asset, AssetApp, AssetEvent, AssetId, AssetPlugin, AssetServer, Assets, InvalidGenerationError,
};
use bevy_ecs::prelude::Messages;
use bevy_reflect::TypePath;
use std::io::{self, Write};

#[derive(Asset, TypePath)]
struct Item(u32);

fn bits(id: AssetId<Item>) -> u64 {
    match id {
        AssetId::Index { index, .. } => index.to_bits(),
        AssetId::Uuid { uuid } => {
            assert_eq!(uuid, AssetId::<Item>::DEFAULT_UUID);
            u64::MAX
        }
    }
}

fn sample(app: &mut App, out: &mut impl Write, ids: [AssetId<Item>; 3]) -> io::Result<()> {
    app.update();
    let assets = app.world().resource::<Assets<Item>>();
    out.write_all(&(assets.len() as u32).to_le_bytes())?;
    for id in ids {
        out.write_all(&bits(id).to_le_bytes())?;
        out.write_all(&assets.get(id).map_or(0, |v| v.0).to_le_bytes())?;
    }
    let mut events = app.world_mut().resource_mut::<Messages<AssetEvent<Item>>>();
    out.write_all(&[events.len() as u8])?;
    for event in events.drain() {
        let (tag, id) = match event {
            AssetEvent::Added { id } => (0, id),
            AssetEvent::Modified { id } => (1, id),
            AssetEvent::Removed { id } => (2, id),
            AssetEvent::Unused { id } => (3, id),
            AssetEvent::LoadedWithDependencies { id } => (4, id),
        };
        out.write_all(&[tag])?;
        out.write_all(&bits(id).to_le_bytes())?;
    }
    Ok(())
}

fn make_app() -> App {
    let mut app = App::new();
    app.register_asset_source(
        AssetSourceId::Default,
        AssetSourceBuilder::new(|| Box::new(MemoryAssetReader::default())),
    )
    .add_plugins((TaskPoolPlugin::default(), AssetPlugin::default()))
    .init_asset::<Item>();
    app
}

fn main() -> io::Result<()> {
    let mut out = io::BufWriter::new(io::stdout().lock());
    let mut app = make_app();
    let uuid = AssetId::<Item>::default();
    for round in 1..=512u32 {
        let mut assets = app.world_mut().resource_mut::<Assets<Item>>();
        let first = assets.add(Item(round));
        let other = assets.reserve_handle();
        let ids = [first.id(), other.id(), uuid];
        let copy = first.clone();
        if round % 3 != 0 {
            assets.insert(ids[1], Item(round + 10)).unwrap();
        }
        assets.insert(uuid, Item(round + 20)).unwrap();
        let extra = assets.get_strong_handle(ids[0]).unwrap();
        if round % 2 == 0 {
            for (_, v) in assets.iter_mut() {
                v.0 += 3;
            }
        }
        drop(first);
        sample(&mut app, &mut out, ids)?;
        let mut assets = app.world_mut().resource_mut::<Assets<Item>>();
        if round % 2 == 0 {
            assets.get_mut(ids[0]).unwrap().0 += 100;
        } else {
            assets.get_mut_untracked(ids[0]).unwrap().0 += 100;
        }
        if round % 4 == 0 {
            assets.remove(ids[0]);
        }
        if round % 5 == 0 {
            assets.insert(ids[0], Item(round + 200)).unwrap();
        }
        if round % 3 == 1 {
            assets.remove_untracked(ids[1]);
        }
        assets
            .get_or_insert_with(ids[1], || Item(round + 300))
            .unwrap();
        if round % 7 == 0 {
            assets.remove(uuid);
        }
        if round % 4 == 0 {
            for (_, v) in assets.iter_mut() {
                v.0 += 5;
            }
        }
        drop(extra);
        drop(other);
        sample(&mut app, &mut out, ids)?;
        drop(copy);
        sample(&mut app, &mut out, ids)?;
        let mut assets = app.world_mut().resource_mut::<Assets<Item>>();
        assert!(matches!(
            assets.insert(ids[0], Item(1)),
            Err(InvalidGenerationError::Removed { .. })
        ));
        let newer = assets.reserve_handle();
        assert!(matches!(
            assets.insert(ids[1], Item(1)),
            Err(InvalidGenerationError::Occupied { .. })
        ));
        drop(newer);
        sample(&mut app, &mut out, ids)?;
    }
    drop(app);
    let mut app = make_app();
    let server = app.world().resource::<AssetServer>().clone();
    for round in 1..=128u32 {
        let first = server.add_with_path("units/data.bin#Tree", Item(round));
        let other = server.add(Item(round + 10));
        let ids = [first.id(), other.id(), uuid];
        assert!(matches!(
            server.load_state(&first),
            bevy_asset::LoadState::NotLoaded
        ));
        assert!(server.load_state(&other).is_loading());
        sample(&mut app, &mut out, ids)?;
        assert!(server.is_loaded_with_dependencies(&first));
        let copy = server.load::<Item>("units/./data.bin#Tree");
        assert_eq!(first.id(), copy.id());
        drop(first);
        let keep = (round % 2 == 0).then(|| copy.clone());
        drop(copy);
        assert!(server.is_managed(ids[0]));
        assert_eq!(
            server.get_path(ids[0]).unwrap(),
            "units/data.bin#Tree".into()
        );
        assert!(server.get_path(ids[1]).is_none());
        assert!(server.get_id_handle(ids[1]).is_some());
        assert!(!server.is_managed(uuid));
        assert!(server.get_id_handle(uuid).is_none());
        let found = server.get_handle::<Item>("units/./data.bin#Tree");
        assert_eq!(found.is_some(), keep.is_some());
        assert_eq!(found, server.get_id_handle(ids[0]));
        drop(found);
        let replacement = server.add_with_path("units/data.bin#Tree", Item(round + 20));
        assert_eq!(replacement.id(), ids[0]);
        drop(other);
        sample(&mut app, &mut out, ids)?;
        drop(replacement);
        sample(&mut app, &mut out, ids)?;
        drop(keep);
        sample(&mut app, &mut out, ids)?;
        assert!(server.get_load_states(ids[0]).is_none());
    }
    out.flush()
}
