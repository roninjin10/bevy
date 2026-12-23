//! Capture the built-in scattering models and image-to-curve system.
use bevy_asset::{AssetEvent, Assets, Handle};
use bevy_ecs::{message::Messages, prelude::*};
use bevy_image::Image;
use bevy_light::atmosphere::{
    extract_chromatic_phase_textures, Aerosol, Atmosphere, ScatteringMedium,
};
use bevy_math::Vec3;
use bevy_transform::components::GlobalTransform;
use std::io::{self, Write};
use wgpu_types::{Extent3d, TextureDimension, TextureFormat};

fn main() -> io::Result<()> {
    let mut out = io::BufWriter::new(io::stdout().lock());
    let mut world = World::new();
    let mut images = Assets::<Image>::default();
    let mut media = Assets::<ScatteringMedium>::default();
    let pixels: Vec<u8> = (0..17u32)
        .flat_map(|i| {
            [
                i as f32 * 0.125,
                2. - i as f32 * 0.0625,
                0.125,
                i as f32 / 16.,
            ]
        })
        .flat_map(f32::to_le_bytes)
        .collect();
    let texture = images.add(Image::new(
        Extent3d {
            width: 17,
            height: 1,
            depth_or_array_layers: 1,
        },
        TextureDimension::D1,
        pixels,
        TextureFormat::Rgba32Float,
        Default::default(),
    ));
    let mut emit = |value: f32| out.write_all(&value.to_le_bytes());
    for (index, aerosol) in [
        Aerosol::default(),
        Aerosol::CONTINENTAL_CLEAN,
        Aerosol::CONTINENTAL_AVERAGE,
        Aerosol::URBAN,
        Aerosol::DESERT,
        Aerosol::MARITIME_CLEAN,
    ]
    .into_iter()
    .enumerate()
    {
        for density in [0.25, 1., 2.] {
            let m = ScatteringMedium::earth_with_aerosol(128, 256, aerosol)
                .with_density_multiplier(density);
            assert_eq!(m.terms.len(), 3);
            for term in &m.terms {
                for value in term
                    .absorption
                    .to_array()
                    .into_iter()
                    .chain(term.scattering.to_array())
                {
                    emit(value)?;
                }
                for i in 0..=256u32 {
                    let p = i as f32 / 256.;
                    emit(term.falloff.sample(p))?;
                    emit(term.phase.sample(2. * p - 1.).unwrap().red)?;
                }
            }
        }
        if index == 0 {
            let earth = world.spawn(Atmosphere::earth(Handle::default())).id();
            assert_eq!(
                world.get::<GlobalTransform>(earth).unwrap().translation(),
                Vec3::new(0., -6360000., 0.)
            );
        }
    }
    let mars = media.add(ScatteringMedium::mars(128, 256, texture.clone()));
    let entity = world
        .spawn((
            Atmosphere::mars(mars.clone()),
            GlobalTransform::from_translation(Vec3::X),
        ))
        .id();
    assert_eq!(
        world.get::<GlobalTransform>(entity).unwrap().translation(),
        Vec3::X
    );
    assert!(media.get(&mars).unwrap().terms[1]
        .phase
        .sample(0.)
        .is_none());
    world.insert_resource(images);
    world.insert_resource(media);
    world.init_resource::<Messages<AssetEvent<Image>>>();
    world.write_message(AssetEvent::LoadedWithDependencies { id: texture.id() });
    let mut schedule = Schedule::default();
    schedule.add_systems(extract_chromatic_phase_textures);
    schedule.run(&mut world);
    let m = world
        .resource::<Assets<ScatteringMedium>>()
        .get(&mars)
        .unwrap();
    for term in &m.terms {
        for value in term
            .absorption
            .to_array()
            .into_iter()
            .chain(term.scattering.to_array())
        {
            emit(value)?;
        }
        for i in 0..=256u32 {
            let p = i as f32 / 256.;
            emit(term.falloff.sample(p))?;
            let c = term.phase.sample(2. * p - 1.).unwrap();
            for v in [c.red, c.green, c.blue, c.alpha] {
                emit(v)?;
            }
        }
    }
    out.flush()
}
