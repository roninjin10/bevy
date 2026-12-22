use bevy_ecs::prelude::*;
use std::io::{self, Write};

#[derive(Component)]
struct Position(i32);
#[derive(Component)]
struct Velocity(i32);

fn main() -> io::Result<()> {
    let mut out = io::stdout().lock();
    let mut world = World::new();
    let mut slots = [Entity::PLACEHOLDER; 64];
    let mut seed = 0x19aefb32u32;
    for _ in 0..4096 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let index = (seed >> 26) as usize;
        let value = (seed as i16) as i32;
        let old = slots[index];
        let op = if world.get_entity(old).is_err() {
            0
        } else {
            (seed >> 22) % 7 + 1
        };
        match op {
            0 => slots[index] = world.spawn(Position(value)).id(),
            1 => {
                world.entity_mut(old).insert(Position(value));
            }
            2 => {
                world.entity_mut(old).insert(Velocity(value));
            }
            3 => {
                world.entity_mut(old).remove::<Position>();
            }
            4 => {
                world.entity_mut(old).remove::<Velocity>();
            }
            5 => {
                world.despawn(old);
            }
            6 => {
                let mut query = world.query::<(&mut Position, &Velocity)>();
                for (mut p, v) in query.iter_mut(&mut world) {
                    p.0 += v.0;
                }
            }
            _ => {}
        }
        let entity = slots[index];
        out.write_all(&[op as u8, index as u8])?;
        out.write_all(&value.to_le_bytes())?;
        out.write_all(&entity.to_bits().to_le_bytes())?;
        out.write_all(&[world.get_entity(entity).is_ok() as u8])?;
        out.write_all(
            &world
                .get::<Position>(entity)
                .map_or(i32::MIN, |p| p.0)
                .to_le_bytes(),
        )?;
        out.write_all(
            &world
                .get::<Velocity>(entity)
                .map_or(i32::MIN, |v| v.0)
                .to_le_bytes(),
        )?;
    }
    Ok(())
}
