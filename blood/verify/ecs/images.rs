use bevy_asset::RenderAssetUsages;
use bevy_color::{Color, ColorToComponents};
use bevy_image::{CompressedImageFormats, Image, TextureFormatPixelInfo, TextureSrgbViewFormats};
use bevy_math::UVec3;
use std::io::{self, Write};
use wgpu_types::{
    AstcBlock, AstcChannel, Extent3d, TextureDimension,
    TextureFormat::{self, *},
    TextureUsages,
};

fn formats() -> Vec<TextureFormat> {
    let mut formats = vec![
        R8Unorm,
        R8Snorm,
        R8Uint,
        R8Sint,
        R16Uint,
        R16Sint,
        R16Unorm,
        R16Snorm,
        R16Float,
        Rg8Unorm,
        Rg8Snorm,
        Rg8Uint,
        Rg8Sint,
        R32Uint,
        R32Sint,
        R32Float,
        Rg16Uint,
        Rg16Sint,
        Rg16Unorm,
        Rg16Snorm,
        Rg16Float,
        Rgba8Unorm,
        Rgba8UnormSrgb,
        Rgba8Snorm,
        Rgba8Uint,
        Rgba8Sint,
        Bgra8Unorm,
        Bgra8UnormSrgb,
        Rgb9e5Ufloat,
        Rgb10a2Uint,
        Rgb10a2Unorm,
        Rg11b10Ufloat,
        R64Uint,
        Rg32Uint,
        Rg32Sint,
        Rg32Float,
        Rgba16Uint,
        Rgba16Sint,
        Rgba16Unorm,
        Rgba16Snorm,
        Rgba16Float,
        Rgba32Uint,
        Rgba32Sint,
        Rgba32Float,
        Stencil8,
        Depth16Unorm,
        Depth24Plus,
        Depth24PlusStencil8,
        Depth32Float,
        Depth32FloatStencil8,
        NV12,
        P010,
        Bc1RgbaUnorm,
        Bc1RgbaUnormSrgb,
        Bc2RgbaUnorm,
        Bc2RgbaUnormSrgb,
        Bc3RgbaUnorm,
        Bc3RgbaUnormSrgb,
        Bc4RUnorm,
        Bc4RSnorm,
        Bc5RgUnorm,
        Bc5RgSnorm,
        Bc6hRgbUfloat,
        Bc6hRgbFloat,
        Bc7RgbaUnorm,
        Bc7RgbaUnormSrgb,
        Etc2Rgb8Unorm,
        Etc2Rgb8UnormSrgb,
        Etc2Rgb8A1Unorm,
        Etc2Rgb8A1UnormSrgb,
        Etc2Rgba8Unorm,
        Etc2Rgba8UnormSrgb,
        EacR11Unorm,
        EacR11Snorm,
        EacRg11Unorm,
        EacRg11Snorm,
    ];
    for block in [
        AstcBlock::B4x4,
        AstcBlock::B5x4,
        AstcBlock::B5x5,
        AstcBlock::B6x5,
        AstcBlock::B6x6,
        AstcBlock::B8x5,
        AstcBlock::B8x6,
        AstcBlock::B8x8,
        AstcBlock::B10x5,
        AstcBlock::B10x6,
        AstcBlock::B10x8,
        AstcBlock::B10x10,
        AstcBlock::B12x10,
        AstcBlock::B12x12,
    ] {
        for channel in [AstcChannel::Unorm, AstcChannel::UnormSrgb, AstcChannel::Hdr] {
            formats.push(Astc { block, channel });
        }
    }
    formats
}

