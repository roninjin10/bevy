use bevy_ecs::{prelude::*, reflect::ReflectComponentError, relationship::RelationshipHookMode};
use bevy_reflect::{structs::DynamicStruct, Reflect, TypeRegistry};
use std::{
    any::TypeId,
    io::{self, Write},
};

#[derive(Component, Reflect)]
#[reflect(Component)]
struct Live {
    score: u32,
    slots: Vec<u32>,
    extra: Option<Vec<u32>>,
    #[reflect(ignore)]
    cache: u32,
}

#[derive(Component, Reflect)]
#[reflect(Component)]
#[component(immutable, storage = "SparseSet")]
struct Fixed {
    slots: Vec<u32>,
    #[reflect(ignore)]
    cache: u32,
}

fn tag(status: Result<(), ReflectComponentError>) -> &'static str {
    match status {
        Ok(()) => "ok",
        Err(ReflectComponentError::Immutable(_)) => "immutable",
        Err(ReflectComponentError::MissingComponent(_)) => "absent",
    }
}

fn numbers(v: &[u32]) -> String {
    v.iter().map(u32::to_string).collect::<Vec<_>>().join(",")
}

fn main() -> io::Result<()> {
    let mut out = io::BufWriter::new(io::stdout().lock());
    let mut reg = TypeRegistry::empty();
    reg.register::<Live>();
    reg.register::<Fixed>();
    let live = reg
        .get_type_data::<ReflectComponent>(TypeId::of::<Live>())
        .unwrap();
    let fixed = reg
        .get_type_data::<ReflectComponent>(TypeId::of::<Fixed>())
        .unwrap();
    for i in 0..128u32 {
        let mut w = World::new();
        let id = w.spawn_empty().id();
        if i & 1 != 0 {
            w.entity_mut(id).insert(Live {
                score: i,
                slots: vec![2, 4],
                extra: if i & 2 != 0 { Some(vec![1, 8]) } else { None },
                cache: 51,
            });
        }
        if i & 4 != 0 {
            w.entity_mut(id).insert(Fixed {
                slots: vec![5, 6],
                cache: 53,
            });
        }
        w.clear_trackers();
        let mut patch = DynamicStruct::default();
        patch.insert("cache", 101u32);
        if i & 8 != 0 {
            patch.insert("score", i + 200);
        }
        if i & 16 != 0 {
            patch.insert("slots", vec![i + 30]);
        }
        if i & 32 != 0 {
            patch.insert("extra", Some(vec![i + 70]));
        }
        if i & 64 != 0 {
            patch.insert("extra", None::<Vec<u32>>);
        }
        let x = tag(live.apply(w.entity_mut(id), &patch));
        let y = tag(fixed.apply(w.entity_mut(id), &patch));
        for stage in 0..2 {
            if stage == 1 {
                w.clear_trackers();
                live.apply_or_insert_mapped(
                    &mut w.entity_mut(id),
                    &Live {
                        score: i + 11,
                        slots: vec![i],
                        extra: Some(vec![9]),
                        cache: 75,
                    },
                    &reg,
                    &mut (),
                    RelationshipHookMode::Run,
                );
                fixed.apply_or_insert_mapped(
                    &mut w.entity_mut(id),
                    &Fixed {
                        slots: vec![i],
                        cache: 77,
                    },
                    &reg,
                    &mut (),
                    RelationshipHookMode::Run,
                );
            }
            write!(out, "{x} {y}")?;
            let row = w.entity(id);
            if let Some(l) = row.get::<Live>() {
                let t = row.get_change_ticks::<Live>().unwrap();
                let extra = l
                    .extra
                    .as_ref()
                    .map(|v| numbers(v))
                    .unwrap_or_else(|| "-".into());
                write!(
                    out,
                    "|{} {} {} {} {} {}",
                    l.score,
                    numbers(&l.slots),
                    extra,
                    l.cache,
                    t.added.get(),
                    t.changed.get()
                )?;
            } else {
                write!(out, "|-")?;
            }
            if let Some(f) = row.get::<Fixed>() {
                let t = row.get_change_ticks::<Fixed>().unwrap();
                writeln!(
                    out,
                    "|{} {} {} {}",
                    numbers(&f.slots),
                    f.cache,
                    t.added.get(),
                    t.changed.get()
                )?;
            } else {
                writeln!(out, "|-")?;
            }
        }
    }
    out.flush()
}
