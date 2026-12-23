use bevy_ecs::{prelude::*, schedule::SingleThreadedExecutor};
use std::{
    io::{self, Write},
    sync::Mutex,
};

#[derive(Resource, Default)]
struct State {
    frame: u8,
    bits: u8,
    log: Mutex<Vec<u8>>,
}
impl State {
    fn record(&self, id: u8) {
        self.log.lock().unwrap().extend_from_slice(&[id, self.bits]);
    }
}
fn observe<const ID: u8>(state: Res<State>) {
    state.record(ID);
}
fn write<const ID: u8>(state: Res<State>, mut commands: Commands) {
    state.record(ID);
    commands.queue(|w: &mut World| {
        w.resource_mut::<State>().bits |= ID;
    });
}
fn exclusive(w: &mut World) {
    w.resource::<State>().record(11);
}
fn check<const ID: u8>(state: Res<State>) -> bool {
    state.record(ID);
    state.frame & (1 << (ID - 20)) == 0
}

#[derive(SystemSet, Hash, PartialEq, Eq, Clone, Debug)]
enum Group {
    Begin,
    Empty,
    Outer,
    Inner,
    End,
}

fn build(kind: u8) -> Schedule {
    let mut s = Schedule::default();
    s.set_executor(SingleThreadedExecutor::new());
    match kind {
        0 => {
            s.add_systems((write::<1>, observe::<10>, write::<2>, observe::<12>).chain());
        }
        1 => {
            s.add_systems(
                (
                    (write::<1>, observe::<10>).chain_ignore_deferred(),
                    write::<2>,
                    observe::<12>,
                )
                    .chain(),
            );
        }
        2 => {
            s.add_systems(
                (write::<1>, exclusive, write::<2>, observe::<12>).chain_ignore_deferred(),
            );
        }
        3 => {
            s.configure_sets((Group::Begin, Group::Empty, Group::Outer, Group::End).chain());
            s.configure_sets(Group::Inner.in_set(Group::Outer));
            s.configure_sets(Group::Outer.run_if(check::<20>));
            s.add_systems(observe::<12>.in_set(Group::End));
            s.add_systems(
                (
                    observe::<10>.run_if(check::<21>).run_if(check::<22>),
                    write::<2>.run_if(check::<23>),
                )
                    .chain()
                    .in_set(Group::Inner),
            );
            s.add_systems(write::<1>.in_set(Group::Begin).run_if(check::<24>));
        }
        4 => {
            s.add_systems(
                (
                    write::<1>,
                    observe::<10>,
                    ApplyDeferred,
                    write::<2>,
                    observe::<12>,
                )
                    .chain_ignore_deferred(),
            );
        }
        5 | 6 => {
            let mut settings = s.get_build_settings();
            settings.auto_insert_apply_deferred = false;
            s.set_build_settings(settings)
                .set_apply_final_deferred(kind != 6);
            s.add_systems((write::<1>, observe::<10>, write::<2>, observe::<12>).chain());
        }
        7 => {
            s.add_systems(
                (
                    write::<1>.run_if(check::<20>),
                    observe::<10>.run_if(check::<21>),
                    write::<2>.run_if(check::<22>),
                    observe::<12>.run_if(check::<23>),
                )
                    .chain(),
            );
        }
        8 => {
            s.add_systems(observe::<10>);
            s.add_systems(observe::<11>);
            s.add_systems(observe::<12>);
        }
        _ => unreachable!(),
    }
    s
}

fn main() -> io::Result<()> {
    let mut out = io::BufWriter::new(io::stdout().lock());
    for kind in 0..9 {
        let mut w = World::new();
        w.init_resource::<State>();
        let mut s = build(kind);
        for frame in 0..32 {
            let mut state = w.resource_mut::<State>();
            state.frame = frame;
            state.bits = 0;
            s.run(&mut w);
            w.resource::<State>().record(30);
            s.apply_deferred(&mut w);
            let state = w.resource::<State>();
            state.record(31);
            let mut log = state.log.lock().unwrap();
            out.write_all(&[kind, frame, log.len() as u8])?;
            out.write_all(&log)?;
            log.clear();
        }
    }
    out.flush()
}
