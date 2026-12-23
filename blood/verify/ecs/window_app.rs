use bevy_app::{App, TaskPoolPlugin};
use bevy_ecs::{message::MessageCursor, prelude::*};
use bevy_math::DVec2;
use bevy_window::*;
fn main() {
    for case in 0..128 {
        let mut app = App::new();
        let mut primary = Window::default();
        primary
            .resolution
            .set_scale_factor(1.0 + (case % 7) as f32 * 0.25);
        let exit_condition = match case % 3 {
            0 => ExitCondition::OnPrimaryClosed,
            1 => ExitCondition::OnAllClosed,
            _ => ExitCondition::DontExit,
        };
        app.add_plugins((
            TaskPoolPlugin::default(),
            WindowPlugin {
                primary_window: Some(primary),
                exit_condition,
                close_when_requested: case & 4 == 0,
                ..Default::default()
            },
        ));
        if case >= 64 {
            app.add_plugins(bevy_time::TimePlugin);
        }
        let w = app.world_mut();
        let a = w
            .query_filtered::<Entity, With<PrimaryWindow>>()
            .single(w)
            .unwrap();
        let b = w.spawn(Window::default()).id();
        let mut reader = MessageCursor::<CursorMoved>::default();
        for frame in 0..16 {
            if case >= 64 {
                let n = [0, 0, 0, 2, 0, 1, 0, 1][frame % 8];
                app.insert_resource(bevy_time::TimeUpdateStrategy::FixedTimesteps(n));
            }
            let w = app.world_mut();
            let id = if (case + frame) % 3 == 0 { b } else { a };
            if frame % 4 == 2 {
                w.write_message(WindowEvent::CursorLeft(CursorLeft { window: id }));
            }
            let pos = DVec2::new(
                if frame == 4 {
                    1500.0
                } else {
                    (frame * 4 + case) as f64 + 0.125
                },
                (frame * 3) as f64 + 0.75,
            );
            w.write_message(WindowEvent::CursorMoved(RawCursorMoved {
                window: id,
                physical_position: pos,
            }));
            if frame % 5 == 3 {
                w.write_message(WindowEvent::CursorMoved(RawCursorMoved {
                    window: id,
                    physical_position: pos + DVec2::ONE,
                }));
            }
            if frame == 6 || frame == 10 {
                let window = if (frame == 6) == (case & 8 == 0) {
                    a
                } else {
                    b
                };
                w.write_message(WindowEvent::WindowCloseRequested(WindowCloseRequested {
                    window,
                }));
            }
            if frame == 7 && case & 16 != 0 {
                w.entity_mut(a).remove::<ClosingWindow>();
            }
            if frame == 12 && case & 32 != 0 {
                w.write_message(WindowEvent::WindowCloseRequested(WindowCloseRequested {
                    window: a,
                }));
            }
            app.update();
            let w = app.world();
            for entity in [a, b] {
                print!(
                    "{}{}{}{} ",
                    w.get::<Window>(entity).is_some() as u8,
                    w.get::<ClosingWindow>(entity).is_some() as u8,
                    w.get::<CursorOptions>(entity).is_some() as u8,
                    w.get::<Window>(entity)
                        .and_then(|v| v.cursor_position())
                        .is_some() as u8
                );
            }
            let moves = w.resource::<Messages<CursorMoved>>();
            print!(
                "{} {} {} {}",
                app.should_exit().is_some() as u8,
                moves.len(),
                w.resource::<Messages<CursorLeft>>().len(),
                w.resource::<Messages<WindowCloseRequested>>().len()
            );
            for e in reader.read(moves) {
                print!(
                    " {}:{}:{}:{}",
                    (e.window == a) as u8,
                    e.position.x.to_bits(),
                    e.position.y.to_bits(),
                    e.delta.map(|d| d.x.to_bits()).unwrap_or(u32::MAX)
                );
            }
            println!();
        }
    }
}
