use bevy_app::{App, TaskPoolPlugin, Update};
use bevy_ecs::{message::MessageCursor, prelude::*};
use bevy_input::{
    common_conditions::*,
    keyboard::*,
    prelude::{InputTimestamp, TimestampSource},
    unified::*,
    ButtonState, InputPlugin,
};
use std::{
    io::{self, Write},
    time::Duration,
};

#[derive(Resource, Default)]
struct Ran(u8);

fn mark<const BIT: u8>(mut mask: ResMut<Ran>) {
    mask.0 |= BIT;
}

fn main() -> io::Result<()> {
    let mut app = App::new();
    app.add_plugins((TaskPoolPlugin::default(), InputPlugin))
        .init_resource::<Ran>()
        .add_systems(
            Update,
            (
                mark::<1>.run_if(input_pressed(KeyCode::KeyO)),
                mark::<2>.run_if(input_just_pressed(KeyCode::KeyO)),
                mark::<4>.run_if(input_just_released(KeyCode::KeyO)),
                mark::<8>.run_if(input_toggle_active(false, KeyCode::KeyO)),
                mark::<16>.run_if(input_toggle_active(true, KeyCode::KeyO)),
                mark::<32>.run_if(input_pressed(Key::Character("ø".into()))),
                mark::<64>.run_if(input_just_released(Key::Character("ø".into()))),
            ),
        );
    let window = app.world_mut().spawn_empty().id();
    let device = app.world_mut().spawn_empty().id();
    let mut out = io::BufWriter::new(io::stdout().lock());
    let mut reader = MessageCursor::<InputMessage>::default();
    let mut seed = 671u32;
    for frame in 0..4096u64 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let op = (seed >> 24) as u8;
        let w = app.world_mut();
        w.resource_mut::<Ran>().0 = 0;
        if op & 8 != 0 {
            w.write_message(KeyboardFocusLost);
        }
        for j in 0..(op & 3) {
            let code = if op & 4 != 0 {
                KeyCode::KeyO
            } else {
                KeyCode::KeyP
            };
            let key = Key::Character(if op & 16 != 0 { "ø" } else { "p" }.into());
            let state = if (op >> (5 + j)) & 1 == 0 {
                ButtonState::Pressed
            } else {
                ButtonState::Released
            };
            w.write_message(KeyboardInput {
                key_code: code,
                logical_key: key.clone(),
                state,
                text: None,
                repeat: j > 0,
                window,
            });
            w.write_message(InputMessage {
                control: Control::Button(ButtonControl::Keyboard { code, value: key }),
                value: InputValue::Button(state.is_pressed()),
                repeated: j > 0,
                device,
                window: Some(window),
                timestamp: InputTimestamp {
                    time_since_startup: Duration::from_nanos(frame * 4 + j as u64),
                    source: TimestampSource::Synthetic,
                },
            });
        }
        app.update();
        let w = app.world();
        let q = w.resource::<Messages<InputMessage>>();
        out.write_all(&[
            op,
            w.resource::<Ran>().0,
            q.len() as u8,
            reader.len(q) as u8,
        ])?;
        for msg in reader.read(q) {
            let Control::Button(ButtonControl::Keyboard { code, value }) = &msg.control else {
                unreachable!()
            };
            out.write_all(&[
                (*code == KeyCode::KeyO) as u8,
                (*value == Key::Character("ø".into())) as u8,
                (msg.value == InputValue::Button(true)) as u8,
                msg.repeated as u8,
            ])?;
            out.write_all(&(msg.timestamp.time_since_startup.as_nanos() as u32).to_le_bytes())?;
        }
    }
    out.flush()
}
