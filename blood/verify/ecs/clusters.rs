//! Observe the private cluster assignment system by running Bevy's LightPlugin.
use bevy_app::{App, TaskPoolPlugin};
use bevy_asset::{AssetApp, AssetPlugin};
use bevy_camera::{
    primitives::Frustum, Camera, CameraProjection, OrthographicProjection, PerspectiveProjection,
    Viewport,
};
use bevy_light::{
    cluster::{
        assign::calculate_cluster_factors, ClusterConfig, ClusterFarZMode, ClusterZConfig,
        ClusterableObjects, Clusters, GlobalClusterGpuSettings, GlobalClusterSettings,
    },
    LightPlugin,
};
use bevy_math::{UVec2, UVec3, Vec3};
use bevy_transform::components::{GlobalTransform, Transform};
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
    for i in 0..1024u32 {
        let mut camera = Camera::default();
        let size = match i % 13 {
            0 => UVec2::new(1, i * 13 + 1),
            1 => UVec2::new(i * 17 + 21, 2),
            2 => UVec2::ZERO,
            _ => UVec2::new(i * 109 % 4000 + 1, i * 43 % 2048 + 1),
        };
        camera.viewport = Some(Viewport {
            physical_size: size,
            ..Default::default()
        });
        let ortho = i & 1 == 1;
        camera.computed.clip_from_view = if ortho {
            OrthographicProjection::default_2d().get_clip_from_view()
        } else {
            PerspectiveProjection::default().get_clip_from_view()
        };
        let z = (i % 5 + 1) as f32 * 0.5;
        let transform = GlobalTransform::from(Transform::from_scale(Vec3::new(1., 1., z)));
        let z_config = ClusterZConfig {
            first_slice_depth: 2.0,
            far_z_mode: ClusterFarZMode::Constant(35.),
        };
        let config = match (i / 2) % 6 {
            0 => ClusterConfig::default(),
            1 => ClusterConfig::Single,
            2 => ClusterConfig::XYZ {
                dimensions: UVec3::new(10, 8, 6),
                z_config,
                dynamic_resizing: true,
            },
            3 => ClusterConfig::FixedZ {
                total: 256,
                z_slices: 8,
                z_config,
                dynamic_resizing: false,
            },
            4 => ClusterConfig::FixedZ {
                total: 4,
                z_slices: 7,
                z_config,
                dynamic_resizing: true,
            },
            _ => ClusterConfig::None,
        };
        let settings = GlobalClusterSettings {
            supports_storage_buffers: i % 7 == 0,
            clustered_decals_are_usable: false,
            gpu_clustering: (i % 9 == 0).then_some(GlobalClusterGpuSettings {
                initial_z_slice_list_capacity: 32,
                initial_index_list_capacity: 64,
            }),
            max_uniform_buffer_clusterable_objects: 64,
            view_cluster_bindings_max_indices: 1024,
        };
        let mut clusters = Clusters::default();
        clusters.last_frame_farthest_z = match i % 5 {
            0 => None,
            1 => Some(0.),
            2 => Some(f32::NAN),
            _ => Some(72.),
        };
        clusters.last_frame_total_cluster_index_count =
            (i % 5 != 0).then_some((i as usize % 9 + 1) * 512);
        app.world_mut().insert_resource(settings);
        app.world_mut()
            .entity_mut(id)
            .insert((camera, transform, config, clusters));
        app.update();
        let c = app.world().get::<Clusters>(id).unwrap();
        let len = match &c.clusterable_objects {
            ClusterableObjects::Cpu(v) => v.len() as u32,
            ClusterableObjects::Gpu => u32::MAX,
        };
        let factors = if c.dimensions.z != 0 {
            calculate_cluster_factors(c.near, c.far, c.dimensions.z as f32, ortho)
        } else {
            Default::default()
        };
        for word in [
            c.tile_size.x,
            c.tile_size.y,
            c.dimensions.x,
            c.dimensions.y,
            c.dimensions.z,
            c.near.to_bits(),
            c.far.to_bits(),
            len,
            factors.x.to_bits(),
            factors.y.to_bits(),
        ] {
            out.write_all(&word.to_le_bytes())?;
        }
    }
    out.flush()
}
