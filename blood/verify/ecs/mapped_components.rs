use bevy_ecs::{
    entity::{EntityHashMap, SceneEntityMapper},
    prelude::*,
    reflect::ReflectBundle,
    relationship::RelationshipHookMode,
};
use bevy_reflect::{structs::DynamicStruct, PartialReflect, Reflect, TypeRegistry};
use std::any::TypeId;

#[derive(Component, Reflect)]
#[reflect(Component)]
struct Joint {
    #[entities]
    start: Entity,
    #[entities]
    end: Entity,
    source: Entity,
}

#[derive(Component, Reflect)]
#[reflect(Component)]
#[component(immutable, storage = "SparseSet")]
struct Pin {
    #[entities]
    target: Entity,
}

#[derive(Bundle, Reflect)]
#[reflect(Bundle)]
struct Rig {
    joint: Joint,
    pin: Pin,
}

fn main() {
    let mut reg = TypeRegistry::empty();
    reg.register::<Rig>();
    let pack = reg
        .get_type_data::<ReflectBundle>(TypeId::of::<Rig>())
        .unwrap();
    let component = reg
        .get_type_data::<ReflectComponent>(TypeId::of::<Joint>())
        .unwrap();
    let a = Entity::from_raw_u32(901).unwrap();
    let b = Entity::from_raw_u32(902).unwrap();
    let c = Entity::from_raw_u32(903).unwrap();
    assert!(a.reflect_partial_cmp(&b).is_none());
    assert_eq!(a.reflect_partial_eq(&a.to_bits()), Some(false));
    for i in 0..256 {
        let mut w = World::new();
        let id = w.spawn_empty().id();
        let next = w.spawn_empty().id();
        let mut map = EntityHashMap::default();
        if i & 1 != 0 {
            map.insert(a, id);
        }
        if i & 2 != 0 {
            map.insert(b, next);
        }
        if i & 4 != 0 {
            w.entity_mut(id).insert(Joint {
                start: a,
                end: b,
                source: c,
            });
        }
        if i & 8 != 0 {
            w.entity_mut(id).insert(Pin { target: id });
        }
        w.clear_trackers();
        let rig = Rig {
            joint: Joint {
                start: a,
                end: if i & 16 != 0 { c } else { b },
                source: a,
            },
            pin: Pin {
                target: if i & 32 != 0 { c } else { a },
            },
        };
        SceneEntityMapper::world_scope(&mut map, &mut w, |world, mapper| {
            pack.apply_or_insert_mapped(
                &mut world.entity_mut(id),
                &rig,
                &reg,
                mapper,
                RelationshipHookMode::Run,
            );
        });
        for stage in 0..2 {
            if stage == 1 {
                w.clear_trackers();
                let mut patch = DynamicStruct::default();
                if i & 64 != 0 {
                    patch.insert("end", a);
                }
                if i & 128 != 0 {
                    patch.insert("start", b);
                }
                SceneEntityMapper::world_scope(&mut map, &mut w, |world, mapper| {
                    component.apply_or_insert_mapped(
                        &mut world.entity_mut(id),
                        &patch,
                        &reg,
                        mapper,
                        RelationshipHookMode::Run,
                    );
                });
            }
            let entity = w.entity(id);
            let j = entity.get::<Joint>().unwrap();
            let p = entity.get::<Pin>().unwrap();
            let jt = entity.get_change_ticks::<Joint>().unwrap();
            let pt = entity.get_change_ticks::<Pin>().unwrap();
            println!(
                "{} {} {} {} {} {} {} {} {}",
                j.start.to_bits(),
                j.end.to_bits(),
                j.source.to_bits(),
                p.target.to_bits(),
                jt.added.get(),
                jt.changed.get(),
                pt.added.get(),
                pt.changed.get(),
                map.len()
            );
        }
    }
}
