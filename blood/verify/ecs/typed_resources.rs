use bevy_ecs::{prelude::*, resource::IsResource};
use bevy_reflect::{structs::DynamicStruct, Reflect, TypeRegistry};
use std::{
    any::TypeId,
    io::{self, Write},
};

#[derive(Resource, Reflect)]
#[reflect(Resource)]
struct Score {
    points: u32,
}

#[derive(Component)]
struct Label;

fn snapshot(w: &World, id: Entity) -> String {
    let owner = w
        .resource_entity::<Score>()
        .map(|e| e.to_bits())
        .unwrap_or_default();
    let value = w
        .get_resource::<Score>()
        .map(|s| s.points)
        .unwrap_or_default();
    let marker = if let Some(m) = w.get::<IsResource>(id) {
        assert_eq!(Some(m.resource_component_id()), w.component_id::<Score>());
        let t = w.entity(id).get_change_ticks::<IsResource>().unwrap();
        format!("{}:{}", t.added.get(), t.changed.get())
    } else {
        "-".to_owned()
    };
    let label = w.get::<Label>(id).is_some();
    let row = if let Some(s) = w.get::<Score>(id) {
        let ticks = w.entity(id).get_change_ticks::<Score>().unwrap();
        format!("{} {} {}", s.points, ticks.added.get(), ticks.changed.get())
    } else {
        "-".to_owned()
    };
    format!("{owner} {value} {marker} {}|{row}", label as u8)
}
// IsResource::on_discard queues removal on the despawned entity.
// Verify the precise command failure and compare the resulting world.
static STALE: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
fn on_stale(error: bevy_ecs::error::BevyError, ctx: bevy_ecs::error::ErrorContext) {
    assert_eq!(ctx.kind(), "command");
    assert!(error.to_string().contains("Entity despawned"), "{error}");
    STALE.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
}

fn main() -> io::Result<()> {
    let mut out = io::BufWriter::new(io::stdout().lock());
    let mut registry = TypeRegistry::empty();
    registry.register::<Score>();
    let ty = TypeId::of::<Score>();
    assert!(registry.get_type_data::<ReflectResource>(ty).is_some());
    let desc = registry.get_type_data::<ReflectComponent>(ty).unwrap();
    for i in 0..64u32 {
        let mut w = World::new();
        desc.register_component(&mut w);
        let a = w.spawn(Label).id();
        let b = w.spawn_empty().id();
        let mut record = |w: &World| writeln!(out, "{};{}", snapshot(w, a), snapshot(w, b));
        record(&w)?;
        let mut patch = DynamicStruct::default();
        patch.insert("points", i + 1);
        w.clear_trackers();
        desc.insert(&mut w.entity_mut(a), &patch, &registry);
        record(&w)?;
        w.clear_trackers();
        w.entity_mut(b).insert((Label, Score { points: i + 2 }));
        assert_eq!(w.removed::<Score>().collect::<Vec<_>>(), [b]);
        assert_eq!(w.removed::<IsResource>().collect::<Vec<_>>(), [b]);
        record(&w)?;
        w.clear_trackers();
        if i & 1 != 0 {
            w.remove_resource::<Score>();
        } else {
            desc.remove(&mut w.entity_mut(a));
        }
        record(&w)?;
        w.clear_trackers();
        if i & 2 != 0 {
            desc.insert(&mut w.entity_mut(b), &patch, &registry);
        }
        w.insert_resource(Score { points: i + 3 });
        record(&w)?;
        w.clear_trackers();
        if i & 4 != 0 {
            w.insert_resource(bevy_ecs::error::FallbackErrorHandler(on_stale));
            w.despawn(a);
            assert_eq!(STALE.swap(0, std::sync::atomic::Ordering::Relaxed), 1);
        } else {
            w.entity_mut(a).remove::<IsResource>();
        }
        record(&w)?;
        w.clear_trackers();
        w.entity_mut(b).insert(Score { points: i + 4 });
        record(&w)?;
        w.clear_trackers();
        if i & 8 != 0 {
            w.insert_resource(Score { points: i + 5 });
        } else {
            desc.apply(w.entity_mut(b), &patch).unwrap();
        }
        record(&w)?;
    }
    out.flush()
}
