use bevy_ecs::{entity::EntityHashMap, prelude::*};
use bevy_ecs::{entity::MapEntities, reflect::ReflectMapEntities};
use bevy_reflect::{structs::DynamicStruct, PartialReflect, Reflect, TypeRegistry};
use bevy_world_serialization::{DynamicEntity, DynamicWorld, WorldInstanceSpawnError};

#[derive(Component, Reflect)]
#[reflect(Component)]
struct Link {
    #[entities]
    target: Entity,
}

#[derive(Resource, Reflect, MapEntities)]
#[reflect(Resource, MapEntities)]
struct Focus {
    #[entities]
    target: Entity,
}

#[derive(Component, Reflect)]
#[reflect(Component)]
#[component(clone_behavior = Ignore)]
struct Local {
    index: u32,
}

fn main() {
    let mut registry = TypeRegistry::empty();
    registry.register::<Link>();
    registry.register::<Focus>();
    registry.register::<Local>();
    registry.register::<u64>();
    let a = Entity::from_raw_u32(400).unwrap();
    let b = Entity::from_raw_u32(401).unwrap();
    let c = Entity::from_raw_u32(402).unwrap();
    for i in 0..256 {
        let mut world = World::new();
        let mut table = EntityHashMap::default();
        if i & 1 != 0 {
            table.insert(a, world.spawn_empty().id());
        }
        if i & 2 != 0 {
            world.insert_resource(Focus { target: a });
        }
        let mut first: Vec<Box<dyn PartialReflect>> = vec![
            Box::new(Local { index: 12 }),
            Box::new(Link {
                target: if i & 4 != 0 { c } else { b },
            }),
        ];
        let mut resources: Vec<Box<dyn PartialReflect>> = vec![Box::new(Focus {
            target: if i & 8 != 0 { c } else { a },
        })];
        match (i >> 4) & 7 {
            1 => first.push(Box::new(DynamicStruct::default())),
            2 => first.push(Box::new(88u64)),
            3 => first.push(Box::new(111i16)),
            4 => resources.push(Box::new(Link { target: c })),
            5 => resources.push(Box::new(DynamicStruct::default())),
            6 => resources.push(Box::new(111i16)),
            _ => {}
        }
        let mut rows = vec![
            DynamicEntity {
                entity: a,
                components: first,
            },
            DynamicEntity {
                entity: b,
                components: vec![Box::new(Link { target: a })],
            },
        ];
        if i & 128 != 0 {
            rows.reverse();
        }
        let scene = DynamicWorld {
            entities: rows,
            resources,
        };
        for _ in 0..2 {
            world.clear_trackers();
            let result = match scene.write_to_world_with(&mut world, &mut table, &registry) {
                Ok(()) => "ok",
                Err(WorldInstanceSpawnError::NoRepresentedType { .. }) => "untyped",
                Err(WorldInstanceSpawnError::UnregisteredButReflectedType { .. }) => "unknown",
                Err(WorldInstanceSpawnError::UnregisteredComponent { .. }) => "component",
                Err(WorldInstanceSpawnError::UnregisteredResource { .. }) => "resource",
                Err(e) => panic!("{e:?}"),
            };
            let x = table[&a];
            let y = table[&b];
            let z = table.get(&c).map_or(0, |v| v.to_bits());
            let link = |e| world.get::<Link>(e).map_or(0, |v| v.target.to_bits());
            let owner = world.resource_entity::<Focus>().map_or(0, |v| v.to_bits());
            let focus = world
                .get_resource::<Focus>()
                .map_or(0, |v| v.target.to_bits());
            assert!(world.get::<Local>(x).is_none());
            println!(
                "{result} {} {} {z} {} {} {owner} {focus} {}",
                x.to_bits(),
                y.to_bits(),
                link(x),
                link(y),
                world.spawn_empty().id().to_bits()
            );
        }
    }
}
