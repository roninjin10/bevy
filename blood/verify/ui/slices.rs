//! Compile Bevy's texture slice calculation and data types directly.
use glam::{Vec2, vec2};
use std::io::{self, Write};
pub struct SpriteScalingMode;
include!("../../.blood/reference/slices.rs");

fn main() -> io::Result<()> {
    let mut out = io::BufWriter::new(io::stdout().lock());
    for i in 0usize..4096 {
        let image = vec2(20. + (i % 31) as f32, 13. + (i % 19) as f32);
        let size = vec2(0.5 + (i % 211) as f32, 0.75 + (i % 137) as f32);
        let scale = 0.125 * (1 + i / 5 % 12) as f32;
        let mode = if i % 2 == 0 {
            SpriteImageMode::Tiled {
                tile_x: i / 2 % 2 == 0,
                tile_y: i / 4 % 2 == 0,
                stretch_value: scale,
            }
        } else {
            SpriteImageMode::Sliced(TextureSlicer {
                border: BorderRect {
                    min_inset: vec2((i % 6) as f32, 2.25),
                    max_inset: vec2(3.5, (i % 9) as f32),
                },
                max_corner_scale: 0.25 * (1 + i / 13 % 10) as f32,
                center_scale_mode: if i / 2 % 2 == 0 {
                    SliceScaleMode::Stretch
                } else {
                    SliceScaleMode::Tile {
                        stretch_value: scale,
                    }
                },
                sides_scale_mode: if i / 4 % 2 == 0 {
                    SliceScaleMode::Stretch
                } else {
                    SliceScaleMode::Tile {
                        stretch_value: scale * 0.5,
                    }
                },
            })
        };
        for row in compute_texture_slices(image, size, &mode) {
            for value in row {
                out.write_all(&value.to_le_bytes())?;
            }
        }
    }
    out.flush()
}
