use bevy_app::{App, PostUpdate};
use bevy_camera::{Camera, PerspectiveProjection, Projection, RenderTargetInfo};
use bevy_gizmos::transform_gizmo::{
    TransformGizmoAxis as Axis, TransformGizmoFocus, TransformGizmoMode as Mode,
    TransformGizmoPlugin, TransformGizmoSettings, TransformGizmoState,
};
use bevy_input::{ButtonInput, mouse::MouseButton};
use bevy_math::{UVec2, Vec2, Vec3};
use bevy_transform::{plugins::TransformPlugin, prelude::Transform};
use bevy_window::{CursorGrabMode, CursorOptions, PrimaryWindow, Window};
use std::io::{self, Write};

fn axis(value: Option<Axis>) -> u8 {
    match value {
        None => 0,
        Some(Axis::X) => 1,
        Some(Axis::Y) => 2,
        Some(Axis::Z) => 3,
        Some(Axis::View) => 4,
    }
}

fn main() {
    let mut app = App::new();
    app.init_resource::<ButtonInput<MouseButton>>()
        .add_plugins((TransformPlugin, TransformGizmoPlugin));
    let w = app.world_mut();
    let mut camera = Camera::default();
    let mut projection = Projection::Perspective(PerspectiveProjection {
        fov: std::f32::consts::FRAC_PI_2,
        ..Default::default()
    });
    projection.update(800., 800.);
    camera.computed.clip_from_view = projection.get_clip_from_view();
    camera.computed.target_info = Some(RenderTargetInfo {
        physical_size: UVec2::new(800, 800),
        scale_factor: 1.,
    });
    w.spawn((camera, Transform::from_xyz(0., 0., 10.)));
    let window = w
        .spawn((
            Window::default(),
            PrimaryWindow,
            CursorOptions {
                grab_mode: CursorGrabMode::Locked,
                ..Default::default()
            },
        ))
        .id();
    let entity = w.spawn((Transform::default(), TransformGizmoFocus)).id();
    let mut out = Vec::new();
    let mut picks = [0; 5];
    for i in 0..384 {
        let mode = [Mode::Translate, Mode::Rotate, Mode::Scale][i % 3];
        let snap = i % 2 == 1;
        *w.resource_mut::<TransformGizmoSettings>() = TransformGizmoSettings {
            mode,
            snap_translate: snap.then_some(0.25),
            snap_rotate: snap.then_some(0.125),
            snap_scale: snap.then_some(0.25),
            scale_sensitivity: 0.75,
            axis_hit_distance: 6.,
            confine_cursor: i % 7 != 0,
            ..Default::default()
        };
        *w.resource_mut::<TransformGizmoState>() = TransformGizmoState::default();
        *w.get_mut::<Transform>(entity).unwrap() = Transform::from_scale(Vec3::new(1., 1.5, 0.75));
        let start = match (i / 3) % 4 {
            0 => Vec2::new(435., 400.),
            1 => Vec2::new(400., 365.),
            2 => {
                if mode == Mode::Rotate {
                    Vec2::new(446., 400.)
                } else {
                    Vec2::new(404., 400.)
                }
            }
            _ => Vec2::new(428., 372.),
        };
        for frame in 0..6 {
            let pos = if frame < 2 {
                start
            } else {
                Vec2::new(
                    ((i * 331 + frame * 13) % 131) as f32,
                    ((i * 41 + frame * 29) % 109) as f32,
                ) + Vec2::new(335., 346.)
            };
            let mut buttons = w.resource_mut::<ButtonInput<MouseButton>>();
            buttons.clear();
            if frame == 1 {
                buttons.press(MouseButton::Left);
            }
            if frame == 5 {
                buttons.release(MouseButton::Left);
            }
            w.get_mut::<Window>(window)
                .unwrap()
                .set_cursor_position(Some(pos));
            w.run_schedule(PostUpdate);
            let s = w.resource::<TransformGizmoState>();
            if frame == 1 {
                picks[axis(s.axis) as usize] += 1;
            }
            let t = w.get::<Transform>(entity).unwrap();
            let confined =
                w.get::<CursorOptions>(window).unwrap().grab_mode == CursorGrabMode::Confined;
            out.extend([
                axis(s.hovered_axis),
                axis(s.axis),
                s.active as u8,
                confined as u8,
            ]);
            for f in t
                .translation
                .to_array()
                .into_iter()
                .chain(t.rotation.to_array())
                .chain(t.scale.to_array())
                .chain(s.drag_start_world.to_array())
            {
                out.extend(f.to_le_bytes());
            }
        }
    }
    assert!(picks.iter().all(|n| *n > 0), "{picks:?}");
    io::stdout().write_all(&out).unwrap();
}
