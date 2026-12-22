//! A mutable root, an optional computed state and a mutable substate.
use bevy_app::App;
use bevy_ecs::prelude::*;
use bevy_state::{app::StatesPlugin, prelude::*};
use std::io::{self, Write};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, States)]
struct Mode(u8);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
struct Active(bool);
impl ComputedStates for Active {
    type SourceStates = Mode;
    const ALLOW_SAME_STATE_TRANSITIONS: bool = false;
    fn compute(source: Mode) -> Option<Self> {
        (source.0 != 0).then_some(Self(source.0 == 2))
    }
}

#[derive(Clone, Copy, Default, Debug, PartialEq, Eq, Hash, SubStates)]
#[source(Active = Active(true))]
enum Page {
    #[default]
    Game,
    Pause,
}

#[derive(Resource, Default)]
struct Trace(Vec<u8>);

fn record<S: States + Copy>(app: &mut App, state: S, code: u8) {
    app.add_systems(OnExit(state), move |mut t: ResMut<Trace>| t.0.push(code))
        .add_systems(OnEnter(state), move |mut t: ResMut<Trace>| {
            t.0.push(code + 10)
        });
}

fn main() -> io::Result<()> {
    let mut app = App::new();
    app.add_plugins(StatesPlugin)
        .init_resource::<Trace>()
        .insert_state(Mode(0))
        .add_computed_state::<Active>()
        .add_sub_state::<Page>();
    for i in 0..3 {
        record(&mut app, Mode(i), i);
    }
    record(&mut app, Active(false), 3);
    record(&mut app, Active(true), 4);
    record(&mut app, Page::Game, 5);
    record(&mut app, Page::Pause, 6);
    let w = app.world_mut();
    let mut out = io::stdout().lock();
    let mut rng = 0x378a44u32;
    for frame in 0..1024 {
        rng = rng.wrapping_mul(1664525).wrapping_add(1013904223);
        let root = if frame == 0 {
            0
        } else {
            ((rng >> 12) % 7) as u8
        };
        let page = ((rng >> 24) % 5) as u8;
        if root > 0 {
            let mut next = w.resource_mut::<NextState<Mode>>();
            let value = Mode((root - 1) % 3);
            if root <= 3 {
                next.set(value);
            } else {
                next.set_if_different(value);
            }
        }
        if page > 0 {
            let mut next = w.resource_mut::<NextState<Page>>();
            let value = if page % 2 == 1 {
                Page::Game
            } else {
                Page::Pause
            };
            if page <= 2 {
                next.set(value);
            } else {
                next.set_if_different(value);
            }
        }
        w.run_schedule(StateTransition);
        let mut row = [255; 13];
        row[..6].copy_from_slice(&[
            root,
            page,
            w.get_resource::<State<Active>>()
                .map_or(255, |s| s.get().0 as u8),
            w.get_resource::<PreviousState<Active>>()
                .map_or(255, |s| s.get().0 as u8),
            w.get_resource::<State<Page>>()
                .map_or(255, |s| *s.get() as u8),
            w.get_resource::<PreviousState<Page>>()
                .map_or(255, |s| *s.get() as u8),
        ]);
        let mut trace = w.resource_mut::<Trace>();
        row[6] = trace.0.len() as u8;
        row[7..7 + trace.0.len()].copy_from_slice(&trace.0);
        trace.0.clear();
        out.write_all(&row)?;
    }
    Ok(())
}
