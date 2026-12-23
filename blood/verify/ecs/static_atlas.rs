use bevy_asset::{AssetId, RenderAssetUsages};
use bevy_image::{Image, TextureAtlasBuilder, TextureAtlasBuilderError, TRANSPARENT_IMAGE_HANDLE};
use bevy_math::UVec2;
use std::io::{self, Write};
use wgpu_types::{Extent3d, TextureDimension, TextureFormat::*};

fn main() -> io::Result<()> {
    let mut out = io::BufWriter::new(io::stdout().lock());
    let ids = [AssetId::<Image>::default(), TRANSPARENT_IMAGE_HANDLE.id()];
    for i in 0..1024u32 {
        let mut b = TextureAtlasBuilder::default();
        let dst = [Rgba8UnormSrgb, R8Unorm, Rg8Unorm, Bgra8Unorm][(i % 4) as usize];
        b.initial_size(UVec2::new(4 + i % 9, 3 + i % 7))
            .max_size(UVec2::new(16 + i % 29, 16 + i % 31))
            .format(dst)
            .auto_format_conversion(i % 11 != 0)
            .padding(UVec2::new(i / 4 % 4, i / 16 % 4));
        let mut inputs = Vec::new();
        for j in 0..i % 19 {
            let width = if i % 5 == 0 {
                4
            } else {
                1 + (7 * i + 17 * j) % 11
            };
            let height = if i % 5 == 0 {
                4
            } else {
                1 + (3 * i + 11 * j) % 9
            };
            let format = if i % 3 == 0 {
                dst
            } else {
                [R8Unorm, Rg8Unorm, Rgba8UnormSrgb, Bgra8Unorm, R8Uint][(j % 5) as usize]
            };
            let channels = match format {
                R8Unorm | R8Uint => 1,
                Rg8Unorm => 2,
                _ => 4,
            };
            let bytes = (0..width * height * channels)
                .map(|k| (i * 17 + j * 7 + k * 31) as u8)
                .collect();
            let mut img = Image::new(
                Extent3d {
                    width,
                    height,
                    depth_or_array_layers: 1,
                },
                TextureDimension::D2,
                bytes,
                format,
                RenderAssetUsages::all(),
            );
            if i % 47 == 0 && j == 0 {
                img.data = None;
            }
            inputs.push(img);
        }
        for (idx, img) in inputs.iter().enumerate() {
            b.add_texture(ids.get(idx % 3).copied(), img);
        }
        match b.build() {
            Ok((layout, sources, atlas)) => {
                out.write_all(&[
                    0,
                    layout.size.x as u8,
                    layout.size.y as u8,
                    layout.len() as u8,
                ])?;
                for id in ids {
                    out.write_all(&[sources.texture_index(id).unwrap_or(255) as u8])?;
                }
                for r in layout.textures {
                    out.write_all(&[r.min.x as u8, r.min.y as u8, r.max.x as u8, r.max.y as u8])?;
                }
                out.write_all(atlas.data.as_ref().unwrap())?;
            }
            Err(TextureAtlasBuilderError::NotEnoughSpace) => out.write_all(&[1])?,
            Err(TextureAtlasBuilderError::WrongFormat) => out.write_all(&[2])?,
            Err(TextureAtlasBuilderError::UninitializedSourceTexture) => out.write_all(&[3])?,
            Err(e) => panic!("{e}"),
        }
    }
    out.flush()
}
