//! Every ordered pair of Bevy color spaces. The destination owns
//! the interpolation space and both colors retain nontrivial alpha.
use bevy_color::{Color, Hue, Luminance, Mix, Saturation, Srgba};
use std::io::{self, Write};

mod color_samples;
use color_samples::{components, convert};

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
