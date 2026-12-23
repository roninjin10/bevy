use bevy_ecs::{entity_disabling::Disabled, prelude::*};
use bevy_reflect::{FromReflect, PartialReflect, Reflect, TypeRegistry};
use bevy_world_serialization::{DynamicWorld, DynamicWorldBuilder};
use std::any::TypeId;

#[derive(Component, Reflect)]
#[reflect(Component)]
#[component(storage = "SparseSet")]
struct Rare {
    n: u32,
}
#[derive(Component, Reflect)]
#[reflect(Component)]
struct Normal {
    n: u32,
}
#[derive(Component, Reflect)]
#[reflect(Component)]
#[component(clone_behavior=Ignore)]
struct Local {
    n: u32,
}
#[derive(Resource, Reflect)]
#[reflect(Resource)]
struct Limit {
    n: u32,
}
#[derive(Resource, Reflect)]
#[reflect(Resource)]
struct Offset {
    n: u32,
}
#[derive(Component)]
struct Hidden;

fn values(items: &[Box<dyn PartialReflect>]) -> String {
    let mut s = String::new();
    for item in items {
        let value = item.as_partial_reflect();
        let ty = value.get_represented_type_info().unwrap().type_id();
        macro_rules! field {
            ($t:ty, $key:literal) => {
                if ty == TypeId::of::<$t>() {
                    s.push_str(&format!(
                        concat!($key, "{}"),
                        <$t>::from_reflect(value).unwrap().n
                    ));
                    continue;
                }
            };
        }
        field!(Rare, "R");
        field!(Normal, "N");
        field!(Local, "L");
        field!(Limit, "M");
        field!(Offset, "O");
        unreachable!()
    }
    s
}
fn snapshot(scene: DynamicWorld) {
    let mut s = format!("r{}", values(&scene.resources));
    for row in scene.entities {
        s.push_str(&format!(
            " {}={}",
            row.entity.to_bits(),
            values(&row.components)
        ));
    }
    println!("{s}");
}
fn main() {
    let mut r = TypeRegistry::empty();
    r.register::<Rare>();
    r.register::<Normal>();
    r.register::<Local>();
    r.register::<Limit>();
    r.register::<Offset>();
    for i in 0..256u32 {
        let mut w = World::new();
        if i & 1 == 0 {
            w.register_component::<Rare>();
            w.register_component::<Normal>();
            w.register_component::<Local>();
        } else {
            w.register_component::<Local>();
            w.register_component::<Rare>();
            w.register_component::<Normal>();
        }
        let a = w
            .spawn((Rare { n: i }, Normal { n: i + 10 }, Local { n: i + 20 }))
            .id();
        let b = w
            .spawn((Rare { n: i + 1 }, Disabled, Normal { n: i + 11 }))
            .id();
        let c = w.spawn(Hidden).id();
        if i & 2 != 0 {
            w.insert_resource(Offset { n: i + 30 });
        }
        w.insert_resource(Limit { n: i + 40 });
        if i & 2 == 0 {
            w.insert_resource(Offset { n: i + 30 });
        }
        let owner = w.resource_entity::<Offset>().unwrap();
        if i & 4 != 0 {
            w.remove_resource::<Offset>();
        }
        if i & 8 != 0 {
            w.entity_mut(a).remove::<Normal>();
        }
        snapshot(DynamicWorld::from_world_with(&w, &r));
        let mut builder = DynamicWorldBuilder::from_world(&w, &r);
        if i & 16 != 0 {
            builder = builder
                .deny_all()
                .allow_component::<Rare>()
                .allow_resource::<Limit>();
        }
        if i & 32 != 0 {
            builder = builder.deny_component::<Local>().deny_resource::<Limit>();
        }
        builder = builder
            .extract_entities([a, c, a, owner].into_iter())
            .extract_resources();
        if i & 64 != 0 {
            builder = builder.remove_empty_entities();
        }
        if i & 128 != 0 {
            builder = builder.allow_all();
        }
        snapshot(
            builder
                .extract_entity(b)
                .extract_entity(a)
                .extract_resources()
                .build(),
        );
    }
}
