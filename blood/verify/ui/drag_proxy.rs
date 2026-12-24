//! Extract position arithmetic from DragProxyPlugin with the actual viewport and UI scale paths.
use glam::Vec2;
use std::io::{self, Write};
struct Node {
    size: Vec2,
    inverse: f32,
}
impl Node {
    fn size(&self) -> Vec2 {
        self.size
    }
    fn inverse_scale_factor(&self) -> f32 {
        self.inverse
    }
}
struct Transform {
    translation: Vec2,
}
struct Location {
    position: Vec2,
}
struct Proxy {
    offset: Vec2,
}
struct Viewport {
    min: Vec2,
}
fn main() -> io::Result<()> {
    let mut out = io::BufWriter::new(io::stdout().lock());
    for i in 0..8192u32 {
        let ui_scale = ([0.0f32, -1., 0.25, 0.75, 1., 1.5, 2., 3.][(i % 8) as usize],);
        let node = Node {
            size: Vec2::new((i * 67 % 1717) as f32 * 0.5, (i * 43 % 901) as f32),
            inverse: 1. / (1. + (i % 5) as f32 * 0.5),
        };
        let transform = Transform {
            translation: Vec2::new(
                (i * 151 % 1729) as f32 * 0.25 - 4.,
                (i * 223 % 1201) as f32 * 0.5 - 8.,
            ),
        };
        let location = Location {
            position: Vec2::new((i * 7 % 700) as f32, (i * 941 % 915) as f32),
        };
        let viewport_rect = Viewport {
            min: Vec2::new((i % 11) as f32, (i % 71) as f32),
        };
        let proxy = Proxy {
            offset: Vec2::new((i % 13) as f32 - 7., (i % 31) as f32 - 16.),
        };
        let value = include!("../../.blood/reference/drag_proxy.rs");
        for f in value.to_array() {
            out.write_all(&f.to_le_bytes())?;
        }
    }
    out.flush()
}
