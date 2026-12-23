use bevy_app::{App, TaskPoolPlugin};
use bevy_ecs::{message::MessageCursor, prelude::*};
use bevy_input::{gamepad::*, InputPlugin};
use std::io::{self, Write};

fn main() -> io::Result<()> {
    let mut out = io::BufWriter::new(io::stdout().lock());
    let mut app = App::new();
    app.add_plugins((TaskPoolPlugin::default(), InputPlugin));
    let mut settings = GamepadSettings::default();
    settings.axis_settings.insert(
        GamepadAxis::LeftStickX,
        AxisSettings::new(-0.8, -0.15, 0.125, 0.75, 0.1).unwrap(),
    );
    settings.button_settings.insert(
        GamepadButton::South,
        ButtonSettings::new(0.875, 0.25).unwrap(),
    );
    settings.button_axis_settings.insert(
        GamepadButton::South,
        ButtonAxisSettings {
            low: 0.2,
            high: 0.8,
            threshold: 0.05,
        },
    );
    let ids = [
        app.world_mut().spawn(settings).id(),
        app.world_mut().spawn_empty().id(),
    ];
    let mut events = MessageCursor::<GamepadEvent>::default();
    let mut digital = MessageCursor::<GamepadButtonStateChangedEvent>::default();
    let mut seed = 983u32;
    for _ in 0..4096 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let n = (seed >> 28) as u8;
        out.write_all(&[n])?;
        for _ in 0..n {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            let op = (seed >> 27) as u8;
            let id = ids[(op & 1) as usize];
            let v = ((seed >> 8) as i16 >> 5) as f32 / 768.;
            out.write_all(&[op])?;
            out.write_all(&v.to_le_bytes())?;
            let raw = match op >> 1 {
                0..=2 => {
                    let c = GamepadConnectionEvent::new(
                        id,
                        if op < 4 {
                            GamepadConnection::Connected {
                                name: "USB".into(),
                                vendor_id: Some(3),
                                product_id: None,
                            }
                        } else {
                            GamepadConnection::Disconnected
                        },
                    );
                    app.world_mut().write_message(c.clone());
                    RawGamepadEvent::Connection(c)
                }
                3..=8 => RawGamepadEvent::Axis(RawGamepadAxisChangedEvent::new(
                    id,
                    GamepadAxis::LeftStickX,
                    v,
                )),
                _ => RawGamepadEvent::Button(RawGamepadButtonChangedEvent::new(
                    id,
                    GamepadButton::South,
                    v,
                )),
            };
            app.world_mut().write_message(raw);
        }
        app.update();
        let w = app.world();
        let who = |e: Entity| u8::from(e == ids[1]);
        let batch = events.read(w.resource()).collect::<Vec<_>>();
        out.write_all(&[batch.len() as u8])?;
        for event in batch {
            match event {
                GamepadEvent::Connection(c) => {
                    out.write_all(&[who(c.gamepad), u8::from(c.connected())])?
                }
                GamepadEvent::Axis(a) => {
                    out.write_all(&[who(a.entity), 2])?;
                    out.write_all(&a.value.to_le_bytes())?;
                }
                GamepadEvent::Button(b) => {
                    out.write_all(&[who(b.entity), 3 + b.state.is_pressed() as u8])?;
                    out.write_all(&b.value.to_le_bytes())?;
                }
            }
        }
        let edges = digital.read(w.resource()).collect::<Vec<_>>();
        out.write_all(&[edges.len() as u8])?;
        for edge in edges {
            out.write_all(&[who(edge.entity), edge.state.is_pressed() as u8])?;
        }
        for id in ids {
            let b = GamepadButton::South;
            if let Some(pad) = w.get::<Gamepad>(id) {
                out.write_all(&[
                    1,
                    pad.pressed(b) as u8,
                    pad.just_pressed(b) as u8,
                    pad.just_released(b) as u8,
                ])?;
                for v in [
                    pad.get_unclamped(b).unwrap(),
                    pad.get_unclamped(GamepadAxis::LeftStickX).unwrap(),
                    pad.left_stick().x,
                ] {
                    out.write_all(&v.to_le_bytes())?;
                }
            } else {
                out.write_all(&[0])?;
            }
        }
    }
    out.flush()
}
