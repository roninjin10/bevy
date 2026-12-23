use bevy_app::*;
use bevy_ecs::{prelude::*, schedule::ScheduleLabel};
use bevy_time::{Fixed, Time, TimePlugin, TimeUpdateStrategy, Virtual};
use std::{
    io::{self, Write},
    time::Duration,
};

#[derive(ScheduleLabel, Debug, Hash, PartialEq, Eq, Clone)]
struct Custom(u8);

#[derive(Resource, Default)]
struct Trace(Vec<u8>);

fn record<const ID: u8>(mut trace: ResMut<Trace>, time: Res<Time>) {
    trace.0.push(ID);
    trace
        .0
        .extend_from_slice(&(time.elapsed().as_nanos() as u64).to_le_bytes());
    trace
        .0
        .extend_from_slice(&(time.delta().as_nanos() as u64).to_le_bytes());
}

fn main() -> io::Result<()> {
    let mut app = App::new();
    app.add_plugins(TimePlugin)
        .init_resource::<Trace>()
        .add_systems(PreStartup, record::<0>)
        .add_systems(Startup, record::<1>)
        .add_systems(PostStartup, record::<2>)
        .add_systems(PreUpdate, record::<3>)
        .add_systems(FixedFirst, record::<4>)
        .add_systems(FixedPreUpdate, record::<5>)
        .add_systems(FixedUpdate, record::<6>)
        .add_systems(FixedPostUpdate, record::<7>)
        .add_systems(FixedLast, record::<8>)
        .add_systems(Update, record::<9>)
        .add_systems(SpawnScene, record::<10>)
        .add_systems(PostUpdate, record::<11>)
        .add_systems(Last, record::<12>)
        .add_systems(Custom(13), record::<13>)
        .add_systems(Custom(14), record::<14>)
        .add_systems(Custom(15), record::<15>)
        .add_systems(Custom(16), record::<16>)
        .add_systems(Custom(17), record::<17>);
    {
        let mut order = app.world_mut().resource_mut::<MainScheduleOrder>();
        order.insert_startup_after(Startup, Custom(13));
        order.insert_before(First, Custom(14));
        order.insert_before(RunFixedMainLoop, Custom(15));
        order.insert_after(RunFixedMainLoop, Custom(16));
    }
    app.world_mut()
        .resource_mut::<FixedMainScheduleOrder>()
        .insert_after(FixedUpdate, Custom(17));
    for i in 0..128 {
        match i {
            8 => app.world_mut().resource_mut::<Time<Virtual>>().pause(),
            12 => app.world_mut().resource_mut::<Time<Virtual>>().unpause(),
            28 => app
                .world_mut()
                .resource_mut::<Time<Virtual>>()
                .set_relative_speed(2.0),
            64 => app
                .world_mut()
                .resource_mut::<Time<Fixed>>()
                .set_timestep_hz(50.0),
            72 => app
                .world_mut()
                .resource_mut::<Time<Virtual>>()
                .set_relative_speed(0.25),
            _ => {}
        }
        let delta = Duration::from_millis((i * 37 + 12) % 149);
        app.insert_resource(TimeUpdateStrategy::ManualDuration(delta));
        app.update();
    }
    io::stdout().write_all(&app.world().resource::<Trace>().0)
}
