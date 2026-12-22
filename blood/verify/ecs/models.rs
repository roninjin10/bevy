//! Every ordered pair of Bevy color spaces. The destination owns
//! the interpolation space and both colors retain nontrivial alpha.
use bevy_color::{Color, ColorToComponents, Hue, Luminance, Mix, Saturation, Srgba};
use std::io::{self, Write};

fn convert(c: Color, space: u8) -> Color {
    match space {
        0 => Color::Srgba(c.into()),
        1 => Color::LinearRgba(c.into()),
        2 => Color::Hsla(c.into()),
        3 => Color::Hsva(c.into()),
        4 => Color::Hwba(c.into()),
        5 => Color::Laba(c.into()),
        6 => Color::Lcha(c.into()),
        7 => Color::Oklaba(c.into()),
        8 => Color::Oklcha(c.into()),
        9 => Color::Xyza(c.into()),
        10 => Color::Okhsla(c.into()),
        11 => Color::Okhsva(c.into()),
        12 => Color::Okhwba(c.into()),
        _ => unreachable!(),
    }
}

fn components(c: Color) -> [f32; 4] {
    match c {
        Color::Srgba(x) => x.to_f32_array(),
        Color::LinearRgba(x) => x.to_f32_array(),
        Color::Hsla(x) => x.to_f32_array(),
        Color::Hsva(x) => x.to_f32_array(),
        Color::Hwba(x) => x.to_f32_array(),
        Color::Laba(x) => x.to_f32_array(),
        Color::Lcha(x) => x.to_f32_array(),
        Color::Oklaba(x) => x.to_f32_array(),
        Color::Oklcha(x) => x.to_f32_array(),
        Color::Xyza(x) => x.to_f32_array(),
        Color::Okhsla(x) => x.to_f32_array(),
        Color::Okhsva(x) => x.to_f32_array(),
        Color::Okhwba(x) => x.to_f32_array(),
    }
}

fn main() -> io::Result<()> {
    let mut out = io::stdout().lock();
    let mut seed = 0x716432efu32;
    for _ in 0..8 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let [r, g, b, a] = seed.to_le_bytes();
        let left = Color::from(Srgba::rgba_u8(r, g, b, a));
        let right = Color::from(Srgba::rgba_u8(b, r, g, 255 - a));
        for src in 0..13 {
            let source = convert(left, src);
            for dst in 0..13 {
                out.write_all(&[r, g, b, a, src, dst])?;
                let target = convert(right, dst);
                for sample in [
                    convert(source, dst),
                    target.mix(&source, 0.37),
                    source.with_hue(219.0),
                    source.with_saturation(0.46),
                    source.with_luminance(0.43),
                    source.lighter(0.03),
                    source.darker(0.08),
                    source.rotate_hue(-37.0),
                ] {
                    for v in components(sample) {
                        out.write_all(&v.to_le_bytes())?;
                    }
                }
            }
        }
    }
    Ok(())
}
