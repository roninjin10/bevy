use bevy_ecs::{entity::EntityHashMap, prelude::*};
use bevy_reflect::{PartialReflect, Reflect};
use bevy_world_serialization::{DynamicEntity, DynamicWorld, WorldAsset};

#[derive(Component, Reflect, Clone, Copy)]
#[reflect(Component)]
struct Edge {
    #[entities]
    start: Entity,
}
#[derive(Component, Reflect, Clone, Copy)]
#[reflect(Component)]
#[component(immutable, storage = "SparseSet")]
struct Pin {
    #[entities]
    target: Entity,
}

#[derive(Resource, Default)]
struct Trace(String);
fn state(a: Entity, b: Entity, edge: Option<&Edge>, pin: Option<&Pin>) -> String {
    let label = |id: Entity| {
        if id == a {
            'a'
        } else if id == b {
            'b'
        } else {
            'x'
        }
    };
    format!(
        "{}{}",
        edge.map_or('-', |v| label(v.start)),
        pin.map_or('-', |v| label(v.target))
    )
}
fn main() {
    let registry = AppTypeRegistry::default();
    registry.write().register::<Edge>();
    registry.write().register::<Pin>();
    for i in 0..256 {
        let mut src = World::new();
        let mut w = World::new();
        let a = src.spawn_empty().id();
        let b = src.spawn_empty().id();
        let outside = Entity::from_raw_u32(999).unwrap();
        w.init_resource::<Trace>();
        let x = w.spawn_empty().id();
        let y = w.spawn_empty().id();
        let mut table = EntityHashMap::default();
        table.insert(a, x);
        table.insert(b, y);
        if i & 2 != 0 {
            w.entity_mut(x).insert(Edge { start: x });
        }
        if i & 4 != 0 {
            w.entity_mut(x).insert(Pin { target: y });
        }
        macro_rules! watch {
            ($kind:ty,$tag:literal) => {
                w.add_observer(
                    move |e: On<$kind>,
                          q: Query<(Option<&Edge>, Option<&Pin>)>,
                          mut t: ResMut<Trace>| {
                        assert_eq!(e.entity, x);
                        let (edge, pin) = q.get(x).unwrap();
                        t.0.push($tag);
                        t.0.push_str(&state(x, y, edge, pin));
                    },
                );
            };
        }
        watch!(Add<(Edge, Pin)>, 'A');
        watch!(Insert<(Edge, Pin)>, 'I');
        watch!(Discard<(Edge, Pin)>, 'D');
        let mut components: Vec<Box<dyn PartialReflect>> = vec![];
        if i & 64 == 0 {
            let edge = Edge {
                start: if i & 8 != 0 {
                    outside
                } else if i & 32 == 0 {
                    b
                } else {
                    a
                },
            };
            src.entity_mut(a).insert(edge);
            components.push(Box::new(edge));
        }
        if i & 128 == 0 {
            let pin = Pin {
                target: if i & 16 != 0 {
                    outside
                } else if i & 32 == 0 {
                    a
                } else {
                    b
                },
            };
            src.entity_mut(a).insert(pin);
            components.push(Box::new(pin));
        }
        let scene = DynamicWorld {
            resources: vec![],
            entities: vec![
                DynamicEntity {
                    entity: a,
                    components,
                },
                DynamicEntity {
                    entity: b,
                    components: vec![],
                },
            ],
        };
        let asset = WorldAsset::new(src);
        for _ in 0..2 {
            if i & 1 == 0 {
                scene
                    .write_to_world_with(&mut w, &mut table, &registry.read())
                    .unwrap();
            } else {
                asset
                    .write_to_world_with(&mut w, &mut table, &registry)
                    .unwrap();
            }
            let trace = std::mem::take(&mut w.resource_mut::<Trace>().0);
            println!(
                "{} {trace}|{}",
                state(x, y, w.get::<Edge>(x), w.get::<Pin>(x)),
                table.len()
            );
        }
    }
}
