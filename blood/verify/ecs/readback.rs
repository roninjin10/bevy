use bevy_asset::RenderAssetUsages;
use bevy_color::{ColorToPacked, LinearRgba, Srgba};
use bevy_image::{Image, TextureFormatPixelInfo};
use image::DynamicImage;
use std::io::{self, Write};
use wgpu_types::{self as wgpu, Extent3d, TexelCopyBufferLayout, TextureDimension, TextureFormat};
mod texture_formats;
include!("../../.blood/reference/readback.rs");

fn main() -> io::Result<()> {
    let mut out = io::BufWriter::new(io::stdout().lock());
    for format in texture_formats::formats() {
        for width in [1, 63, 64, 65, 256, 257] {
            for height in [1, 23] {
                for depth_or_array_layers in [1, 3] {
                    let e = Extent3d {
                        width,
                        height,
                        depth_or_array_layers,
                    };
                    // For these inputs TextureFormatPixelInfo::pixel_size unwraps
                    // an absent copy size. There is no upstream stride to compare.
                    if (height > 1 || depth_or_array_layers > 1)
                        && format.block_dimensions() == (1, 1)
                        && format.block_copy_size(None).is_none()
                    {
                        continue;
                    }
                    let layout = layout_data(e, format);
                    for n in [
                        layout.offset as u32,
                        layout.bytes_per_row.unwrap_or(u32::MAX),
                        layout.rows_per_image.unwrap_or(u32::MAX),
                    ] {
                        out.write_all(&n.to_le_bytes())?;
                    }
                }
            }
        }
    }
    for i in 0..512u32 {
        let p = [i as u8, (i * 17) as u8, (i * 31) as u8, (i * 67) as u8];
        let f = [
            i as f32 / 256.0 - 0.5,
            p[0] as f32 / 256.0,
            p[1] as f32 / 128.0,
            0.,
        ];
        for (format, data) in [
            (TextureFormat::Bgra8UnormSrgb, p.to_vec()),
            (TextureFormat::Rgba8UnormSrgb, p.to_vec()),
            (TextureFormat::Rg8Unorm, p[..2].to_vec()),
            (
                TextureFormat::Rgba32Float,
                f.into_iter().flat_map(f32::to_le_bytes).collect(),
            ),
        ] {
            let image = Image::new(
                Extent3d::default(),
                TextureDimension::D2,
                data,
                format,
                RenderAssetUsages::MAIN_WORLD,
            );
            out.write_all(encode(image.try_into_dynamic().unwrap()).as_bytes())?;
        }
    }
    out.flush()
}
