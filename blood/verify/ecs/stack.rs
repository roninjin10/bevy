#[path = "../../../crates/bevy_ui/src/stack.rs"]
mod stack;
use bevy_ecs::prelude::*;
use stack::{ComputedStackIndex, UiStack, ui_stack_system};
use std::io::{self, Write};

#[derive(Component)]
pub struct GhostNode;
#[derive(Component)]
pub struct GlobalZIndex(i32);
#[derive(Component)]
pub struct ZIndex(i32);

fn main() -> io::Result<()> {
    let mut out = io::BufWriter::new(io::stdout().lock());
    for i in 0..1024 {
        let mut w = World::new();
        w.init_resource::<UiStack>();
        let ids = [(); 8].map(|_| w.spawn(ComputedStackIndex::default()).id());
        for (child, parent) in [0, 0, 2, 2, 0, 3, 5].into_iter().enumerate() {
            w.entity_mut(ids[child + 1]).insert(ChildOf(ids[parent]));
        }
        w.entity_mut(ids[1])
            .insert(GlobalZIndex(if i & 1 != 0 { 0 } else { 4 }));
        if i & 2 == 0 {
            w.entity_mut(ids[2]).insert(GhostNode);
        }
        if i & 4 != 0 {
            w.entity_mut(ids[2]).insert(ZIndex(2));
        }
        w.entity_mut(ids[3])
            .insert(ZIndex(if i & 8 == 0 { 3 } else { 0 }));
        w.entity_mut(ids[4])
            .insert(ZIndex(if i & 16 == 0 { -3 } else { 0 }));
        if i & 32 != 0 {
            w.entity_mut(ids[5]).insert(GlobalZIndex(1));
        }
        w.entity_mut(ids[6])
            .insert(GlobalZIndex(if i & 64 == 0 { -1 } else { 0 }));
        if i & 128 == 0 {
            w.entity_mut(ids[7]).insert(GhostNode);
        }
        if i & 256 != 0 {
            w.entity_mut(ids[0]).insert(GhostNode);
        }
        if i & 512 != 0 {
            w.entity_mut(ids[0]).insert(ZIndex(4));
        }
        let mut schedule = Schedule::default();
        schedule.add_systems(ui_stack_system);
        for frame in 0..2 {
            if frame == 1 {
                w.entity_mut(ids[2]).insert(ZIndex(2));
                w.entity_mut(ids[5]).remove::<GlobalZIndex>();
                w.entity_mut(ids[7]).insert(ChildOf(ids[2]));
            }
            schedule.run(&mut w);
            let stack = w.resource::<UiStack>();
            assert_eq!(stack.is_empty(), stack.len() == 0);
            let mut part = [u8::MAX; 8];
            for (index, layer) in stack.partitions().enumerate() {
                for entity in layer {
                    part[ids.iter().position(|v| v == entity).unwrap()] = index as u8;
                }
            }
            for (index, entity) in ids.into_iter().enumerate() {
                let position = w
                    .get::<ComputedStackIndex>(entity)
                    .unwrap()
                    .get()
                    .map_or(u8::MAX, |v| v as u8);
                out.write_all(&[position, part[index]])?;
            }
        }
    }
    out.flush()
}
