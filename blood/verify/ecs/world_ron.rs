use bevy_ecs::prelude::Entity;
use bevy_reflect::{Reflect, TypeRegistry};
use bevy_world_serialization::{DynamicEntity, DynamicWorld};

#[derive(Reflect)]
#[type_path = "game"]
struct Round(u32);
#[derive(Reflect)]
#[type_path = "game"]
struct Actor {
    name: String,
    enabled: bool,
    actions: Vec<Action>,
    other: Option<Entity>,
    point: (i64, u64),
}
#[derive(Reflect)]
#[type_path = "game"]
enum Action {
    Ready,
    Dash(f32),
    Warp { dest: Entity, speed: f64 },
}

fn main() {
    let mut r = TypeRegistry::new();
    r.register::<Round>();
    r.register::<Actor>();
    for i in 0..128u32 {
        let mut scene = DynamicWorld::default();
        let id = Entity::from_bits(((i as u64) << 32) | (u32::MAX - i) as u64);
        if i & 1 != 0 {
            scene.resources.push(Box::new(Round(i + 100)));
        }
        let mut entity = DynamicEntity {
            entity: id,
            components: vec![],
        };
        if i & 2 != 0 {
            entity.components.push(Box::new(Round(i)));
        }
        if i & 4 != 0 {
            let mut actions = vec![];
            if i & 8 != 0 {
                actions.push(Action::Ready);
            }
            if i & 16 != 0 {
                actions.push(Action::Dash(0.1));
            }
            if i & 32 != 0 {
                actions.push(Action::Warp {
                    dest: Entity::PLACEHOLDER,
                    speed: -0.0,
                });
            }
            entity.components.push(Box::new(Actor {
                name: format!("P{i} '🦀' \"link\"\n"),
                enabled: i & 8 != 0,
                actions,
                other: (i & 64 != 0).then_some(id),
                point: (-(i as i64), u64::MAX - i as u64),
            }));
        }
        scene.entities.push(entity);
        if i & 64 != 0 {
            scene.entities.push(DynamicEntity {
                entity: Entity::PLACEHOLDER,
                components: vec![],
            });
        }
        let text = scene.serialize(&r).unwrap();
        print!("{text}\x1e");
    }
}