fn main() -> io::Result<()> {
    let mut out = io::BufWriter::new(io::stdout().lock());
    let formats = formats();
    for &format in &formats {
        let compressed = Image::new_uninit(
            Extent3d::default(),
            TextureDimension::D2,
            format,
            RenderAssetUsages::default(),
        )
        .is_compressed();
        let stride = if format.block_copy_size(None).is_some() {
            format.pixel_size().unwrap_or(0)
        } else {
            0
        };
        let srgb = format
            .srgb_view_formats()
            .first()
            .map_or(255, |v| formats.iter().position(|f| f == v).unwrap() as u8);
        out.write_all(&[stride as u8, compressed as u8, srgb])?;
        for aspect in [
            wgpu_types::TextureAspect::All,
            wgpu_types::TextureAspect::StencilOnly,
            wgpu_types::TextureAspect::DepthOnly,
            wgpu_types::TextureAspect::Plane0,
            wgpu_types::TextureAspect::Plane1,
            wgpu_types::TextureAspect::Plane2,
        ] {
            out.write_all(&[format.components_with_aspect(aspect)])?;
        }
        for bits in 0..16 {
            out.write_all(&[
                CompressedImageFormats::from_bits_retain(bits).supports(format) as u8,
            ])?;
        }
    }
    let raw: Vec<_> = formats
        .into_iter()
        .filter(|f| f.block_copy_size(None).is_some() && f.block_dimensions() == (1, 1))
        .collect();
    for i in 0..2048u32 {
        let format = raw[(i as usize * 17) % raw.len()];
        let stride = format.pixel_size().unwrap();
        let rows = i % 3 + 1;
        let columns = (i / 3) % 3 + 2;
        let size = Extent3d {
            width: columns * (i % 4 + 1),
            height: rows * ((i / 4) % 3 + 1),
            depth_or_array_layers: 1,
        };
        let pixel = (0..stride * 2)
            .map(|j| (j as u32 * 13 + i) as u8)
            .collect::<Vec<_>>();
        let mut src = Image::new_fill(
            size,
            TextureDimension::D2,
            &pixel,
            format,
            RenderAssetUsages::default(),
        );
        let point = UVec3::new(i % size.width, (i / 7) % size.height, 0);
        src.pixel_bytes_mut(point).unwrap().fill((i >> 3) as u8);
        let mut img = src
            .create_stacked_array_from_2d_grid(rows, columns)
            .unwrap();
        let mut extent = img.texture_descriptor.size;
        extent.width = 1 + (i / 9) % 5;
        extent.height = 1 + (i / 11) % 4;
        extent.depth_or_array_layers = 1 + (i / 13) % 6;
        match i % 4 {
            0 => img.resize(extent),
            1 => img.resize_in_place(extent),
            2 => img.clear(&pixel[..stride]),
            _ => {}
        }
        let extent = img.texture_descriptor.size;
        let last = UVec3::new(
            extent.width - 1,
            extent.height - 1,
            extent.depth_or_array_layers - 1,
        );
        let offset = img.pixel_data_offset(last).unwrap();
        out.write_all(&[
            extent.width as u8,
            extent.height as u8,
            extent.depth_or_array_layers as u8,
        ])?;
        out.write_all(&(offset as u32).to_le_bytes())?;
        out.write_all(img.data.as_ref().unwrap())?;
        let target = Image::new_target_texture(1, 2, format, Some(format.add_srgb_suffix()));
        out.write_all(&[
            target.copy_on_resize as u8,
            target
                .texture_descriptor
                .usage
                .contains(TextureUsages::COPY_SRC) as u8,
            target.texture_descriptor.view_formats.len() as u8,
        ])?;
    }
    for format in raw {
        let mut target = Image::new_target_texture(1, 1, format, None);
        for i in 0..256u32 {
            let [r, g, b, a] = [
                i as f32 / 255.,
                (i as f32 - 12.) / 192.,
                ((i * 107) % 256) as f32 / 255.,
                (255 - i) as f32 / 255.,
            ];
            let color = if i & 1 == 0 {
                Color::linear_rgba(r, g, b, a)
            } else {
                Color::srgba(r, g, b, a)
            };
            let wrote = target.set_color_at(0, 0, color).is_ok();
            let read = target.get_color_at(0, 0);
            out.write_all(&[wrote as u8, read.is_ok() as u8])?;
            out.write_all(target.data.as_ref().unwrap())?;
            if let Ok(value) = read {
                let channels = match value {
                    Color::LinearRgba(c) => {
                        out.write_all(&[0])?;
                        c.to_f32_array()
                    }
                    Color::Srgba(c) => {
                        out.write_all(&[1])?;
                        c.to_f32_array()
                    }
                    _ => unreachable!(),
                };
                for x in channels {
                    out.write_all(&x.to_le_bytes())?;
                }
            }
        }
    }
    out.flush()
}
