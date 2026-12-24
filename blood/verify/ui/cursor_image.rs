//! Provide only the data types accessed by Bevy's cursor helpers.
//! The source extraction uses native byte conversion for bytemuck and
//! the std implementation of bevy_math::ops::round.
use std::io::{self, Write};
type Assets<T> = Vec<T>;
type TextureAtlasLayout = URect;
struct TextureAtlas(usize);
impl TextureAtlas {
    fn texture_rect(&self, layouts: &Assets<TextureAtlasLayout>) -> Option<URect> {
        layouts.get(self.0).copied()
    }
}
#[derive(Clone, Copy, PartialEq)]
struct UVec2 {
    x: u32,
    y: u32,
}
impl UVec2 {
    const ZERO: Self = Self { x: 0, y: 0 };
    fn new(x: u32, y: u32) -> Self {
        Self { x, y }
    }
    fn as_vec2(self) -> Vec2 {
        Vec2::new(self.x as f32, self.y as f32)
    }
}
#[derive(Clone, Copy)]
struct Vec2 {
    x: f32,
    y: f32,
}
impl Vec2 {
    const ZERO: Self = Self { x: 0., y: 0. };
    fn new(x: f32, y: f32) -> Self {
        Self { x, y }
    }
}
impl std::ops::AddAssign for Vec2 {
    fn add_assign(&mut self, rhs: Self) {
        self.x += rhs.x;
        self.y += rhs.y;
    }
}
#[derive(Clone, Copy, PartialEq)]
struct URect {
    min: UVec2,
    max: UVec2,
}
impl URect {
    fn as_rect(&self) -> Rect {
        Rect {
            min: self.min.as_vec2(),
            max: self.max.as_vec2(),
        }
    }
}
#[derive(Clone, Copy)]
struct Rect {
    min: Vec2,
    max: Vec2,
}
impl Rect {
    fn width(self) -> f32 {
        self.max.x - self.min.x
    }
    fn height(self) -> f32 {
        self.max.y - self.min.y
    }
}
struct Size {
    width: u32,
    height: u32,
}
struct Descriptor {
    size: Size,
    format: TextureFormat,
}
struct Image {
    texture_descriptor: Descriptor,
    data: Option<Vec<u8>>,
}
#[allow(dead_code)]
#[derive(Clone, Copy)]
enum TextureFormat {
    Rgba8Unorm,
    Rgba8UnormSrgb,
    Rgba8Snorm,
    Rgba8Uint,
    Rgba8Sint,
    Rgba32Float,
    Other,
}
include!("../../.blood/reference/cursor_image.rs");

fn main() -> io::Result<()> {
    let mut out = io::BufWriter::new(io::stdout().lock());
    let layouts = vec![
        URect {
            min: UVec2::new(0, 0),
            max: UVec2::new(4, 4),
        },
        URect {
            min: UVec2::new(4, 0),
            max: UVec2::new(8, 4),
        },
    ];
    for i in 0..4096u32 {
        let f = i % 8;
        let format = [
            TextureFormat::Rgba8Unorm,
            TextureFormat::Rgba8UnormSrgb,
            TextureFormat::Rgba8Snorm,
            TextureFormat::Rgba8Uint,
            TextureFormat::Rgba8Sint,
            TextureFormat::Rgba32Float,
            TextureFormat::Rgba32Float,
            TextureFormat::Rgba32Float,
        ][f as usize];
        let mut data = Vec::new();
        for j in 0..128u32 {
            let channel = (i * 137 + j * 83) % 351;
            if f >= 5 {
                data.extend_from_slice(&((channel as f32 - 48.) / 256.).to_ne_bytes());
            } else {
                data.push(channel as u8);
            }
        }
        let image = Image {
            texture_descriptor: Descriptor {
                size: Size {
                    width: 8,
                    height: 4,
                },
                format,
            },
            data: Some(data),
        };
        let atlas = match i / 32 % 4 {
            0 => None,
            index => Some(TextureAtlas(index as usize - 1)),
        };
        let rect = match i / 128 % 4 {
            0 => None,
            1 => Some(URect {
                min: UVec2::new(0, 0),
                max: UVec2::new(4, 4),
            }),
            2 => Some(URect {
                min: UVec2::new(1, 0),
                max: UVec2::new(4, 2),
            }),
            _ => Some(URect {
                min: UVec2::new(2, 2),
                max: UVec2::new(3, 4),
            }),
        };
        let (bounds, sub) = calculate_effective_rect(&layouts, &image, &atlas, &rect);
        let (x, y) = (i & 8 != 0, i & 16 != 0);
        let (w, h) = (bounds.width() as u32, bounds.height() as u32);
        let hotspot = ((i / 512 % w) as u16, ((i / 512 + i / 128) % h) as u16);
        let (hx, hy) = transform_hotspot(hotspot, x, y, bounds);
        let pixels = if x || y || sub {
            extract_and_transform_rgba_pixels(&image, x, y, bounds)
        } else {
            extract_rgba_pixels(&image)
        }
        .unwrap();
        out.write_all(&[w as u8, h as u8, hx as u8, hy as u8])?;
        out.write_all(&pixels)?;
    }
    out.flush()
}
