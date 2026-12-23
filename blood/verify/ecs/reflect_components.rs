use bevy_ecs::prelude::*;
use bevy_reflect::{structs::DynamicStruct, Reflect, TypeRegistry};
use std::{
    any::TypeId,
    io::{self, Write},
};

#[derive(Component, Reflect)]
#[reflect(Component)]
struct Stats {
    label: String,
    values: Vec<u32>,
    #[reflect(ignore)]
    cache: u32,
}

#[derive(Component, Reflect)]
#[component(storage = "SparseSet")]
#[reflect(Component)]
struct Badge {
    rank: u32,
}

fn snapshot(w: &World, id: Entity, stats: &ReflectComponent, badge: &ReflectComponent) -> String {
    let row = w.entity(id);
    let mut data = String::new();
    if let Some(s) = stats.reflect(row).and_then(|v| v.downcast_ref::<Stats>()) {
        let ticks = row.get_change_ticks::<Stats>().unwrap();
        data += &format!(
            "{} {} {} {} {} {}",
            s.label,
            s.values[0],
            s.values[1],
            s.cache,
            ticks.added.get(),
            ticks.changed.get()
        );
    } else {
        data.push('-');
    }
    if let Some(b) = badge.reflect(row).and_then(|v| v.downcast_ref::<Badge>()) {
        let ticks = row.get_change_ticks::<Badge>().unwrap();
        data += &format!("|{} {} {}", b.rank, ticks.added.get(), ticks.changed.get());
    } else {
        data += "|-";
    }
    data
}

fn main() -> io::Result<()> {
    let mut out = io::BufWriter::new(io::stdout().lock());
    let mut registry = TypeRegistry::empty();
    registry.register::<Stats>();
    registry.register::<Badge>();
    let stats = registry
        .get_type_data::<ReflectComponent>(TypeId::of::<Stats>())
        .unwrap();
    let badge = registry
        .get_type_data::<ReflectComponent>(TypeId::of::<Badge>())
        .unwrap();
    let (mut left, mut right) = (World::new(), World::new());
    stats.register_component(&mut left);
    badge.register_component(&mut left);
    badge.register_component(&mut right);
    stats.register_component(&mut right);
    for i in 0..64u32 {
        left.clear_trackers();
        right.clear_trackers();
        let a = left
            .spawn(Stats {
                label: format!("seed{i}"),
                values: vec![i, 2 * i],
                cache: 42,
            })
            .id();
        let b = right.spawn_empty().id();
        let mut record = |l: &World, r: &World| {
            writeln!(
                out,
                "{};{}",
                snapshot(l, a, stats, badge),
                snapshot(r, b, stats, badge)
            )
        };
        record(&left, &right)?;
        let mut sparse = DynamicStruct::default();
        sparse.insert("rank", i + 50);
        badge.insert(&mut left.entity_mut(a), &sparse, &registry);
        stats.copy(&left, &mut right, a, b, &registry);
        badge.copy(&left, &mut right, a, b, &registry);
        record(&left, &right)?;
        right.clear_trackers();
        let mut data = DynamicStruct::default();
        data.insert("values", vec![99, i + 3]);
        data.insert("label", format!("new{i}"));
        data.insert("cache", 777u32);
        stats.insert(&mut right.entity_mut(b), &data, &registry);
        record(&left, &right)?;
        if i % 2 == 0 {
            badge.remove(&mut left.entity_mut(a));
        } else {
            stats.remove(&mut left.entity_mut(a));
        }
        record(&left, &right)?;
        let taken = stats
            .take(&mut right.entity_mut(b))
            .unwrap()
            .take::<Stats>()
            .unwrap();
        assert_eq!(taken.label, format!("new{i}"));
        assert!(!stats.contains(right.entity(b)));
        assert!(stats.take(&mut right.entity_mut(b)).is_none());
        record(&left, &right)?;
        badge.remove(&mut right.entity_mut(b));
        record(&left, &right)?;
        left.despawn(a);
        right.despawn(b);
    }
    out.flush()
}
