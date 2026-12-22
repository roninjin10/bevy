use bevy_app::{App, PreStartup, PreUpdate, Update};
use bevy_ecs::prelude::*;
use bevy_state::{app::StatesPlugin, prelude::*};
use std::io::{self, Write};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, States)]
struct Mode(u8);

#[derive(Default, Resource)]
struct Trace(Vec<u8>);

fn main() -> io::Result<()> {
    let mut app = App::new();
    app.add_plugins(StatesPlugin)
        .init_resource::<Trace>()
        .insert_state(Mode(2))
        .insert_state(Mode(0))
        .add_systems(PreStartup, |mut t: ResMut<Trace>| t.0.push(1))
        .add_systems(PreUpdate, |mut t: ResMut<Trace>| t.0.push(2))
        .add_systems(Update, |mut t: ResMut<Trace>| t.0.push(3));
    for src in 0..3 {
        app.add_systems(OnExit(Mode(src)), move |mut t: ResMut<Trace>| {
            t.0.push(10 + src)
        })
        .add_systems(OnEnter(Mode(src)), move |mut t: ResMut<Trace>| {
            t.0.push(30 + src)
        });
        for dst in 0..3 {
            app.add_systems(
                OnTransition {
                    exited: Mode(src),
                    entered: Mode(dst),
                },
                move |mut t: ResMut<Trace>| t.0.push(20 + src * 3 + dst),
            );
        }
    }

    let mut out = io::stdout().lock();
    for i in 0..1024 {
        let op = (i * 13 % 7) as u8;
        let target = Mode(((i * 37 / 11) % 3) as u8);
        let mut next = app.world_mut().resource_mut::<NextState<Mode>>();
        match op {
            0 => (),
            1 => next.set(target),
            2 => next.set_if_different(target),
            3 => {
                next.set(target);
                next.set_if_different(target);
            }
            4 => {
                next.set(target);
                next.reset();
            }
            5 => {
                next.set(Mode((target.0 + 1) % 3));
                next.set_if_different(target);
            }
            _ => {
                next.set_if_different(target);
                next.set(target);
            }
        }
        app.update();
        let w = app.world_mut();
        let current = w.resource::<State<Mode>>().get().0;
        let previous = w
            .get_resource::<PreviousState<Mode>>()
            .map_or(255, |p| p.get().0);
        let mut trace = w.resource_mut::<Trace>();
        out.write_all(&[op, target.0, current, previous, trace.0.len() as u8])?;
        out.write_all(&trace.0)?;
        trace.0.clear();
    }
    Ok(())
}
