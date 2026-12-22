//! Drive the pinned Rust Messages implementation and export observations.
use bevy_ecs::message::{Message, Messages};
use std::io::{self, Write};

#[derive(Message)]
struct Count(u32);

fn main() -> io::Result<()> {
    let mut out = io::stdout().lock();
    let mut q = Messages::<Count>::default();
    let mut readers = [q.get_cursor(), q.get_cursor()];
    let mut state = 717u32;
    for i in 0..4096 {
        state = state.wrapping_mul(1664525).wrapping_add(1013904223);
        let op = (state >> 28) as u8;
        let reader = &mut readers[((state >> 27) & 1) as usize];
        let mut value = u32::MAX;
        match op {
            0..=5 => value = q.write(Count(i)).id as u32,
            6 => {
                q.write_batch([Count(i), Count(i + 1)]);
            }
            7..=9 => value = reader.read(&q).next().map_or(u32::MAX, |m| m.0),
            10 | 11 => q.update(),
            12 => reader.clear(&q),
            13 => value = q.update_drain().map(|m| m.0).sum(),
            14 => value = q.drain().map(|m| m.0).sum(),
            _ => q.clear(),
        }
        out.write_all(&[op, ((state >> 27) & 1) as u8])?;
        for field in [value, q.len() as u32, q.oldest_message_count() as u32] {
            out.write_all(&field.to_le_bytes())?;
        }
        for r in &readers {
            out.write_all(&(r.len(&q) as u32).to_le_bytes())?;
            out.write_all(&(r.missed_messages(&q) as u32).to_le_bytes())?;
        }
    }
    Ok(())
}
