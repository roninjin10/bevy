use bevy_asset::RenderAssetUsages;
use bevy_image::Image;
use std::io::{self, Write};
use wgpu_types::{Extent3d, TextureAspect::*, TextureDataOrder, TextureDimension};

mod texture_formats;

fn main() -> io::Result<()> {
    let mut out = io::BufWriter::new(io::stdout().lock());
    for format in texture_formats::formats() {
        let (x, y) = format.block_dimensions();
        out.write_all(&[x as u8, y as u8])?;
        for aspect in [
            None,
            Some(All),
            Some(StencilOnly),
            Some(DepthOnly),
            Some(Plane0),
            Some(Plane1),
            Some(Plane2),
        ] {
            out.write_all(&[format.block_copy_size(aspect).unwrap_or_default() as u8])?;
        }
        let Some(block_bytes) = format.block_copy_size(None) else {
            continue;
        };
        for dimension in [
            TextureDimension::D1,
            TextureDimension::D2,
            TextureDimension::D3,
        ] {
            let size = Extent3d {
                width: 37,
                height: if dimension == TextureDimension::D1 {
                    1
                } else {
                    23
                },
                depth_or_array_layers: match dimension {
                    TextureDimension::D1 => 1,
                    TextureDimension::D2 => 3,
                    TextureDimension::D3 => 9,
                },
            };
            let mut image =
                Image::new_uninit(size, dimension, format, RenderAssetUsages::default());
            image.texture_descriptor.mip_level_count = 6;
            for order in [TextureDataOrder::LayerMajor, TextureDataOrder::MipMajor] {
                image.data_order = order;
                include!("../../.blood/reference/texture_writes.rs");
            }
        }
    }
    out.flush()
}
