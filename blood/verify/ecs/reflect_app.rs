use bevy_app::*;
use bevy_ecs::{prelude::*, reflect::ReflectCommandExt, schedule::ScheduleLabel};
use bevy_reflect::{Reflect, TypePath};
use bevy_time::{TimePlugin, TimeUpdateStrategy};
use std::{
    io::{self, Write},
    time::Duration,
};

#[derive(Component, Reflect)]
#[reflect(Component)]
struct Value {
    n: u32,
}
#[derive(Resource)]
struct Target(Entity);
#[derive(Resource)]
struct Frame(u32);
#[derive(Resource, Default)]
struct Trace {
    extracted: u32,
    read: u32,
}
#[derive(AppLabel, Debug, Clone, Eq, PartialEq, Hash)]
struct Child;

fn registry() -> AppTypeRegistry {
    let types = AppTypeRegistry::default();
    types.write().register::<Value>();
    types
}

fn startup(mut commands: Commands, id: Res<Target>) {
    commands
        .entity(id.0)
        .insert_reflect(Box::new(Value { n: 3 }));
}
fn step(mut commands: Commands, id: Res<Target>, values: Query<&Value>) {
    let n = values.get(id.0).map(|v| v.n).unwrap_or(0);
    commands
        .entity(id.0)
        .insert_reflect(Box::new(Value { n: n + 5 }));
}
fn clear(mut commands: Commands, id: Res<Target>, frame: Res<Frame>) {
    if frame.0 % 5 == 2 {
        commands.entity(id.0).remove_reflect(Value::type_path());
    }
}
fn observe(
    mut commands: Commands,
    id: Res<Target>,
    values: Query<Ref<Value>>,
    mut trace: ResMut<Trace>,
) {
    trace.read = 0;
    if let Ok(v) = values.get(id.0) {
        trace.read = v.n * 4 + v.is_added() as u32 + 2 * v.is_changed() as u32;
        commands
            .entity(id.0)
            .insert_reflect(Box::new(Value { n: v.n + 1 }));
    }
}
fn snapshot(world: &World, id: Entity) -> u32 {
    world
        .entity(id)
        .get_ref::<Value>()
        .map(|v| v.n * 4 + v.is_added() as u32 + 2 * v.is_changed() as u32)
        .unwrap_or(0)
}

fn main() -> io::Result<()> {
    let mut app = App::new();
    let src = app.world_mut().spawn_empty().id();
    let types = registry();
    app.add_plugins(TimePlugin)
        .insert_resource(types.clone())
        .insert_resource(Target(src))
        .add_systems(Startup, startup)
        .add_systems(FixedUpdate, step)
        .add_systems(PostUpdate, clear);
    let mut sub = SubApp::new();
    let dst = sub.world_mut().spawn_empty().id();
    sub.insert_resource(types)
        .insert_resource(Target(dst))
        .init_resource::<Trace>()
        .add_systems(Update, observe);
    sub.update_schedule = Some(Update.intern());
    sub.set_extract(move |main, child| {
        child.resource_mut::<Trace>().extracted = snapshot(main, src);
        if let Some(v) = main.entity(src).get_ref::<Value>() {
            if v.is_changed() {
                child
                    .entity_mut(dst)
                    .insert_reflect(Box::new(Value { n: v.n }));
            }
        } else {
            child
                .entity_mut(dst)
                .remove_reflect(Value::type_path().into());
        }
    });
    app.insert_sub_app(Child, sub);
    let mut out = io::BufWriter::new(io::stdout().lock());
    for i in 0..512 {
        app.insert_resource(Frame(i));
        app.insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
            ((i * 47 + 5) % 129) as u64,
        )));
        if i % 9 == 5 {
            app.update_sub_app_by_label(Child);
        } else {
            app.update();
        }
        let child = app.sub_app(Child).world();
        let trace = child.resource::<Trace>();
        writeln!(
            out,
            "{} {} {} {}",
            trace.extracted,
            trace.read,
            snapshot(app.world(), src),
            snapshot(child, dst)
        )?;
    }
    out.flush()
}
