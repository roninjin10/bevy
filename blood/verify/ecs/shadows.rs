//! Exercise the actual shadow update systems without GPU initialization.
use bevy_camera::{
    primitives::{CascadesFrusta, CubemapFrusta, Frustum},
    visibility::ViewVisibility,
    Camera, OrthographicProjection, PerspectiveProjection, Projection,
};
use bevy_ecs::prelude::*;
use bevy_light::{
    cascade::build_directional_light_cascades, update_directional_light_frusta,
    update_point_light_frusta, update_spot_light_frusta, CascadeShadowConfigBuilder, Cascades,
    DirectionalLight, DirectionalLightShadowMap, PointLight, SpotLight,
};
use bevy_math::{Quat, Vec3};
use bevy_transform::components::{GlobalTransform, Transform};
use std::io::{self, Write};

fn floats(out: &mut impl Write, values: impl IntoIterator<Item = f32>) -> io::Result<()> {
    for v in values {
        out.write_all(&v.to_le_bytes())?;
    }
    Ok(())
}
fn planes(out: &mut impl Write, frustum: &Frustum) -> io::Result<()> {
    for half in &frustum.0.half_spaces {
        floats(out, half.normal_d().to_array())?;
    }
    Ok(())
}
fn main() -> io::Result<()> {
    let mut out = io::BufWriter::new(io::stdout().lock());
    let mut world = World::new();
    world.init_resource::<DirectionalLightShadowMap>();
    let point = world
        .spawn((
            PointLight {
                shadow_maps_enabled: true,
                ..Default::default()
            },
            ViewVisibility::VISIBLE,
        ))
        .id();
    let spot = world
        .spawn((
            SpotLight {
                shadow_maps_enabled: true,
                ..Default::default()
            },
            ViewVisibility::VISIBLE,
        ))
        .id();
    let sun = world
        .spawn((
            DirectionalLight {
                shadow_maps_enabled: true,
                ..Default::default()
            },
            ViewVisibility::VISIBLE,
        ))
        .id();
    let camera = world.spawn((Camera::default(), Projection::default())).id();
    let mut schedule = Schedule::default();
    schedule.add_systems((
        update_point_light_frusta,
        update_spot_light_frusta,
        (
            build_directional_light_cascades,
            update_directional_light_frusta,
        )
            .chain(),
    ));
    for i in 0..256u32 {
        let t = i as f32;
        let translation = Vec3::new((t - 128.0) * 0.125, 2.0 - t * 0.03125, t * 0.375);
        let rotation = Quat::from_rotation_y(t * 0.089) * Quat::from_rotation_x(t * 0.053);
        let light = GlobalTransform::from(Transform {
            translation,
            rotation,
            scale: Vec3::new(1.0, 1.25, 1.5),
        });
        world.entity_mut(point).insert(light);
        world.entity_mut(spot).insert(light);
        for axis in light.to_matrix().to_cols_array_2d() {
            floats(&mut out, axis)?;
        }
        let settings = CascadeShadowConfigBuilder {
            num_cascades: (i % 4 + 1) as usize,
            minimum_distance: 0.25,
            maximum_distance: 64.0,
            first_cascade_far_bound: 8.0,
            overlap_proportion: 0.125,
        };
        world.entity_mut(sun).insert((light, settings.build()));
        floats(&mut out, light.rotation().to_array())?;
        let proj = if i % 3 == 0 {
            Projection::Orthographic(OrthographicProjection::default_3d())
        } else {
            Projection::Perspective(PerspectiveProjection {
                fov: std::f32::consts::FRAC_PI_2,
                aspect_ratio: 1.5,
                ..Default::default()
            })
        };
        world
            .entity_mut(camera)
            .insert((GlobalTransform::from_translation(translation), proj));
        schedule.run(&mut world);
        planes(&mut out, world.get::<Frustum>(spot).unwrap())?;
        for face in &world.get::<CubemapFrusta>(point).unwrap().frusta {
            planes(&mut out, face)?;
        }
        let frusta = &world.get::<CascadesFrusta>(sun).unwrap().frusta[&camera];
        let cascades = &world.get::<Cascades>(sun).unwrap().cascades[&camera];
        assert_eq!(frusta.len(), cascades.len());
        for (cascade, frustum) in cascades.iter().zip(frusta) {
            planes(&mut out, frustum)?;
            floats(&mut out, [cascade.texel_size])?;
            for mat in [
                cascade.world_from_cascade,
                cascade.clip_from_cascade,
                cascade.clip_from_world,
            ] {
                floats(&mut out, mat.to_cols_array())?;
            }
        }
    }
    out.flush()
}
