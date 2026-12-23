use bevy_app::*;
use bevy_ecs::{
    message::{MessageRegistry, ShouldUpdateMessages},
    prelude::*,
};
use bevy_time::{TimePlugin, TimeUpdateStrategy};
use std::{
    io::{self, Write},
    time::Duration,
};

#[derive(Message)]
struct Input(u32);
#[derive(Resource, Default)]
struct Readings {
    values: Vec<u32>,
    runs: u32,
}
#[derive(Resource)]
struct Frame(u32);

fn read(mut reader: MessageReader<Input>, mut log: ResMut<Readings>) {
    log.runs += 1;
    log.values.extend(reader.read().map(|m| m.0));
}
fn emit(mut commands: Commands, frame: Res<Frame>) {
    if frame.0 % 5 < 2 {
        commands.write_message(Input(frame.0 * 2 + 1));
    }
}

fn main() -> io::Result<()> {
    let mut out = io::BufWriter::new(io::stdout().lock());
    for fixed in [false, true] {
        let mut app = App::new();
        app.add_message::<Input>()
            .add_message::<Input>()
            .init_resource::<Readings>()
            .add_systems(Update, emit);
        if fixed {
            app.add_plugins(TimePlugin).add_systems(FixedUpdate, read);
        } else {
            app.add_systems(PreUpdate, read);
        }
        for frame in 0..512u32 {
            app.insert_resource(Frame(frame));
            if fixed {
                let ms = if frame % 17 < 11 {
                    1
                } else {
                    (frame * 19) % 73
                };
                app.insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
                    ms as u64,
                )));
            }
            if frame % 3 != 0 {
                app.world_mut().write_message(Input(frame * 2));
            }
            app.update();
            let w = app.world();
            let q = w.resource::<Messages<Input>>();
            let signal = match w.resource::<MessageRegistry>().should_update {
                ShouldUpdateMessages::Always => 0,
                ShouldUpdateMessages::Waiting => 1,
                ShouldUpdateMessages::Ready => 2,
            };
            out.write_all(&[signal])?;
            let log = w.resource::<Readings>();
            for n in [
                q.len() as u32,
                q.iter_current_update_messages().count() as u32,
                log.runs,
                log.values.len() as u32,
            ] {
                out.write_all(&n.to_le_bytes())?;
            }
            for v in &log.values {
                out.write_all(&v.to_le_bytes())?;
            }
            app.world_mut().resource_mut::<Readings>().values.clear();
        }
    }
    out.flush()
}
