use bevy_asset::Handle;
use bevy_color::{Color, ColorToComponents, LinearRgba};
use bevy_image::Image;
use bevy_math::{Affine2, Mat3, Vec2, Vec4};
use encase::{ShaderType, UniformBuffer};
use std::io::{self, Write};
include!("../../.blood/reference/color_material_types.rs");

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut out = io::BufWriter::new(io::stdout().lock());
    for i in 0..1024u32 {
        let x = i as f32 / 64.0;
        let a = if i % 8 == 0 {
            1.0
        } else {
            (i % 128) as f32 / 128.0
        };
        let mut material = ColorMaterial::from(Color::linear_rgba(x, 0.25, 0.5, a));
        match i % 4 {
            1 => material.alpha_mode = AlphaMode2d::Mask(x),
            2 => material.alpha_mode = AlphaMode2d::Blend,
            3 => material.alpha_mode = AlphaMode2d::Opaque,
            _ => {}
        }
        if i & 16 != 0 {
            material.texture = Some(Handle::default());
        }
        material.uv_transform =
            Affine2::from_cols(Vec2::new(x, -1.), Vec2::new(2., x), Vec2::new(a, -x));
        let mut block = UniformBuffer::new(Vec::new());
        block.write(&material.uniform())?;
        out.write_all(&block.into_inner())?;
    }
    out.flush()?;
    Ok(())
}
