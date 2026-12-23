use bevy_ecs::{prelude::*, schedule::SingleThreadedExecutor, system::SystemChangeTick};
use std::{
    io::{self, Write},
    sync::Mutex,
};

#[derive(Component)]
struct X(u32);
#[derive(Resource)]
struct Frame(u32);
#[derive(Resource, Default)]
struct Trace(Mutex<[[u32; 6]; 4]>);

fn write(frame: Res<Frame>, mut query: Query<(Entity, &mut X)>, mut commands: Commands) {
    let (id, mut value) = query.single_mut().unwrap();
    match frame.0 % 7 {
        0 | 1 => value.0 += 1,
        2 => {
            commands.entity(id).try_insert(X(frame.0));
        }
        _ => {}
    }
}
fn probe<const I: usize>(trace: Res<Trace>, query: Query<Ref<X>>, ticks: SystemChangeTick) {
    let value = query.single().unwrap();
    trace.0.lock().unwrap()[I] = [
        ticks.last_run().get(),
        ticks.this_run().get(),
        value.0,
        value.last_changed().get(),
        value.is_added() as u32,
        value.is_changed() as u32,
    ];
}
fn check<const I: usize>(
    trace: Res<Trace>,
    query: Query<Ref<X>>,
    ticks: SystemChangeTick,
    frame: Res<Frame>,
) -> bool {
    probe::<I>(trace, query, ticks);
    frame.0 & (1 << I) == 0
}

fn main() -> io::Result<()> {
    let mut out = io::BufWriter::new(io::stdout().lock());
    let mut w = World::new();
    w.init_resource::<Trace>();
    w.spawn(X(0));
    let mut s = Schedule::default();
    s.set_executor(SingleThreadedExecutor::new());
    s.add_systems(
        (
            write,
            probe::<2>.run_if(check::<0>).run_if(check::<1>),
            probe::<3>,
        )
            .chain(),
    );
    for frame in 0..512 {
        w.insert_resource(Frame(frame));
        w.clear_trackers();
        *w.resource::<Trace>().0.lock().unwrap() = [[0; 6]; 4];
        s.run(&mut w);
        let rows = w.resource::<Trace>().0.lock().unwrap();
        for field in rows.iter().flatten() {
            out.write_all(&field.to_le_bytes())?;
        }
        out.write_all(&w.last_change_tick().get().to_le_bytes())?;
        out.write_all(&w.read_change_tick().get().to_le_bytes())?;
    }
    out.flush()
}
