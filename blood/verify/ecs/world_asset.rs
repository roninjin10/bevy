use bevy_ecs::{entity::EntityHashMap, prelude::*, reflect::AppTypeRegistry};
use bevy_reflect::Reflect;
use bevy_world_serialization::WorldAsset;

#[derive(Component, Reflect)]
#[reflect(Component)]
struct Link {
    #[entities]
    target: Entity,
}
#[derive(Component, Reflect)]
#[reflect(Component)]
#[component(clone_behavior = Ignore)]
struct Local {
    n: u32,
}
#[derive(Resource, Reflect)]
#[reflect(Resource)]
struct Focus {
    target: Entity,
}

fn main() {
    let r = AppTypeRegistry::default();
    r.write().register::<Focus>();
    r.write().register::<Link>();
    r.write().register::<Local>();
    for i in 0..128 {
        let mut src = World::new();
        let mut dst = World::new();
        let mut table = EntityHashMap::default();
        let external = Entity::from_raw_u32(1000).unwrap();
        let a = src.spawn_empty().id();
        let b = src.spawn_empty().id();
        let c = src.spawn_empty().id();
        if i & 1 != 0 {
            src.insert_resource(Focus { target: a });
        }
        src.entity_mut(b).insert((
            Link {
                target: if i & 2 != 0 { external } else { a },
            },
            Local { n: 1 },
        ));
        src.entity_mut(a).insert(Link { target: b });
        if i & 4 != 0 {
            src.entity_mut(c).insert(Link { target: external });
        }
        let asset = WorldAsset::new(src);
        let copy = asset.clone_with(&r).unwrap();
        let mut initial = vec![];
        for _ in 0..if i & 8 == 0 { 3 } else { 2 } {
            initial.push(dst.spawn_empty().id());
        }
        if i & 16 != 0 {
            dst.insert_resource(Focus { target: external });
        }
        if i & 32 != 0 {
            table.insert(a, initial[1]);
        }
        if i & 64 != 0 {
            table.insert(b, initial[0]);
            dst.entity_mut(initial[0]).insert(Local { n: 7 });
        }
        for _ in 0..2 {
            asset.write_to_world_with(&mut dst, &mut table, &r).unwrap();
            let x = table[&a];
            let y = table[&b];
            let z = table[&c];
            let target = |id| dst.get::<Link>(id).map_or(0, |v| v.target.to_bits());
            println!(
                "{} {} {} {} {} {} {} {} {} {} {}",
                x.to_bits(),
                y.to_bits(),
                z.to_bits(),
                target(x),
                target(y),
                target(z),
                dst.get::<Local>(y).map_or(0, |v| v.n),
                dst.get_resource::<Focus>()
                    .map_or(0, |v| v.target.to_bits()),
                copy.world.contains_resource::<Focus>(),
                table.len(),
                dst.spawn_empty().id().to_bits()
            );
        }
    }
}
