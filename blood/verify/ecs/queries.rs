use bevy_ecs::{entity_disabling::Disabled, prelude::*, query::Allow};
use std::io::{self, Write};

#[derive(Component)]
struct Position(i32);
#[derive(Component)]
#[component(storage = "SparseSet")]
struct Velocity(i32);
#[derive(Component)]
struct Frozen;

fn main() -> io::Result<()> {
    let mut out = io::BufWriter::new(io::stdout().lock());
    let mut w = World::new();
    let entities: [Entity; 16] = std::array::from_fn(|_| w.spawn_empty().id());
    let mut seed = 0xca9ef33bu32;
    let mut integrate = w.query_filtered::<(Entity, &mut Position, &Velocity), Without<Frozen>>();
    macro_rules! matches {
        ($filter:ty) => {{
            let mut q = w.query_filtered::<Entity, $filter>();
            let bits = q
                .iter(&w)
                .fold(0u32, |mask, id| mask | (1 << id.index_u32()));
            out.write_all(&bits.to_le_bytes())?;
        }};
    }
    for _ in 0..512 {
        w.clear_trackers();
        for _ in 0..8 {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            let op = ((seed >> 18) % 10) as u8;
            let slot = (seed >> 28) as u8;
            let value = (seed as i8) as i32;
            out.write_all(&[op, slot])?;
            out.write_all(&value.to_le_bytes())?;
            let mut e = w.entity_mut(entities[slot as usize]);
            match op {
                0 | 1 => {
                    e.insert(Position(value));
                }
                2 | 3 => {
                    e.insert(Velocity(value));
                }
                4 => {
                    e.remove::<Position>();
                }
                5 => {
                    e.remove::<Velocity>();
                }
                6 => {
                    e.insert(Frozen);
                }
                7 => {
                    e.remove::<Frozen>();
                }
                8 => {
                    e.insert(Disabled);
                }
                _ => {
                    e.remove::<Disabled>();
                }
            }
        }
        let mut order = [0u8; 16];
        for (i, (id, mut p, v)) in integrate.iter_mut(&mut w).enumerate() {
            order[i] = id.index_u32() as u8;
            p.0 += v.0;
        }
        matches!(With<Position>);
        matches!((With<Position>, Without<Velocity>));
        matches!((With<Position>, With<Velocity>, Without<Frozen>));
        matches!(Or<(Added<Velocity>, Changed<Position>)>);
        matches!((Changed<Velocity>, With<Position>));
        matches!((Added<Position>, Allow<Disabled>));
        matches!((With<Disabled>, Without<Frozen>));
        matches!((Or<(With<Frozen>, Changed<Velocity>)>, Without<Position>));
        matches!(Or<(Changed<Position>, (With<Velocity>, Without<Frozen>))>);
        matches!((With<Velocity>, Allow<Disabled>));
        for e in entities {
            out.write_all(&w.get::<Position>(e).map_or(i32::MIN, |p| p.0).to_le_bytes())?;
        }
        for removed in [
            w.removed::<Position>().collect::<Vec<_>>(),
            w.removed::<Velocity>().collect::<Vec<_>>(),
        ] {
            let mut rows = [0u8; 8];
            for (i, id) in removed.iter().enumerate() {
                rows[i] = id.index_u32() as u8;
            }
            out.write_all(&rows)?;
        }
        out.write_all(&order)?;
    }
    out.flush()
}
