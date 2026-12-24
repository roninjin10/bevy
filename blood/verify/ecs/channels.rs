//! Run the channel methods and interpolation decision extracted from Feathers.
use bevy_color::{Color, Hsla, Okhsla, Srgba};
use std::io::{self, Write};
mod color_samples;
use color_samples::{components, convert};

pub struct SliderRange(f32, f32);
impl SliderRange {
    fn new(start: f32, end: f32) -> Self {
        Self(start, end)
    }
}

enum InterpolationColorSpace {
    Oklaba,
    OklchaLong,
    Srgba,
    LinearRgba,
    Hsla,
    Okhsla,
}

include!("../../.blood/reference/channel_types.rs");

fn main() -> io::Result<()> {
    use ColorChannel::*;
    let mut out = io::stdout().lock();
    let mut seed = 0x716432efu32;
    for _ in 0..32 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let [r, g, b, a] = seed.to_le_bytes();
        let color = Color::from(Srgba::rgba_u8(r, g, b, a));
        for src in 0..13 {
            let base = convert(color, src);
            for channel in [
                Red,
                Green,
                Blue,
                HslHue,
                HslSaturation,
                HslLightness,
                Alpha,
                OkhslHue,
                OkhslSaturation,
                OkhslLightness,
            ] {
                let SliderRange(start, end) = channel.range();
                out.write_all(&[src, interpolation(channel, base) as u8])?;
                out.write_all(&start.to_le_bytes())?;
                out.write_all(&end.to_le_bytes())?;
                let (left, middle, right) = channel.gradient_ends(base);
                for sample in [base, left, middle, right] {
                    let space = match sample {
                        Color::Srgba(_) => 0,
                        Color::LinearRgba(_) => 1,
                        Color::Hsla(_) => 2,
                        Color::Hsva(_) => 3,
                        Color::Hwba(_) => 4,
                        Color::Laba(_) => 5,
                        Color::Lcha(_) => 6,
                        Color::Oklaba(_) => 7,
                        Color::Oklcha(_) => 8,
                        Color::Xyza(_) => 9,
                        Color::Okhsla(_) => 10,
                        Color::Okhsva(_) => 11,
                        Color::Okhwba(_) => 12,
                    };
                    out.write_all(&[space])?;
                    for v in components(sample) {
                        out.write_all(&v.to_le_bytes())?;
                    }
                }
            }
        }
    }
    Ok(())
}
