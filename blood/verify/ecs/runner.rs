use bevy_app::*;
use bevy_ecs::prelude::*;
use std::{
    io::{self, Write},
    sync::{
        atomic::{AtomicU8, Ordering},
        Arc,
    },
};

fn main() -> io::Result<()> {
    let mut out = io::BufWriter::new(io::stdout().lock());
    for mode in 0..3u8 {
        for case in 0..64u8 {
            let mut app = App::new();
            match mode {
                0 => {}
                1 => {
                    app.add_plugins(ScheduleRunnerPlugin::run_once());
                }
                _ => {
                    app.add_plugins(ScheduleRunnerPlugin::default());
                }
            }
            let count = Arc::new(AtomicU8::new(0));
            let seen = count.clone();
            app.add_systems(Update, move |mut commands: Commands| {
                let frame = seen.fetch_add(1, Ordering::Relaxed) + 1;
                if frame == case % 5 + 1 {
                    commands.write_message(AppExit::Success);
                    if case & 1 != 0 {
                        commands.write_message(AppExit::from_code(case));
                    }
                    if case & 2 != 0 {
                        commands.write_message(AppExit::from_code(255));
                    }
                }
            });
            app.add_systems(Last, move |mut messages: MessageWriter<AppExit>| {
                if case & 4 != 0 {
                    messages.write(AppExit::from_code(73));
                }
            });
            let result = match app.run() {
                AppExit::Success => 0,
                AppExit::Error(code) => code.get(),
            };
            out.write_all(&[mode, case, count.load(Ordering::Relaxed), result])?;
        }
    }
    out.flush()
}
