use bevy_asset::{Assets, Handle};
use bevy_camera::{ImageRenderTarget, ManualTextureViewHandle, RenderTarget};
use bevy_ecs::prelude::Entity;
use bevy_image::{Image, TRANSPARENT_IMAGE_HANDLE};
use bevy_math::UVec2;
use bevy_window::WindowRef;
use std::{
    collections::HashSet,
    io::{self, Write},
};

fn main() -> io::Result<()> {
    let mut out = io::BufWriter::new(io::stdout().lock());
    let mut assets = Assets::<Image>::default();
    let handles = [
        Handle::default(),
        TRANSPARENT_IMAGE_HANDLE,
        assets.add(Image::default()),
        assets.add(Image::transparent()),
    ];
    let scales = [
        f32::NAN,
        f32::from_bits(0xffc10000),
        -0.,
        0.,
        1.,
        2.,
        -1.,
        f32::INFINITY,
    ];
    let mut seen = HashSet::new();
    let mut targets = Vec::new();
    for i in 0..64u32 {
        let target = match i {
            0..=7 => RenderTarget::Window(WindowRef::Primary),
            8..=15 => RenderTarget::Window(WindowRef::Entity(Entity::from_raw_u32(i % 4).unwrap())),
            16..=47 => RenderTarget::Image(ImageRenderTarget {
                handle: handles[(i as usize - 16) / 8].clone(),
                scale_factor: scales[i as usize % 8],
            }),
            48..=55 => RenderTarget::TextureView(ManualTextureViewHandle(i % 6)),
            _ => RenderTarget::None {
                size: UVec2::new(i % 3, i % 5),
            },
        };
        let primary = if i % 3 == 0 {
            None
        } else {
            Entity::from_raw_u32(i % 4)
        };
        let resolved = target.normalize(primary);
        let fresh = seen.insert(resolved.clone());
        out.write_all(&[
            target.as_image().is_some() as u8,
            resolved.is_some() as u8,
            fresh as u8,
        ])?;
        targets.push(resolved);
    }
    for a in &targets {
        for b in &targets {
            out.write_all(&[(a < b) as u8, (a == b) as u8])?;
        }
    }
    out.flush()
}
