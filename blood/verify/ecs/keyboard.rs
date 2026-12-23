use bevy_app::{App, TaskPoolPlugin};
use bevy_ecs::prelude::*;
use bevy_input::{keyboard::*, ButtonInput, ButtonState, InputPlugin};
use bevy_window::{WindowEvent, WindowPlugin};
use std::io::{self, Write};

fn main() -> io::Result<()> {
    let mut out = io::BufWriter::new(io::stdout().lock());
    let mut app = App::new();
    app.add_plugins((
        TaskPoolPlugin::default(),
        InputPlugin,
        WindowPlugin::default(),
    ));
    let windows = [
        app.world_mut().spawn_empty().id(),
        app.world_mut().spawn_empty().id(),
    ];
    let codes = [
        KeyCode::KeyO,
        KeyCode::ShiftRight,
        KeyCode::Space,
        KeyCode::F35,
        KeyCode::Unidentified(NativeKeyCode::MacOS(78)),
        KeyCode::ArrowLeft,
        KeyCode::Enter,
        KeyCode::IntlYen,
    ];
    let keys = [
        Key::Character("ø".into()),
        Key::Shift,
        Key::Dead(Some('^')),
        Key::F35,
        Key::Unidentified(NativeKey::Web("custom".into())),
        Key::ArrowLeft,
        Key::Enter,
        Key::Character("👋".into()),
    ];
    let mut seed = 20624u32;
    for _ in 0..4096 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let n = (seed >> 28) as u8;
        out.write_all(&[n])?;
        for _ in 0..n {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            let action = (seed >> 24) as u8;
            let physical = ((seed >> 16) & 7) as u8;
            let logical = ((seed >> 8) & 7) as u8;
            out.write_all(&[action, physical, logical])?;
            let event = if action < 16 {
                WindowEvent::KeyboardFocusLost(KeyboardFocusLost)
            } else {
                WindowEvent::KeyboardInput(KeyboardInput {
                    window: windows[(action & 1) as usize],
                    key_code: codes[physical as usize],
                    logical_key: keys[logical as usize].clone(),
                    state: if action & 2 == 0 {
                        ButtonState::Pressed
                    } else {
                        ButtonState::Released
                    },
                    repeat: action & 4 != 0,
                    text: (action & 8 != 0).then(|| "^ø".into()),
                })
            };
            app.world_mut().write_message(event);
        }
        app.update();
        let w = app.world();
        let physical = w.resource::<ButtonInput<KeyCode>>();
        let logical = w.resource::<ButtonInput<Key>>();
        out.write_all(&[
            w.resource::<Messages<KeyboardInput>>().len() as u8,
            w.resource::<Messages<KeyboardFocusLost>>().len() as u8,
        ])?;
        for (code, key) in codes.into_iter().zip(&keys) {
            out.write_all(&[
                physical.pressed(code) as u8,
                physical.just_pressed(code) as u8,
                physical.just_released(code) as u8,
                logical.pressed(key.clone()) as u8,
                logical.just_pressed(key.clone()) as u8,
                logical.just_released(key.clone()) as u8,
            ])?;
        }
    }
    out.flush()
}
