use bevy_app::{App, PreStartup, PreUpdate, Update};
use bevy_ecs::{entity_disabling::Disabled, prelude::*};
use bevy_state::{app::StatesPlugin, prelude::*};
use std::io::{self, Write};

#[derive(Message)]
struct Pulse;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, States)]
struct Mode(u8);

#[derive(Default, Resource)]
struct Trace(Vec<u8>);

#[derive(Default, Resource)]
struct Changes(u32);

fn main() -> io::Result<()> {
    let mut app = App::new();
    app.add_plugins(StatesPlugin)
        .init_resource::<Trace>()
        .init_resource::<Changes>()
        .add_systems(
            Update,
            (|mut c: ResMut<Changes>| c.0 += 1).run_if(state_changed::<Mode>),
        )
        .insert_state(Mode(2))
        .insert_state(Mode(0))
        .add_message::<Pulse>()
        .clear_messages_on_exit::<Pulse>(Mode(1))
        .clear_messages_on_enter::<Pulse>(Mode(2))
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

    let w = app.world_mut();
    let root = w
        .spawn((DisableOnEnter(Mode(1)), EnableOnExit(Mode(1))))
        .id();
    let child = w.spawn(ChildOf(root)).id();
    let other = w
        .spawn((DisableOnExit(Mode(2)), EnableOnEnter(Mode(2))))
        .id();
    let mut out = io::stdout().lock();
    for i in 0..1024 {
        let op = (i * 13 % 7) as u8;
        let target = Mode(((i * 37 / 11) % 3) as u8);
        let w = app.world_mut();
        let exiting = w.spawn((Disabled, DespawnOnExit(target))).id();
        let entering = w.spawn(DespawnOnEnter(target)).id();
        w.write_message(Pulse);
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
        out.write_all(&[
            w.get::<Disabled>(root).is_some() as u8,
            w.get::<Disabled>(child).is_some() as u8,
            w.get::<Disabled>(other).is_some() as u8,
            w.get_entity(exiting).is_ok() as u8,
            w.get_entity(entering).is_ok() as u8,
            w.resource::<Messages<Pulse>>().is_empty() as u8,
        ])?;
        out.write_all(&w.resource::<Changes>().0.to_le_bytes())?;
        let _ = w.despawn(exiting);
        let _ = w.despawn(entering);
    }
    Ok(())
}
