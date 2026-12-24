use bevy_app::{App, Last, PostUpdate, PreUpdate};
use bevy_camera::{
    Camera, OrthographicProjection, PerspectiveProjection, Projection, RenderTargetInfo,
};
use bevy_camera_controller::pan_orbit_camera::{
    controller::component::PanOrbitCamera,
    extensions::{
        dolly_zoom::{DollyZoomPlugin, DollyZoomTrigger},
        look_to::{LookToPlugin, LookToTrigger},
    },
};
use bevy_ecs::message::Messages;
use bevy_math::{DQuat, DVec3, UVec2, Vec3};
use bevy_time::{Real, Time};
use bevy_transform::prelude::Transform;
use bevy_window::RequestRedraw;
use std::{
    io::{self, Write},
    time::Duration,
};

fn main() {
    let mut app = App::new();
    app.init_resource::<Time<Real>>()
        .add_message::<RequestRedraw>()
        .add_plugins((DollyZoomPlugin, LookToPlugin));
    let world = app.world_mut();
    let id = world.spawn_empty().id();
    let mut out = Vec::new();
    for i in 0..192 {
        let mut camera = Camera::default();
        camera.computed.target_info = Some(RenderTargetInfo {
            physical_size: UVec2::new(800, 400),
            scale_factor: 2.,
        });
        let mut cam = PanOrbitCamera::default().with_initial_anchor_depth(2. + (i % 23) as f64);
        cam.enabled_motion.pan = i % 2 == 0;
        let t = Transform::from_translation(Vec3::new(4., 2., -5.));
        let ortho = Projection::Orthographic(OrthographicProjection {
            scale: 0.05,
            ..OrthographicProjection::default_3d()
        });
        let perspective = Projection::Perspective(PerspectiveProjection {
            fov: 0.5 + (i % 11) as f32 * 0.125,
            ..Default::default()
        });
        let start = if i % 6 == 1 {
            ortho.clone()
        } else {
            perspective.clone()
        };
        if i % 6 < 3 {
            let target_projection = match i % 6 {
                0 => ortho,
                1 => perspective,
                _ => Projection::Perspective(PerspectiveProjection {
                    fov: 1.45,
                    ..Default::default()
                }),
            };
            world.write_message(DollyZoomTrigger {
                camera: id,
                target_projection,
            });
        } else {
            let facing = match i % 6 {
                3 => DVec3::Y,
                4 => DVec3::NEG_X,
                _ => DVec3::new(1., (i % 5) as f64, -2.).normalize(),
            };
            world.write_message(LookToTrigger::auto_snap_up_direction(
                facing,
                id,
                &DQuat::IDENTITY,
                &cam,
            ));
        }
        world.entity_mut(id).insert((camera, cam, t, start));
        for _ in 0..12 {
            world.resource_mut::<Messages<RequestRedraw>>().clear();
            world
                .resource_mut::<Time<Real>>()
                .advance_by(Duration::from_millis(40));
            world.run_schedule(PreUpdate);
            world.run_schedule(PostUpdate);
            world.run_schedule(Last);
            let c = world.get::<PanOrbitCamera>(id).unwrap();
            let t = world.get::<Transform>(id).unwrap();
            let (ortho, lens) = match world.get::<Projection>(id).unwrap() {
                Projection::Orthographic(o) => (true, o.scale),
                Projection::Perspective(p) => (false, p.fov),
                _ => unreachable!(),
            };
            let motion = &c.enabled_motion;
            let flags = ortho as u8
                | (motion.pan as u8) << 1
                | (motion.orbit as u8) << 2
                | (motion.zoom as u8) << 3;
            out.extend([
                flags,
                world.resource::<Messages<RequestRedraw>>().len() as u8,
            ]);
            for v in t
                .translation
                .to_array()
                .into_iter()
                .chain(t.rotation.to_array())
                .chain([lens])
            {
                out.extend(v.to_le_bytes());
            }
            out.extend(c.last_anchor_depth().to_le_bytes());
        }
    }
    io::stdout().write_all(&out).unwrap();
}
