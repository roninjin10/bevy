use bevy_app::*;
use bevy_ecs::prelude::*;
use bevy_time::{Time, TimePlugin, TimeUpdateStrategy};
use std::{
    io::{self, Write},
    time::Duration,
};

#[derive(Component)]
struct X(u32);
#[derive(Component)]
#[component(storage = "SparseSet")]
struct V(u32);
#[derive(Resource)]
struct Frame(u32);
#[derive(Resource, Default)]
struct Trace(Vec<u8>);

fn startup(mut commands: Commands) {
    commands.spawn((X(3), V(2)));
}
fn enabled(frame: Res<Frame>, time: Res<Time>) -> bool {
    frame.0 % 5 != 2 && time.elapsed().as_nanos() / time.delta().as_nanos() % 7 != 0
}
fn step(mut commands: Commands, query: Query<(Entity, &X, &V)>) {
    let (id, x, v) = query.single().unwrap();
    commands.entity(id).insert(X(x.0 + v.0));
}
fn sample<const CODE: u8>(query: Query<Ref<X>>, time: Res<Time>, mut trace: ResMut<Trace>) {
    let x = query.single().unwrap();
    trace
        .0
        .extend_from_slice(&[CODE, x.is_added() as u8, x.is_changed() as u8]);
    trace.0.extend_from_slice(&x.0.to_le_bytes());
    trace
        .0
        .extend_from_slice(&(time.elapsed().as_nanos() as u64).to_le_bytes());
}
fn main() -> io::Result<()> {
    let mut app = App::new();
    app.add_plugins(TimePlugin)
        .init_resource::<Trace>()
        .add_systems(Startup, startup)
        .add_systems(FixedUpdate, (step.run_if(enabled), sample::<1>).chain())
        .add_systems(Update, sample::<2>)
        .add_systems(
            PostUpdate,
            sample::<3>.run_if(|frame: Res<Frame>| frame.0 % 3 == 0),
        );
    for i in 0..512 {
        app.insert_resource(Frame(i));
        app.insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
            ((i * 47 + 5) % 129) as u64,
        )));
        app.update();
    }
    io::stdout().write_all(&app.world().resource::<Trace>().0)
}
