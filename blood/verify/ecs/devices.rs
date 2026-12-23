use bevy_app::{App, TaskPoolPlugin};
use bevy_camera::RenderTarget;
use bevy_ecs::{message::MessageCursor, prelude::*};
use bevy_input::{mouse::*, touch::*, ButtonState, InputPlugin};
use bevy_math::{DVec2, Vec2};
use bevy_picking::{
    input::PointerInputPlugin,
    pointer::{
        PointerAction, PointerButton, PointerId, PointerInput, PointerLocation, PointerPressState,
    },
    PickingPlugin,
};
use bevy_window::{PrimaryWindow, RawCursorMoved, Window, WindowEvent, WindowPlugin};
use std::io::{self, Write};

fn button(b: PointerButton) -> u8 {
    match b {
        PointerButton::Primary => 0,
        PointerButton::Secondary => 1,
        PointerButton::Middle => 2,
    }
}
fn vec2(out: &mut impl Write, v: Vec2) -> io::Result<()> {
    out.write_all(&v.x.to_le_bytes())?;
    out.write_all(&v.y.to_le_bytes())
}

fn main() -> io::Result<()> {
    let mut out = io::BufWriter::new(io::stdout().lock());
    let mut app = App::new();
    let mut a = Window::default();
    a.resolution.set_scale_factor(1.75);
    app.add_plugins((
        TaskPoolPlugin::default(),
        InputPlugin,
        WindowPlugin {
            primary_window: Some(a),
            ..Default::default()
        },
        PickingPlugin,
        PointerInputPlugin,
    ));
    let w = app.world_mut();
    let first = w
        .query_filtered::<Entity, With<PrimaryWindow>>()
        .single(w)
        .unwrap();
    let second = w.spawn(Window::default()).id();
    let primary = RenderTarget::default().normalize(Some(first)).unwrap();
    let mut reader = MessageCursor::<PointerInput>::default();
    for i in 0..2048u32 {
        let w = app.world_mut();
        let window = if i % 3 == 0 { second } else { first };
        let step = i % 8;
        let id = (i / 8) % 3;
        let xy = Vec2::new((i % 71) as f32, (i % 137) as f32);
        let touch = TouchInput {
            window,
            id: id as u64,
            position: xy,
            force: None,
            phase: match step {
                0 => TouchPhase::Started,
                7 => {
                    if i & 8 == 0 {
                        TouchPhase::Ended
                    } else {
                        TouchPhase::Canceled
                    }
                }
                _ => TouchPhase::Moved,
            },
        };
        w.write_message(WindowEvent::TouchInput(touch));
        if step == 2 {
            w.write_message(WindowEvent::TouchInput(touch));
        }
        if i % 5 != 0 {
            w.write_message(WindowEvent::CursorMoved(RawCursorMoved {
                window,
                physical_position: DVec2::new((i % 211) as f64 + 0.125, (i % 173) as f64 + 0.75),
            }));
        }
        w.write_message(WindowEvent::MouseButtonInput(MouseButtonInput {
            window,
            button: [
                MouseButton::Left,
                MouseButton::Right,
                MouseButton::Middle,
                MouseButton::Back,
                MouseButton::Forward,
                MouseButton::Other(9),
            ][(i / 2 % 6) as usize],
            state: if i % 2 == 0 {
                ButtonState::Pressed
            } else {
                ButtonState::Released
            },
        }));
        if step % 3 == 0 {
            w.write_message(WindowEvent::MouseWheel(MouseWheel {
                unit: if i % 2 == 0 {
                    MouseScrollUnit::Line
                } else {
                    MouseScrollUnit::Pixel
                },
                x: xy.x,
                y: -xy.y,
                window,
                phase: TouchPhase::Moved,
            }));
        }
        app.update();
        let w = app.world_mut();
        let batch: Vec<_> = reader
            .read(w.resource::<Messages<PointerInput>>())
            .collect();
        out.write_all(&[batch.len() as u8])?;
        for ev in batch {
            let code = match ev.action {
                PointerAction::Move { .. } => 0,
                PointerAction::Press(b) => 1 + button(b),
                PointerAction::Release(b) => 4 + button(b),
                PointerAction::Cancel => 7,
                PointerAction::Scroll {
                    unit: MouseScrollUnit::Line,
                    ..
                } => 8,
                PointerAction::Scroll { .. } => 9,
            };
            out.write_all(&[
                ev.pointer_id
                    .get_touch_id()
                    .map(|v| v as u8 + 1)
                    .unwrap_or(0),
                u8::from(ev.location.target != primary),
                code,
            ])?;
            vec2(&mut out, ev.location.position)?;
            match ev.action {
                PointerAction::Move { delta } => vec2(&mut out, delta)?,
                PointerAction::Scroll { x, y, phase, .. } => {
                    assert_eq!(phase, TouchPhase::Moved);
                    vec2(&mut out, Vec2::new(x, y))?;
                }
                _ => {}
            }
        }
        let mut query = w.query::<(&PointerId, &PointerLocation, &PointerPressState)>();
        for pid in [PointerId::Mouse, PointerId::Touch(id as u64)] {
            let row = query.iter(w).find(|(p, _, _)| **p == pid);
            if let Some((_, p, s)) = row {
                let flags = 1
                    | (u8::from(s.is_primary_pressed()) << 1)
                    | (u8::from(s.is_secondary_pressed()) << 2)
                    | (u8::from(s.is_middle_pressed()) << 3)
                    | (u8::from(p.location.is_some()) << 4);
                out.write_all(&[flags])?;
                if let Some(location) = p.location() {
                    vec2(&mut out, location.position)?;
                }
            } else {
                out.write_all(&[0])?;
            }
        }
    }
    out.flush()
}
