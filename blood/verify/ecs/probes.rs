//! Bevy's public image-based lighting constructors and LightPlugin systems.
use bevy_app::{App, TaskPoolPlugin};
use bevy_asset::{AssetApp, AssetPlugin, Assets};
use bevy_camera::{
    primitives::{Aabb, Frustum},
    visibility::ViewVisibility,
    Camera, CameraProjection, PerspectiveProjection, Viewport,
};
use bevy_color::Color;
use bevy_image::Image;
use bevy_light::{
    cluster::{ClusterConfig, ClusterableObjects, Clusters, GlobalClusterSettings},
    ClusteredDecal, EnvironmentMapLight, IrradianceVolume, LightPlugin, LightProbe,
    ParallaxCorrection, RectLight,
};
use bevy_math::{UVec2, Vec3};
use bevy_transform::components::{GlobalTransform, Transform};
use std::io::{self, Write};

fn main() -> io::Result<()> {
    let mut out = io::BufWriter::new(io::stdout().lock());
    let mut images = Assets::<Image>::default();
    for i in 0..512u32 {
        let top = Color::linear_rgba(i as f32 * 0.03125, 1., 0.25, 1.);
        let mid = Color::srgba_u8(
            (i * 11) as u8,
            (i * 13) as u8,
            (i * 27) as u8,
            (i * 7) as u8,
        );
        let bottom = Color::linear_rgba(-0.125, (i * 31 % 257) as f32 * 0.125, 0.75, 0.5);
        let light = if i % 3 == 0 {
            EnvironmentMapLight::solid_color(&mut images, mid)
        } else {
            EnvironmentMapLight::hemispherical_gradient(&mut images, top, mid, bottom)
        };
        assert_eq!(light.diffuse_map.id(), light.specular_map.id());
        let img = images.get(&light.diffuse_map).unwrap();
        out.write_all(img.data.as_deref().unwrap())?;
    }
    let mut app = App::new();
    app.add_plugins((
        TaskPoolPlugin::default(),
        AssetPlugin::default(),
        LightPlugin,
    ));
    app.init_asset::<Image>();
    app.finish();
    app.cleanup();
    let mut camera = Camera::default();
    camera.viewport = Some(Viewport {
        physical_size: UVec2::new(320, 240),
        ..Default::default()
    });
    camera.computed.clip_from_view = PerspectiveProjection::default().get_clip_from_view();
    let frustum = Frustum(bevy_shape::ViewFrustum::from_clip_from_world(
        &camera.computed.clip_from_view,
    ));
    let view = app
        .world_mut()
        .spawn((camera, frustum, ClusterConfig::Single, Clusters::default()))
        .id();
    let rect = app.world_mut().spawn(RectLight::default()).id();
    let probe = app
        .world_mut()
        .spawn((LightProbe::default(), EnvironmentMapLight::default()))
        .id();
    let volume = app.world_mut().spawn(IrradianceVolume::default()).id();
    let decal = app.world_mut().spawn(ClusteredDecal::default()).id();
    let ids = [rect, probe, volume, decal];
    for i in 0..64u32 {
        app.world_mut().insert_resource(GlobalClusterSettings {
            supports_storage_buffers: i & 1 != 0,
            clustered_decals_are_usable: i & 2 != 0,
            gpu_clustering: None,
            max_uniform_buffer_clusterable_objects: 256,
            view_cluster_bindings_max_indices: 16384,
        });
        for (index, &id) in ids.iter().enumerate() {
            let transform = GlobalTransform::from(
                Transform::from_xyz(0., 0., -6. - index as f32).with_scale(Vec3::new(
                    1.,
                    1. + index as f32,
                    2.,
                )),
            );
            let visibility = if i & (4 << index) != 0 {
                ViewVisibility::HIDDEN
            } else {
                ViewVisibility::VISIBLE
            };
            app.world_mut()
                .entity_mut(id)
                .insert((transform, visibility));
        }
        app.update();
        assert!(matches!(
            app.world().get::<ParallaxCorrection>(probe),
            Some(ParallaxCorrection::Auto)
        ));
        for id in [probe, volume, decal] {
            assert_eq!(
                app.world().get::<Aabb>(id).unwrap().half_extents,
                bevy_math::Vec3A::splat(0.5)
            );
        }
        let grid = app.world().get::<Clusters>(view).unwrap();
        let ClusterableObjects::Cpu(lists) = &grid.clusterable_objects else {
            unreachable!()
        };
        let c = &lists[0].counts;
        out.write_all(&grid.last_frame_farthest_z.unwrap().to_le_bytes())?;
        out.write_all(&[
            c.rect_lights as u8,
            c.reflection_probes as u8,
            c.irradiance_volumes as u8,
            c.decals as u8,
        ])?;
    }
    out.flush()
}
