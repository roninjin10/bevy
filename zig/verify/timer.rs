//! Build a deterministic binary trace directly from the pinned Bevy sources.
#![allow(dead_code)]
#[path = "../../crates/bevy_time/src/stopwatch.rs"]
mod stopwatch;
use stopwatch::Stopwatch;
#[path = "../../crates/bevy_time/src/timer.rs"]
mod timer;
use std::{
    io::{self, Write},
    time::Duration,
};
use timer::{Timer, TimerMode::*};

fn main() -> io::Result<()> {
    let mut out = io::stdout().lock();
    let mut t = Timer::new(Duration::ZERO, Once);
    let mut seed = 0x512c78u64;
    for _ in 0..8192 {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        let op = (seed >> 60) as u8;
        let ns = match (seed >> 32) % 16 {
            0 => 0,
            1 => 1,
            2 => u64::MAX,
            _ => seed % 10_000_000_000,
        };
        let d = Duration::from_nanos(ns);
        match op {
            0 => t.pause(),
            1 => t.unpause(),
            2 => t.reset(),
            3 => t.finish(),
            4 => t.almost_finish(),
            5 => t.set_mode(Once),
            6 => t.set_mode(Repeating),
            7 => t.set_elapsed(d),
            8 | 9 => t.set_duration(d),
            _ => {
                t.tick(d);
            }
        }
        out.write_all(&[op])?;
        out.write_all(&ns.to_le_bytes())?;
        out.write_all(&t.elapsed().as_nanos().to_le_bytes())?;
        out.write_all(&t.remaining().as_nanos().to_le_bytes())?;
        out.write_all(&t.times_finished_this_tick().to_le_bytes())?;
        out.write_all(&t.fraction().to_le_bytes())?;
        out.write_all(&[t.is_finished() as u8, t.is_paused() as u8])?;
    }
    Ok(())
}
