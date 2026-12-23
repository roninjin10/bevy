use bevy_asset::RenderAssetUsages;
use bevy_image::{
    DynamicTextureAtlasBuilder, DynamicTextureAtlasBuilderError, Image, TextureAtlasLayout,
};
use bevy_math::UVec2;
use std::io::{self, Write};
use wgpu_types::{Extent3d, TextureDimension, TextureFormat};

fn fill(size: UVec2, format: TextureFormat, pixel: &[u8]) -> Image {
    Image::new_fill(
        Extent3d {
            width: size.x,
            height: size.y,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        pixel,
        format,
        RenderAssetUsages::all(),
    )
}

fn main() -> io::Result<()> {
    let mut out = io::BufWriter::new(io::stdout().lock());
    for i in 0..64u32 {
        let large = i % 8 == 0;
        let rgba = i % 2 != 0;
        let format = if rgba {
            TextureFormat::Rgba8Unorm
        } else {
            TextureFormat::R8Uint
        };
        let size = if large {
            UVec2::new(594 + i, 539)
        } else {
            UVec2::new(31 + i, 64 + i)
        };
        let pad = i / 2 % 4;
        let mut img = fill(size, format, if rgba { &[0; 4] } else { &[0] });
        let mut layout = TextureAtlasLayout::new_empty(size);
        let mut builder = DynamicTextureAtlasBuilder::new(size, pad);
        for n in 0..64u32 {
            let w = if large && n % 9 == 0 {
                256 + n
            } else {
                (17 * i + 19 * n) % 47 + 1
            };
            let h = if large && n % 7 == 0 {
                266 - n
            } else {
                (13 * i + 29 * n) % 53 + 1
            };
            let pixel = [(n + 1) as u8, i as u8, 128, 255];
            let tile = fill(UVec2::new(w, h), format, &pixel[..if rgba { 4 } else { 1 }]);
            match builder.add_texture(&mut layout, &tile, &mut img) {
                Ok(index) => {
                    let r = layout.textures[index];
                    out.write_all(&[index as u8])?;
                    for value in [r.min.x, r.min.y, r.max.x, r.max.y] {
                        out.write_all(&value.to_le_bytes())?;
                    }
                }
                Err(DynamicTextureAtlasBuilderError::FailedToAllocateSpace) => {
                    out.write_all(&[255])?
                }
                Err(e) => panic!("{e}"),
            }
        }
        out.write_all(img.data.as_ref().unwrap())?;
    }
    out.flush()
}
