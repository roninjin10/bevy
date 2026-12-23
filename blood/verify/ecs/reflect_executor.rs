use bevy_ecs::{prelude::*, reflect::ReflectCommandExt, schedule::SingleThreadedExecutor};
use bevy_reflect::{Reflect, TypePath};
use std::io::{self, Write};

#[derive(Component, Reflect)]
#[reflect(Component)]
#[component(storage = "SparseSet")]
struct Counter {
    value: u32,
}

#[derive(Resource)]
struct Target(Entity);
#[derive(Resource)]
struct Frame(u32);
#[derive(Resource, Default)]
struct Trace([u32; 3]);

fn enabled<const BIT: u32>(frame: Res<Frame>) -> bool {
    frame.0 & BIT == 0
}

fn read(values: &Query<Ref<Counter>>, id: Entity) -> u32 {
    values
        .get(id)
        .map(|c| c.value * 4 + 2 * c.is_changed() as u32 + c.is_added() as u32)
        .unwrap_or(0)
}

fn write<const N: usize>(
    mut commands: Commands,
    frame: Res<Frame>,
    target: Res<Target>,
    values: Query<Ref<Counter>>,
    mut trace: ResMut<Trace>,
) {
    trace.0[N] = read(&values, target.0);
    let mut entity = commands.entity(target.0);
    if frame.0 & (4 << N) != 0 {
        entity.remove_reflect(Counter::type_path());
    } else {
        entity.insert_reflect(Box::new(Counter {
            value: frame.0 * 10 + N as u32 + 1,
        }));
    }
}
fn observe(target: Res<Target>, values: Query<Ref<Counter>>, mut trace: ResMut<Trace>) {
    trace.0[2] = read(&values, target.0);
}

fn main() -> io::Result<()> {
    let mut out = io::BufWriter::new(io::stdout().lock());
    for mode in 0..8 {
        let mut w = World::new();
        let mut s = Schedule::default();
        s.set_executor(SingleThreadedExecutor::new());
        s.set_apply_final_deferred(mode & 4 == 0);
        let a = write::<0>.run_if(enabled::<1>);
        let b = write::<1>.run_if(enabled::<2>);
        match mode & 3 {
            0 => s.add_systems((a, b, observe).chain()),
            1 => s.add_systems((a, b, observe).chain_ignore_deferred()),
            2 => s.add_systems(((a, b).chain_ignore_deferred(), observe).chain()),
            _ => s.add_systems((a, ApplyDeferred, b, observe).chain_ignore_deferred()),
        };
        let types = AppTypeRegistry::default();
        types.write().register::<Counter>();
        w.insert_resource(types);
        let id = w.spawn_empty().id();
        w.insert_resource(Target(id));
        w.init_resource::<Trace>();
        let current = |world: &World| world.get::<Counter>(id).map(|c| c.value).unwrap_or(0);
        for frame in 0..128 {
            w.insert_resource(Frame(frame));
            w.resource_mut::<Trace>().0 = [u32::MAX; 3];
            s.run(&mut w);
            let [first, second, seen] = w.resource::<Trace>().0;
            let after = current(&w);
            if frame % 5 == 4 || frame == 127 {
                s.apply_deferred(&mut w);
            }
            writeln!(out, "{first} {second} {seen} {after} {}", current(&w))?;
        }
    }
    out.flush()
}
