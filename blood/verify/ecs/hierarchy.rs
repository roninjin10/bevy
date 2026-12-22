//! Vary ordered children across three parents and eight leaves.
use bevy_ecs::prelude::*;
use std::io::{self, Write};

fn main() -> io::Result<()> {
    let mut out = io::stdout().lock();
    let mut w = World::new();
    let nodes: [Entity; 11] = std::array::from_fn(|_| w.spawn_empty().id());
    let mut state = 134126u32;
    for _ in 0..2048 {
        state = state.wrapping_mul(1664525).wrapping_add(1013904223);
        let p = (state >> 12) % 3;
        let c = (state >> 20) % 8 + 3;
        let pos = (state >> 4) % 11;
        let op = (state >> 28) % 8;
        let parent = nodes[p as usize];
        let child = nodes[c as usize];
        match op {
            0..=2 => {
                w.entity_mut(parent).add_child(child);
            }
            3..=5 => {
                w.entity_mut(parent).insert_child(pos as usize, child);
            }
            6 => {
                w.entity_mut(parent).detach_child(child);
            }
            _ => {
                w.entity_mut(parent).detach_all_children();
            }
        }
        out.write_all(&[op as u8, p as u8, c as u8, pos as u8])?;
        for id in &nodes[..3] {
            let mut list = [0u8; 8];
            if let Some(children) = w.get::<Children>(*id) {
                for (i, entity) in children.iter().enumerate() {
                    list[i] = entity.index_u32() as u8;
                }
            }
            out.write_all(&list)?;
        }
        for id in &nodes[3..] {
            out.write_all(&[w
                .get::<ChildOf>(*id)
                .map_or(0, |e| e.parent().index_u32() as u8)])?;
        }
    }
    Ok(())
}
