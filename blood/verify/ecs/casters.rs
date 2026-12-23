//! Capture the output of both visibility systems, including sort order.
use bevy_camera::{
    primitives::Aabb,
    visibility::{
        CascadesVisibleEntities, CubemapVisibleEntities, InheritedVisibility, NoCpuCulling,
        NoFrustumCulling, RenderLayers, ViewVisibility, VisibleEntities, VisibleMeshEntities,
    },
    Camera, OrthographicProjection, Projection,
};
use bevy_ecs::prelude::*;
use bevy_light::{
    cascade::build_directional_light_cascades, check_dir_light_mesh_visibility,
    check_point_light_mesh_visibility, cluster::ClusterVisibilityClass,
    update_directional_light_frusta, update_point_light_frusta, update_spot_light_frusta,
    DirectionalLight, DirectionalLightShadowMap, NotShadowCaster, PointLight, SpotLight,
};
use bevy_math::Vec3;
use bevy_mesh::Mesh3d;
use bevy_transform::components::GlobalTransform;
use std::{
    any::TypeId,
    io::{self, Write},
};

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
    let mut visible = VisibleEntities::default();
    for id in [point, spot, sun, point] {
        visible.push(id, TypeId::of::<ClusterVisibilityClass>());
    }
    let camera = world
        .spawn((
            Camera::default(),
            Projection::Orthographic(OrthographicProjection::default_3d()),
            visible,
        ))
        .id();
    let mut schedule = Schedule::default();
    schedule.add_systems(
        (
            build_directional_light_cascades,
            update_directional_light_frusta,
            update_point_light_frusta,
            update_spot_light_frusta,
            check_dir_light_mesh_visibility,
            check_point_light_mesh_visibility,
        )
            .chain(),
    );
    let mut meshes = Vec::new();
    for i in 0..192u32 {
        let mut e = world.spawn((
            Mesh3d::default(),
            if i % 17 == 0 {
                InheritedVisibility::HIDDEN
            } else {
                InheritedVisibility::VISIBLE
            },
            ViewVisibility::HIDDEN,
        ));
        if i % 11 != 0 {
            e.insert(Aabb::from_min_max(Vec3::splat(-0.375), Vec3::splat(0.375)));
        }
        if i % 13 == 0 {
            e.insert(NoFrustumCulling);
        }
        if i % 19 == 0 {
            e.insert(NoCpuCulling);
        }
        if i % 23 == 0 {
            e.insert(NotShadowCaster);
        }
        if i % 7 == 0 {
            e.insert(RenderLayers::layer(1));
        }
        meshes.push(e.id());
    }
    for frame in 0..64u32 {
        for (index, &id) in meshes.iter().enumerate() {
            let i = index as u32;
            let v = Vec3::new(
                ((i * 13 + frame * 7) % 53) as f32 * 0.25 - 6.5,
                ((i * 3 + frame) % 43) as f32 * 0.25 - 5.25,
                ((i * 17 + frame * 3) % 173) as f32 * 0.25 - 24.0,
            );
            world
                .entity_mut(id)
                .insert((GlobalTransform::from_translation(v), ViewVisibility::HIDDEN));
        }
        schedule.run(&mut world);
        let mut record = |list: &VisibleMeshEntities| -> io::Result<()> {
            out.write_all(&[list.entities.len() as u8])?;
            for id in &list.entities {
                out.write_all(&[meshes.iter().position(|e| e == id).unwrap() as u8])?;
            }
            Ok(())
        };
        for face in world.get::<CubemapVisibleEntities>(point).unwrap().iter() {
            record(face)?;
        }
        record(world.get::<VisibleMeshEntities>(spot).unwrap())?;
        let lists = &world.get::<CascadesVisibleEntities>(sun).unwrap().entities[&camera];
        assert_eq!(lists.len(), 4);
        for level in lists {
            record(level)?;
        }
        for &id in &meshes {
            out.write_all(&[world.get::<ViewVisibility>(id).unwrap().get() as u8])?;
        }
    }
    out.flush()
}
