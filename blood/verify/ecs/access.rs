use bevy_ecs::prelude::*;
use std::io::{self, Write};

#[derive(Component)]
struct X;
#[derive(Component)]
struct Y;
#[derive(Component)]
struct Tag;

#[derive(SystemSet, Debug, PartialEq, Eq, Hash, Clone, Copy)]
enum Set {
    A,
    Middle,
    B,
}

fn add(s: &mut Schedule, set: Set, kind: u8) {
    match kind {
        0 => s.add_systems((|_: Query<&X>| {}).in_set(set)),
        1 => s.add_systems((|_: Query<&mut X>| {}).in_set(set)),
        2 => s.add_systems((|_: Query<&mut Y>| {}).in_set(set)),
        3 => s.add_systems((|_: Query<&mut X, With<Tag>>| {}).in_set(set)),
        4 => s.add_systems((|_: Query<&mut X, Without<Tag>>| {}).in_set(set)),
        5 => s.add_systems((|_: Query<(&mut X, &mut Y)>| {}).in_set(set)),
        6 => s.add_systems((|_: &mut World| {}).in_set(set)),
        7 => s.add_systems((|| {}).in_set(set)),
        _ => unreachable!(),
    };
}

fn main() -> io::Result<()> {
    let mut out = io::BufWriter::new(io::stdout().lock());
    for mode in 0..5 {
        for a in 0..8 {
            for b in 0..8 {
                let mut world = World::new();
                let x = world.register_component::<X>();
                let y = world.register_component::<Y>();
                let mut schedule = Schedule::default();
                add(&mut schedule, Set::A, a);
                add(&mut schedule, Set::B, b);
                match mode {
                    0 => {}
                    1 => {
                        schedule.configure_sets((Set::A, Set::B).chain_weak());
                    }
                    2 => {
                        schedule.configure_sets((Set::A, Set::B).chain());
                    }
                    3 => {
                        schedule.ignore_ambiguity(Set::A, Set::B);
                    }
                    4 => {
                        add(&mut schedule, Set::Middle, 7);
                        schedule.configure_sets((Set::A, Set::Middle, Set::B).chain_weak());
                    }
                    _ => unreachable!(),
                }
                schedule.initialize(&mut world).unwrap();
                let conflicts = &schedule.graph().conflicting_systems().0;
                let mut mask = 0u8;
                for (_, _, ids) in conflicts {
                    for id in ids.iter() {
                        mask |= if *id == x {
                            1
                        } else if *id == y {
                            2
                        } else {
                            4
                        };
                    }
                }
                out.write_all(&[mode, a, b, conflicts.len() as u8, mask])?;
            }
        }
    }
    out.flush()
}
