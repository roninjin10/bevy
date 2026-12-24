use bevy_app::{App, PreUpdate};
use bevy_camera::{
    Camera, OrthographicProjection, PerspectiveProjection, Projection, RenderTargetInfo,
};
use bevy_camera_controller::pan_orbit_camera::controller::{
    MinimalPanOrbitCameraPlugin,
    component::{OrbitConstraint, PanOrbitCamera},
    smoothing::Smoothing,
};
use bevy_ecs::message::Messages;
use bevy_math::{DVec3, UVec2, Vec2, Vec3};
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
        .add_plugins(MinimalPanOrbitCameraPlugin);
    let mut out = Vec::new();
    let entity = app.world_mut().spawn(Camera::default()).id();
    for i in 0..2048 {
        let ortho = i % 2 == 0;
        let mut projection = if ortho {
            let mut p = OrthographicProjection::default_2d();
            p.scale = 0.25;
            Projection::Orthographic(p)
        } else {
            Projection::Perspective(PerspectiveProjection {
                fov: std::f32::consts::FRAC_PI_2,
                ..Default::default()
            })
        };
        projection.update(400., 200.);
        let mut camera = Camera::default();
        camera.computed.target_info = Some(RenderTargetInfo {
            physical_size: UVec2::new(800, 400),
            scale_factor: 2.,
        });
        camera.computed.clip_from_view = projection.get_clip_from_view();
        let mut c = PanOrbitCamera::default();
        c.orthographic.scale_to_near_clip = 40.;
        c.smoothing = Smoothing {
            pan: Duration::ZERO,
            orbit: Duration::ZERO,
            zoom: Duration::ZERO,
        };
        let anchor = Some(DVec3::new(
            (i % 13) as f64 * 0.2 - 1.,
            (i % 7) as f64 / 8.,
            -3. - (i % 23) as f64,
        ));
        match i % 8 {
            0 | 1 => c.start_pan(anchor),
            2 | 3 => c.start_zoom(anchor),
            4 | 5 => c.start_orbit(anchor),
            _ => {
                c.orbit_constraint = OrbitConstraint::Free;
                c.start_orbit(anchor);
            }
        }
        c.send_screenspace_input(Vec2::new(
            (i * 53 % 201) as f32 - 100.,
            (i * 71 % 251) as f32 - 125.,
        ));
        c.send_zoom_input((i % 31) as f32 - 15.);
        c.enabled = i % 37 != 0;
        let t = Transform::from_translation(Vec3::new(4., 2., -5.));
        let world = app.world_mut();
        world.entity_mut(entity).insert((camera, c, t, projection));
        world.resource_mut::<Messages<RequestRedraw>>().clear();
        world.run_schedule(PreUpdate);
        let s = world.get::<PanOrbitCamera>(entity).unwrap();
        let t = world.get::<Transform>(entity).unwrap();
        let p = world.get::<Projection>(entity).unwrap();
        let extra = match p {
            Projection::Orthographic(o) => [o.near, o.far, o.scale],
            Projection::Perspective(v) => [v.near, v.far, v.fov],
            _ => unreachable!(),
        };
        let requests = world.resource::<Messages<RequestRedraw>>().len();
        out.extend((requests as u32).to_le_bytes());
        for v in t
            .translation
            .to_array()
            .into_iter()
            .chain(t.rotation.to_array())
            .chain(extra)
        {
            out.extend(v.to_le_bytes());
        }
        for v in s
            .anchor_view_space()
            .unwrap()
            .to_array()
            .into_iter()
            .chain([s.last_anchor_depth()])
        {
            out.extend(v.to_le_bytes());
        }
    }
    io::stdout().write_all(&out).unwrap();
}
