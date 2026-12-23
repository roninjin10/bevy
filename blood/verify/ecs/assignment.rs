//! Exercise Bevy's actual CPU assignment via the plugin schedule.
use bevy_app::{App, TaskPoolPlugin};
use bevy_asset::{AssetApp, AssetPlugin};
use bevy_camera::{
    primitives::Frustum,
    visibility::{RenderLayers, ViewVisibility},
    Camera, CameraProjection, OrthographicProjection, PerspectiveProjection, Viewport,
};
use bevy_light::{
    cluster::{
        ClusterConfig, ClusterFarZMode, ClusterZConfig, ClusterableObjects, Clusters,
        GlobalClusterSettings,
    },
    LightPlugin, PointLight, SpotLight,
};
use bevy_math::{UVec2, UVec3, Vec3};
use bevy_transform::components::GlobalTransform;
use std::io::{self, Write};

fn main() -> io::Result<()> {
    let mut out = io::BufWriter::new(io::stdout().lock());
    let mut app = App::new();
    app.add_plugins((
        TaskPoolPlugin::default(),
        AssetPlugin::default(),
        LightPlugin,
    ));
    app.init_asset::<bevy_image::Image>();
    app.finish();
    app.cleanup();
    let id = app
        .world_mut()
        .spawn((Camera::default(), Clusters::default(), Frustum::default()))
        .id();
    let mut objects = vec![];
    for i in 0..16u32 {
        let mut e = app.world_mut().spawn_empty();
        let range = 0.65 + (i % 5) as f32 * 0.47;
        let shadow_maps_enabled = i % 3 == 0;
        if i < 8 {
            e.insert(PointLight {
                range,
                shadow_maps_enabled,
                ..Default::default()
            });
        } else {
            e.insert(SpotLight {
                range,
                shadow_maps_enabled,
                outer_angle: 0.4 + (i % 4) as f32 * 0.15,
                ..Default::default()
            });
        }
        e.insert(if i % 7 == 0 {
            ViewVisibility::HIDDEN
        } else {
            ViewVisibility::VISIBLE
        });
        if i % 5 == 0 {
            e.insert(RenderLayers::layer(1));
        }
        objects.push(e.id());
    }
    for frame in 0..128u32 {
        let mut camera = Camera::default();
        let size = UVec2::new(400 + frame * 11 % 50, 300 + frame % 13);
        camera.viewport = Some(Viewport {
            physical_size: size,
            ..Default::default()
        });
        let ortho = frame & 1 == 1;
        camera.computed.clip_from_view = if ortho {
            let mut p = OrthographicProjection::default_3d();
            p.near = 0.0;
            p.far = 30.;
            p.scale = 0.025;
            p.update(size.x as f32, size.y as f32);
            p.get_clip_from_view()
        } else {
            PerspectiveProjection {
                aspect_ratio: 1.25,
                ..Default::default()
            }
            .get_clip_from_view()
        };
        let frustum = Frustum(bevy_shape::ViewFrustum::from_clip_from_world(
            &camera.computed.clip_from_view,
        ));
        let config = ClusterConfig::XYZ {
            dimensions: UVec3::new(6, 5, 4),
            z_config: ClusterZConfig {
                first_slice_depth: 2.,
                far_z_mode: ClusterFarZMode::Constant(18.),
            },
            dynamic_resizing: false,
        };
        let settings = GlobalClusterSettings {
            supports_storage_buffers: frame % 4 < 2,
            clustered_decals_are_usable: false,
            gpu_clustering: None,
            max_uniform_buffer_clusterable_objects: 10,
            view_cluster_bindings_max_indices: 16384,
        };
        app.world_mut().insert_resource(settings);
        app.world_mut()
            .entity_mut(id)
            .insert((camera, frustum, config));
        for (i, &e) in objects.iter().enumerate() {
            let j = i as u32;
            let pos = Vec3::new(
                ((j * 11 + frame * 3) % 53) as f32 * 0.25 - 6.5,
                ((j * 17 + frame * 9) % 43) as f32 * 0.25 - 5.25,
                ((j * 3 + frame * 11) % 73) as f32 * 0.25 - 17.0,
            );
            app.world_mut()
                .entity_mut(e)
                .insert(GlobalTransform::from_translation(pos));
        }
        app.update();
        let c = app.world().get::<Clusters>(id).unwrap();
        let ClusterableObjects::Cpu(lists) = &c.clusterable_objects else {
            unreachable!()
        };
        assert_eq!(lists.len(), 120);
        out.write_all(&c.last_frame_farthest_z.unwrap().to_le_bytes())?;
        out.write_all(&(c.last_frame_total_cluster_index_count.unwrap() as u32).to_le_bytes())?;
        for list in lists {
            out.write_all(&[
                list.counts.point_lights as u8,
                list.counts.spot_lights as u8,
            ])?;
            for entity in list.iter() {
                out.write_all(&[objects.iter().position(|e| e == entity).unwrap() as u8])?;
            }
        }
    }
    out.flush()
}
