use bevy_ecs::{entity_disabling::Disabled, prelude::*};
use std::io::{self, Write};

#[derive(Component, PartialEq)]
struct X(i32);
#[derive(Component, PartialEq)]
struct Y(i32);
#[derive(Component, PartialEq)]
#[component(storage = "SparseSet")]
struct A(i32);
#[derive(Component, PartialEq)]
#[component(storage = "SparseSet")]
struct B(i32);

fn probe(w: &World, id: Entity, out: &mut impl Write) -> io::Result<()> {
    let e = w.entity(id);
    let loc = e.location();
    out.write_all(&id.to_bits().to_le_bytes())?;
    out.write_all(&[
        loc.archetype_id.index() as u8,
        loc.archetype_row.index() as u8,
        loc.table_id.as_u32() as u8,
        loc.table_row.index() as u8,
        e.contains::<Disabled>() as u8,
    ])?;
    macro_rules! cell {
        ($ty:ty) => {{
            if let Some(v) = e.get::<$ty>() {
                let ticks = e.get_change_ticks::<$ty>().unwrap();
                out.write_all(&v.0.to_le_bytes())?;
                out.write_all(&ticks.added.get().to_le_bytes())?;
                out.write_all(&ticks.changed.get().to_le_bytes())?;
            } else {
                out.write_all(&[0; 12])?;
            }
        }};
    }
    cell!(X);
    cell!(Y);
    cell!(A);
    cell!(B);
    Ok(())
}

fn main() -> io::Result<()> {
    let mut out = io::BufWriter::new(io::stdout().lock());
    let mut w = World::new();
    let mut slots: [Entity; 64] = std::array::from_fn(|_| w.spawn_empty().id());
    let mut seed = 0x985823acu32;
    for step in 0..16384 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let slot = (seed >> 26) as usize;
        let witness = ((seed >> 20) & 63) as usize;
        let value = (seed as i16) as i32;
        let choices = if step < 8192 { 18 } else { 40 };
        let op = ((seed >> 12) % choices) as u8;
        let id = slots[slot];
        macro_rules! update {
            ($ty:ident) => {{
                match op {
                    4..=7 => {
                        w.entity_mut(id).remove::<$ty>();
                    }
                    8..=11 => {
                        if let Some(mut x) = w.get_mut::<$ty>(id) {
                            x.0 += value;
                        }
                    }
                    20..=39 => {
                        if let Some(mut x) = w.get_mut::<$ty>(id) {
                            match op / 4 {
                                5 => {
                                    let input = if value > 0 { value } else { x.0 };
                                    x.set_if_neq($ty(input));
                                }
                                6 => {
                                    let _ = x.replace_if_neq($ty(value));
                                }
                                7 => {
                                    x.bypass_change_detection().0 = value;
                                }
                                8 => x.set_changed(),
                                _ => x.set_added(),
                            }
                        }
                    }
                    _ => {
                        w.entity_mut(id).insert($ty(value));
                    }
                }
            }};
        }
        match op {
            12 => {
                if w.entity(id).contains::<Disabled>() {
                    w.entity_mut(id).remove::<Disabled>();
                } else {
                    w.entity_mut(id).insert(Disabled);
                }
            }
            13 => {
                w.despawn(id);
                slots[slot] = w.spawn_empty().id();
            }
            _ => match op % 4 {
                0 => update!(X),
                1 => update!(Y),
                2 => update!(A),
                _ => update!(B),
            },
        }
        out.write_all(&[op, slot as u8, witness as u8])?;
        out.write_all(&value.to_le_bytes())?;
        probe(&w, slots[slot], &mut out)?;
        probe(&w, slots[witness], &mut out)?;
        w.increment_change_tick();
    }
    out.flush()
}
