use bevy_ecs::{
    prelude::*,
    reflect::ReflectCommandExt,
    reflect::{ReflectBundle, ReflectComponentError},
    relationship::RelationshipHookMode,
    world::CommandQueue,
};
use bevy_reflect::{PartialReflect, Reflect, TypePath, TypeRegistry};
use std::{
    any::TypeId,
    io::{self, Write},
};

#[derive(Component, Reflect)]
#[reflect(Component)]
struct Energy {
    value: u32,
}

#[derive(Component, Reflect)]
#[reflect(Component)]
#[component(storage = "SparseSet")]
struct Count {
    value: u32,
    #[reflect(ignore)]
    cache: u32,
}

#[derive(Component, Reflect)]
#[reflect(Component)]
#[component(immutable)]
struct Lock {
    value: u32,
}

#[derive(Bundle, Reflect)]
#[reflect(Bundle)]
struct Core {
    count: Count,
    lock: Lock,
}

#[derive(Bundle, Reflect)]
#[reflect(Bundle)]
struct Unit {
    energy: Energy,
    core: Core,
}

fn sample(n: u32) -> Unit {
    Unit {
        energy: Energy { value: n },
        core: Core {
            count: Count {
                value: n + 1,
                cache: n + 2,
            },
            lock: Lock { value: n + 3 },
        },
    }
}

fn cell<T: Component>(row: EntityRef, value: impl FnOnce(&T) -> String) -> String {
    let Some(x) = row.get::<T>() else {
        return "-".into();
    };
    let t = row.get_change_ticks::<T>().unwrap();
    format!("{} {} {}", value(x), t.added.get(), t.changed.get())
}

fn main() -> io::Result<()> {
    let mut reg = TypeRegistry::empty();
    reg.register::<Unit>();
    let pack = reg
        .get_type_data::<ReflectBundle>(TypeId::of::<Unit>())
        .unwrap();
    let mut out = io::BufWriter::new(io::stdout().lock());
    for i in 0..64u32 {
        let mut w = World::new();
        let id = w.spawn_empty().id();
        let initial = sample(i + 1);
        if i & 1 != 0 {
            w.entity_mut(id).insert(initial.energy);
        }
        if i & 2 != 0 {
            w.entity_mut(id).insert(initial.core.count);
        }
        if i & 4 != 0 {
            w.entity_mut(id).insert(initial.core.lock);
        }
        let data = sample(i + 100);
        for stage in 0..10 {
            w.clear_trackers();
            let mut tag = String::from("ok");
            match stage {
                0 => {
                    tag = match pack.apply(w.entity_mut(id), &data, &reg) {
                        Err(ReflectComponentError::Immutable(_)) => "immutable",
                        Err(ReflectComponentError::MissingComponent(_)) => "absent",
                        Ok(()) => "ok",
                    }
                    .into()
                }
                1 => pack.apply_or_insert_mapped(
                    &mut w.entity_mut(id),
                    &data,
                    &reg,
                    &mut (),
                    RelationshipHookMode::Run,
                ),
                2 => {
                    if i & 8 != 0 {
                        w.entity_mut(id).remove::<Energy>();
                    }
                    if i & 16 != 0 {
                        w.entity_mut(id).remove::<Lock>();
                    }
                    tag = match pack.take(&mut w.entity_mut(id)) {
                        Some(v) => {
                            let u = v.take::<Unit>().unwrap();
                            format!(
                                "{} {} {} {}",
                                u.energy.value,
                                u.core.count.value,
                                u.core.count.cache,
                                u.core.lock.value
                            )
                        }
                        None => "none".into(),
                    }
                }
                3 => {
                    pack.remove(&mut w.entity_mut(id));
                }
                4 => pack.insert(&mut w.entity_mut(id), &sample(i + 200), &reg),
                5 => {
                    if i & 32 == 0 {
                        pack.remove(&mut w.entity_mut(id));
                    } else {
                        let t = pack
                            .take(&mut w.entity_mut(id))
                            .unwrap()
                            .take::<Unit>()
                            .unwrap();
                        tag = format!("taken {}", t.core.count.cache);
                    }
                }
                6 => {
                    let types = AppTypeRegistry::default();
                    w.insert_resource(types.clone());
                    let mut queue = CommandQueue::default();
                    let mut commands = Commands::new(&mut queue, &w);
                    let mut entity = commands.entity(id);
                    entity.insert_reflect(sample(i + 300).to_dynamic().unwrap());
                    if i & 1 != 0 {
                        entity.remove_reflect(Count::type_path());
                    }
                    entity.remove_reflect("unknown");
                    types.write().register::<Unit>();
                    queue.apply(&mut w);
                }
                7 => {
                    if i & 2 != 0 {
                        w.entity_mut(id).remove_reflect(Energy::type_path().into());
                    }
                    tag = match w.entity_mut(id).take_reflect(Unit::type_path().into()) {
                        Some(v) => {
                            let u = v.take::<Unit>().unwrap();
                            format!("unit {}", u.core.count.value)
                        }
                        None => "none".into(),
                    };
                }
                8 => {
                    let mut entity = w.entity_mut(id);
                    entity.insert_reflect(Box::new(Count {
                        value: i + 400,
                        cache: 88,
                    }));
                    if i & 4 != 0 {
                        let c = entity
                            .take_reflect(Count::type_path().into())
                            .unwrap()
                            .take::<Count>()
                            .unwrap();
                        tag = format!("count {} {}", c.value, c.cache);
                    }
                }
                9 => {
                    let mut queue = CommandQueue::default();
                    let mut commands = Commands::new(&mut queue, &w);
                    let mut entity = commands.entity(id);
                    entity.remove_reflect(Unit::type_path());
                    entity.insert_reflect(Box::new(Energy { value: i + 500 }));
                    queue.apply(&mut w);
                }
                _ => unreachable!(),
            }
            let row = w.entity(id);
            writeln!(
                out,
                "{tag}|{}|{}|{}",
                cell::<Energy>(row, |x| x.value.to_string()),
                cell::<Count>(row, |x| format!("{} {}", x.value, x.cache)),
                cell::<Lock>(row, |x| x.value.to_string())
            )?;
        }
    }
    out.flush()
}
