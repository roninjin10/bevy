//! Compile the pinned settings, normalization and region insertion code.
//! Provide the math facade, field types and log macro outside Bevy's ECS.
use glam::{Vec2, Vec4, vec2};
use std::io::{self, Write};

mod bevy_math {
    pub mod ops {
        pub fn exp(x: f32) -> f32 {
            x.exp()
        }
        pub fn cos(x: f32) -> f32 {
            x.cos()
        }
        pub fn sin(x: f32) -> f32 {
            x.sin()
        }
    }
}
macro_rules! warn {
    ($msg:literal) => {};
}
#[derive(Clone, Copy)]
pub struct Rect {
    min: Vec2,
    max: Vec2,
}
#[derive(Clone, Copy)]
pub struct ResolvedBorderRadius {
    top_left: Vec2,
    top_right: Vec2,
    bottom_left: Vec2,
    bottom_right: Vec2,
}
impl ResolvedBorderRadius {
    const ZERO: Self = Self {
        top_left: Vec2::ZERO,
        top_right: Vec2::ZERO,
        bottom_left: Vec2::ZERO,
        bottom_right: Vec2::ZERO,
    };
}
include!("../../.blood/reference/blur.rs");
fn main() -> io::Result<()> {
    let mut out = io::BufWriter::new(io::stdout().lock());
    for i in 0u32..4096 {
        let a = (i % 71) as f32 - 9.0;
        let b = (i % 67) as f32 / 16.0 - 0.5;
        let settings = match i % 4 {
            0 => BlurSetting::BoxBlur {
                kernel_radius: i / 4,
                scale: b,
            },
            1 => BlurSetting::Gaussian {
                circle_of_confusion: a,
                sigma_multiplier: b,
            },
            2 => BlurSetting::DualKawase {
                mip_count: i / 4,
                offset: a,
            },
            _ => BlurSetting::Bokeh { radius: i / 4 % 80 },
        };
        let mut c = BlurRegionCamera::<1>::with_settings(settings);
        let rect = Rect {
            min: vec2(a, b),
            max: vec2(a + 83.0, b + 47.0),
        };
        let radii = ResolvedBorderRadius {
            top_left: vec2(b, a),
            top_right: rect.max,
            bottom_left: rect.min,
            bottom_right: vec2(5.25, 4.5),
        };
        if i % 5 != 0 {
            c.rounded_blur(rect, radii);
        }
        if i % 3 == 0 {
            c.blur(rect);
        }
        if i % 7 == 0 {
            c.clear();
        }
        let r = &c.regions[0];
        for value in c.settings.shader_params().to_array() {
            out.write_all(&value.to_le_bytes())?;
        }
        out.write_all(&c.current_regions_count.to_le_bytes())?;
        out.write_all(&[0; 12])?;
        for value in [r.min_x, r.max_x, r.min_y, r.max_y]
            .into_iter()
            .chain(r.border_radii_x.to_array())
            .chain(r.border_radii_y.to_array())
        {
            out.write_all(&value.to_le_bytes())?;
        }
    }
    Ok(())
}
