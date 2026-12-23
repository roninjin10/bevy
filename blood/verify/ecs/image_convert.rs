use bevy_asset::RenderAssetUsages;
use bevy_image::{Image, TextureFormatPixelInfo};
use image::{DynamicImage::*, ImageBuffer};
use std::io::{self, Write};
use wgpu_types::{Extent3d, TextureDimension, TextureFormat::*};

fn bytes(i: usize, len: usize) -> Vec<u8> {
    (0..len)
        .map(|j| (i * 71 + j * 37 + i * j * 5) as u8)
        .collect()
}

fn main() -> io::Result<()> {
    let mut out = io::BufWriter::new(io::stdout().lock());
    let usage = RenderAssetUsages::MAIN_WORLD;
    for i in 0..128 {
        let width = (i % 5 + 1) as u32;
        let height = (i % 3 + 1) as u32;
        let count = (width * height) as usize;
        for src in [
            R8Unorm,
            Rg8Unorm,
            Rgba8UnormSrgb,
            Bgra8Unorm,
            Bgra8UnormSrgb,
            Rgba16Float,
            Rgba32Float,
            Rgba8Unorm,
            R16Unorm,
            R8Uint,
        ] {
            let data = bytes(i, count * src.pixel_size().unwrap());
            let image = Image::new(
                Extent3d {
                    width,
                    height,
                    depth_or_array_layers: 1,
                },
                TextureDimension::D2,
                data,
                src,
                usage,
            );
            for dst in [R8Unorm, Rg8Unorm, Rgba8UnormSrgb, Rgba8Unorm, Rgba32Float] {
                if let Some(value) = image.convert(dst) {
                    assert_eq!(value.asset_usage, usage);
                    assert_eq!(value.texture_descriptor.format, dst);
                    out.write_all(&[1])?;
                    out.write_all(value.data.as_ref().unwrap())?;
                } else {
                    out.write_all(&[0])?;
                }
            }
            if let Ok(value) = image.try_into_dynamic() {
                let kind = match value {
                    ImageLuma8(_) => 1,
                    ImageLumaA8(_) => 2,
                    ImageRgba8(_) => 4,
                    ImageRgba32F(_) => 16,
                    _ => unreachable!(),
                };
                out.write_all(&[kind])?;
                out.write_all(value.as_bytes())?;
            } else {
                out.write_all(&[0])?;
            }
        }
        for (kind, stride) in [1, 2, 3, 4, 2, 4, 6, 8, 12, 16].into_iter().enumerate() {
            let data = bytes(i, count * stride);
            let wide = || {
                data.chunks_exact(2)
                    .map(|n| u16::from_le_bytes(n.try_into().unwrap()))
                    .collect::<Vec<_>>()
            };
            let float = || {
                data.chunks_exact(4)
                    .map(|n| f32::from_le_bytes(n.try_into().unwrap()))
                    .collect::<Vec<_>>()
            };
            macro_rules! img {
                ($variant:ident,$samples:expr) => {
                    $variant(ImageBuffer::from_raw(width, height, $samples).unwrap())
                };
            }
            let dynamic = match kind {
                0 => img!(ImageLuma8, data),
                1 => img!(ImageLumaA8, data),
                2 => img!(ImageRgb8, data),
                3 => img!(ImageRgba8, data),
                4 => img!(ImageLuma16, wide()),
                5 => img!(ImageLumaA16, wide()),
                6 => img!(ImageRgb16, wide()),
                7 => img!(ImageRgba16, wide()),
                8 => img!(ImageRgb32F, float()),
                _ => img!(ImageRgba32F, float()),
            };
            for srgb in [false, true] {
                let result = Image::from_dynamic(dynamic.clone(), srgb, usage);
                out.write_all(&[match result.texture_descriptor.format {
                    Rgba8Unorm => 1,
                    Rgba8UnormSrgb => 2,
                    Rgba16Unorm => 3,
                    Rgba32Float => 4,
                    _ => unreachable!(),
                }])?;
                out.write_all(result.data.as_ref().unwrap())?;
            }
        }
    }
    let layered = Image::new(
        Extent3d {
            width: 1,
            height: 1,
            depth_or_array_layers: 2,
        },
        TextureDimension::D2,
        vec![3, 2, 1, 0, 7, 6, 5, 4],
        Bgra8Unorm,
        usage,
    );
    out.write_all(layered.try_into_dynamic().unwrap().as_bytes())?;
    let half = Image::new(
        Extent3d {
            width: 128,
            height: 128,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        (0..=u16::MAX).flat_map(u16::to_le_bytes).collect(),
        Rgba16Float,
        usage,
    );
    out.write_all(half.try_into_dynamic().unwrap().as_bytes())?;
    for b in [0, 128, 255] {
        let pixels = (0..=u16::MAX)
            .flat_map(|v| [v as u8, (v >> 8) as u8, b, 255])
            .collect();
        let plane = Image::new(
            Extent3d {
                width: 256,
                height: 256,
                depth_or_array_layers: 1,
            },
            TextureDimension::D2,
            pixels,
            Rgba8UnormSrgb,
            usage,
        );
        out.write_all(plane.convert(R8Unorm).unwrap().data.as_ref().unwrap())?;
    }
    out.flush()
}
