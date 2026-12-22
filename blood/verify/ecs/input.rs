//! Collect input state directly from Bevy's ButtonInput and Axis.
use bevy_input::{Axis, ButtonInput};
use std::io::{self, Write};

fn main() -> io::Result<()> {
    let mut out = io::stdout().lock();
    let mut buttons = ButtonInput::<u8>::default();
    let mut axes = Axis::<u8>::default();
    let mut state = 714u32;
    for _ in 0..4096 {
        state = state.wrapping_mul(1664525).wrapping_add(1013904223);
        let key = ((state >> 24) & 7) as u8;
        let op = (state >> 28) as u8;
        let x = (state as i16) as f32 / 1024.0;
        let mut old = None;
        match op {
            0..=3 => buttons.press(key),
            4..=5 => buttons.release(key),
            6 => buttons.clear(),
            7 => buttons.reset(key),
            8 => buttons.reset_all(),
            9 => buttons.release_all(),
            10 => {
                buttons.clear_just_pressed(key);
            }
            11 => {
                buttons.clear_just_released(key);
            }
            12 => old = axes.remove(key),
            _ => old = axes.set(key, x),
        }
        out.write_all(&[op, key])?;
        out.write_all(&x.to_le_bytes())?;
        for k in 0..8 {
            out.write_all(&[
                buttons.pressed(k) as u8,
                buttons.just_pressed(k) as u8,
                buttons.just_released(k) as u8,
            ])?;
        }
        for value in [old, axes.get_unclamped(key), axes.get(key)] {
            out.write_all(&value.unwrap_or(f32::INFINITY).to_le_bytes())?;
        }
    }
    Ok(())
}
