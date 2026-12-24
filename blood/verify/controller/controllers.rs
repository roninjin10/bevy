use bevy_app::{App, RunFixedMainLoop};
use bevy_camera::Camera;
use bevy_camera_controller::{
    free_camera::{FreeCamera, FreeCameraPlugin, FreeCameraState, VerticalMovementAxis},
    pan_camera::{PanCamera, PanCameraPlugin},
};
use bevy_input::{
    ButtonInput,
    keyboard::KeyCode::{self, *},
    mouse::{
        AccumulatedMouseMotion, AccumulatedMouseScroll, MouseButton, MouseScrollPixelsPerLine,
        MouseScrollUnit,
    },
    touch::Touches,
};
use bevy_math::Vec2;
use bevy_time::{Real, Time};
use bevy_transform::prelude::Transform;
use bevy_window::{CursorOptions, Window};
use std::io::{self, Write};
use std::time::Duration;

fn app() -> App {
    let mut a = App::new();
    a.init_resource::<Time<Real>>()
        .init_resource::<ButtonInput<KeyCode>>()
        .init_resource::<ButtonInput<MouseButton>>()
        .init_resource::<Touches>()
        .init_resource::<AccumulatedMouseMotion>()
        .init_resource::<AccumulatedMouseScroll>()
        .init_resource::<MouseScrollPixelsPerLine>();
    a
}

fn main() {
    let mut free = app();
    free.add_plugins(FreeCameraPlugin);
    let window = free
        .world_mut()
        .spawn((Window::default(), CursorOptions::default()))
        .id();
    let fly = free
        .world_mut()
        .spawn((Camera::default(), FreeCamera::default()))
        .id();
    let mut pan = app();
    pan.add_plugins(PanCameraPlugin);
    pan.world_mut().spawn(Window::default());
    let flat = pan
        .world_mut()
        .spawn((Camera::default(), PanCamera::default()))
        .id();
    let mut out = Vec::new();
    let mut seed = 50231u32;
    for i in 0..4096u32 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let nanos = (i * 7229 % 40001) * 1000;
        let mut mask = (seed >> 12) & 0x307f;
        if i % 9 == 0 {
            mask &= !0x3f;
        }
        if i % 13 == 0 {
            mask |= 128;
        }
        if i % 17 == 0 {
            mask |= 1 << (8 + i % 3);
        }
        if seed & 4 != 0 {
            mask |= 2048;
        }
        let delta = Vec2::new((seed % 61) as f32 - 30., ((seed >> 6) % 41) as f32 - 20.);
        let scroll = ((seed >> 20) % 5) as f32 - 2.;
        let button = seed & 32 != 0;
        for a in [&mut free, &mut pan] {
            let w = a.world_mut();
            w.resource_mut::<Time<Real>>()
                .advance_by(Duration::from_nanos(nanos.into()));
            let mut keys = w.resource_mut::<ButtonInput<KeyCode>>();
            keys.clear();
            for (j, key) in [
                KeyW,
                KeyS,
                KeyA,
                KeyD,
                KeyQ,
                KeyE,
                ShiftLeft,
                KeyM,
                Numpad1,
                Numpad3,
                Numpad7,
                ControlLeft,
                Equal,
                Minus,
            ]
            .into_iter()
            .enumerate()
            {
                if mask & (1 << j) != 0 {
                    keys.press(key);
                } else {
                    keys.release(key);
                }
            }
            let mut buttons = w.resource_mut::<ButtonInput<MouseButton>>();
            buttons.clear();
            if button {
                buttons.press(MouseButton::Right);
            } else {
                buttons.release(MouseButton::Right);
            }
            w.resource_mut::<AccumulatedMouseMotion>().delta = delta;
            let mut wheel = w.resource_mut::<AccumulatedMouseScroll>();
            wheel.delta.y = scroll;
            wheel.unit = if i % 3 == 0 {
                MouseScrollUnit::Pixel
            } else {
                MouseScrollUnit::Line
            };
        }
        if i % 32 == 0 {
            *free.world_mut().get_mut::<Transform>(fly).unwrap() = Transform::default();
            *free.world_mut().get_mut::<FreeCameraState>(fly).unwrap() = FreeCameraState::default();
            *pan.world_mut().get_mut::<Transform>(flat).unwrap() = Transform::default();
            *pan.world_mut().get_mut::<PanCamera>(flat).unwrap() = PanCamera::default();
        }
        free.world_mut()
            .get_mut::<FreeCameraState>(fly)
            .unwrap()
            .enabled = i % 19 != 0;
        free.world_mut()
            .get_mut::<FreeCamera>(fly)
            .unwrap()
            .vertical_movement_axis = if i % 2 == 0 {
            VerticalMovementAxis::World
        } else {
            VerticalMovementAxis::Local
        };
        pan.world_mut().get_mut::<PanCamera>(flat).unwrap().enabled = i % 19 != 0;
        free.world_mut().run_schedule(RunFixedMainLoop);
        pan.world_mut().run_schedule(RunFixedMainLoop);
        let s = free.world().get::<FreeCameraState>(fly).unwrap();
        let t = free.world().get::<Transform>(fly).unwrap();
        let cursor = free.world().get::<CursorOptions>(window).unwrap();
        let p = pan.world().get::<Transform>(flat).unwrap();
        out.extend(mask.to_le_bytes());
        out.extend(nanos.to_le_bytes());
        out.extend([
            button as u8,
            cursor.visible as u8,
            s.rotation_curve.is_some() as u8,
            0,
        ]);
        for n in [delta.x, delta.y, scroll, s.pitch, s.yaw, s.speed_multiplier]
            .into_iter()
            .chain(s.velocity.to_array())
            .chain(t.translation.to_array())
            .chain(t.rotation.to_array())
            .chain(p.translation.to_array())
            .chain(p.rotation.to_array())
            .chain(p.scale.to_array())
        {
            out.extend(n.to_le_bytes());
        }
    }
    io::stdout().write_all(&out).unwrap();
}
