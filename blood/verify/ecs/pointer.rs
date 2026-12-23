use bevy_app::{App, TaskPoolPlugin};
use bevy_ecs::prelude::*;
use bevy_input::{gestures::*, mouse::*, touch::*, ButtonInput, ButtonState, InputPlugin};
use bevy_math::Vec2;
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
    let window = app.world_mut().spawn_empty().id();
    let buttons = [
        MouseButton::Left,
        MouseButton::Right,
        MouseButton::Middle,
        MouseButton::Other(9),
    ];
    let mut seed = 7846u32;
    for _ in 0..4096 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let n = seed >> 29;
        out.write_all(&[n as u8])?;
        for _ in 0..n {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            let kind = (seed >> 28) as u8;
            let id = ((seed >> 23) & 3) as u8;
            let x = seed as i16 as f32 / 256.;
            let y = (seed >> 16) as i16 as f32 / 256.;
            out.write_all(&[kind, id])?;
            out.write_all(&x.to_le_bytes())?;
            out.write_all(&y.to_le_bytes())?;
            let delta = Vec2::new(x, y);
            let event = match kind {
                0..=3 => WindowEvent::MouseButtonInput(MouseButtonInput {
                    window,
                    button: buttons[id as usize],
                    state: if kind & 1 == 0 {
                        ButtonState::Pressed
                    } else {
                        ButtonState::Released
                    },
                }),
                4..=5 => WindowEvent::MouseMotion(MouseMotion { delta }),
                6..=7 => WindowEvent::MouseWheel(MouseWheel {
                    window,
                    unit: if kind == 6 {
                        MouseScrollUnit::Line
                    } else {
                        MouseScrollUnit::Pixel
                    },
                    x,
                    y,
                    phase: TouchPhase::Moved,
                }),
                8..=13 => WindowEvent::TouchInput(TouchInput {
                    window,
                    id: id as u64,
                    position: delta,
                    force: Some(ForceTouch::Normalized((x as f64 + 128.) / 256.)),
                    phase: match kind {
                        8 | 9 => TouchPhase::Started,
                        10 | 11 => TouchPhase::Moved,
                        12 => TouchPhase::Ended,
                        _ => TouchPhase::Canceled,
                    },
                }),
                14 => WindowEvent::PinchGesture(PinchGesture(x)),
                _ => WindowEvent::PanGesture(PanGesture(delta)),
            };
            app.world_mut().write_message(event);
        }
        app.update();
        let w = app.world();
        let state = w.resource::<ButtonInput<MouseButton>>();
        let touches = w.resource::<Touches>();
        let motion = w.resource::<AccumulatedMouseMotion>().delta;
        let scroll = w.resource::<AccumulatedMouseScroll>();
        out.write_all(&[
            u8::from(scroll.unit == MouseScrollUnit::Pixel),
            w.resource::<Messages<PanGesture>>().len() as u8,
            w.resource::<Messages<PinchGesture>>().len() as u8,
        ])?;
        for x in [motion.x, motion.y, scroll.delta.x, scroll.delta.y] {
            out.write_all(&x.to_le_bytes())?;
        }
        for (id, b) in buttons.into_iter().enumerate() {
            let id = id as u64;
            let pressed = touches.get_pressed(id);
            out.write_all(&[
                state.pressed(b) as u8,
                state.just_pressed(b) as u8,
                state.just_released(b) as u8,
                pressed.is_some() as u8,
                touches.just_pressed(id) as u8,
                touches.just_released(id) as u8,
                touches.just_canceled(id) as u8,
            ])?;
            let contact = pressed
                .or_else(|| touches.get_released(id))
                .or_else(|| touches.iter_just_canceled().find(|t| t.id() == id));
            if let Some(t) = contact {
                for x in [
                    t.start_position().x,
                    t.previous_position().x,
                    t.position().x,
                    t.delta().y,
                    t.distance().x,
                ] {
                    out.write_all(&x.to_le_bytes())?;
                }
            }
        }
    }
    out.flush()
}
