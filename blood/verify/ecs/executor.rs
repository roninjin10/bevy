use bevy_ecs::{prelude::*, schedule::SingleThreadedExecutor};
use std::io::{self, Write};

#[derive(Resource)]
struct Value(u32);
#[derive(Resource)]
struct Frame(u32);
#[derive(Resource, Default)]
struct Trace([u32; 3]);

fn enabled<const BIT: u32>(frame: Res<Frame>) -> bool {
    frame.0 & BIT == 0
}

fn writer<const N: usize>(
    mut commands: Commands,
    frame: Res<Frame>,
    value: Res<Value>,
    mut trace: ResMut<Trace>,
) {
    trace.0[N] = value.0;
    commands.insert_resource(Value(frame.0 * 10 + N as u32 + 1));
}

fn observe(value: Res<Value>, mut trace: ResMut<Trace>) {
    trace.0[2] = value.0;
}

fn main() -> io::Result<()> {
    let mut out = io::BufWriter::new(io::stdout().lock());
    for mode in 0..8 {
        let mut w = World::new();
        let mut s = Schedule::default();
        s.set_executor(SingleThreadedExecutor::new());
        s.set_apply_final_deferred(mode & 4 == 0);
        let a = writer::<0>.run_if(enabled::<1>);
        let b = writer::<1>.run_if(enabled::<2>);
        match mode & 3 {
            0 => s.add_systems((a, b, observe).chain()),
            1 => s.add_systems((a, b, observe).chain_ignore_deferred()),
            2 => s.add_systems(((a, b).chain_ignore_deferred(), observe).chain()),
            _ => s.add_systems((a, ApplyDeferred, b, observe).chain_ignore_deferred()),
        };
        w.insert_resource(Value(0));
        w.init_resource::<Trace>();
        for frame in 0..128 {
            w.insert_resource(Frame(frame));
            w.resource_mut::<Trace>().0 = [u32::MAX; 3];
            s.run(&mut w);
            for item in w.resource::<Trace>().0 {
                out.write_all(&item.to_le_bytes())?;
            }
            out.write_all(&w.resource::<Value>().0.to_le_bytes())?;
            if frame % 5 == 4 || frame == 127 {
                s.apply_deferred(&mut w);
            }
            out.write_all(&w.resource::<Value>().0.to_le_bytes())?;
        }
    }
    out.flush()
}
