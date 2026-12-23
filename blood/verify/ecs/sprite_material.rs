use bevy_asset::Handle;
use bevy_color::{Color, ColorToComponents};
use bevy_image::{Image, TextureAtlas, TextureAtlasLayout};
use bevy_math::{vec2, Affine2, Mat3, Rect, UVec2, Vec2, Vec4};
use bevy_sprite::{
    BorderRect, SliceScaleMode, SpriteImageMode,
    SpriteScalingMode::{self, *},
    TextureSlicer,
};
use encase::{ShaderType, UniformBuffer};
use std::io::{self, Write};
include!("../../.blood/reference/sprite_material_types.rs");

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut out = io::BufWriter::new(io::stdout().lock());
    let layout = TextureAtlasLayout::from_grid(UVec2::new(51, 29), 4, 3, None, None);
    for i in 0..1536usize {
        let x = (i % 37) as f32 * 0.125;
        let mode = match i % 9 {
            0 => SpriteImageMode::Auto,
            1 => SpriteImageMode::Tiled {
                tile_x: i & 16 != 0,
                tile_y: i & 32 != 0,
                stretch_value: 0.75,
            },
            2 => SpriteImageMode::Sliced(TextureSlicer {
                border: BorderRect {
                    min_inset: vec2(2., 3.),
                    max_inset: vec2(5., 1.),
                },
                sides_scale_mode: SliceScaleMode::Tile { stretch_value: 0.5 },
                center_scale_mode: if i & 64 != 0 {
                    SliceScaleMode::Tile {
                        stretch_value: 0.75,
                    }
                } else {
                    SliceScaleMode::Stretch
                },
                max_corner_scale: 1.25,
            }),
            n => SpriteImageMode::Scale(
                [FillStart, FillCenter, FillEnd, FitStart, FitCenter, FitEnd][n - 3],
            ),
        };
        let m = SpriteMeshMaterial {
            image: Handle::default(),
            texture_atlas: None,
            color: Color::linear_rgba(x, 0.25, 0.5, 0.75),
            flip_x: i & 1 != 0,
            flip_y: i & 2 != 0,
            custom_size: (i % 13 != 0).then_some(vec2(23. + x, 17. + (i % 41) as f32)),
            rect: (i & 4 != 0).then_some(Rect::new(3., 1., 35., 20.)),
            image_mode: mode,
            alpha_mode: match i / 9 % 3 {
                0 => AlphaMode2d::Opaque,
                1 => AlphaMode2d::Mask(0.375),
                _ => AlphaMode2d::Blend,
            },
            anchor: vec2(if i & 128 != 0 { 0.5 } else { -0.5 }, 0.25),
            texture_atlas_layout: (i & 8 != 0).then(|| layout.clone()),
            texture_atlas_index: i % 17,
        };
        let mut block = UniformBuffer::new(Vec::new());
        block.write(&m.uniform(layout.size.as_vec2()))?;
        out.write_all(&block.into_inner())?;
    }
    out.flush()?;
    Ok(())
}
