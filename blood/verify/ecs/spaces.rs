use bevy_color::{
    ColorToComponents, Hsla, Hsva, Hwba, Laba, Lcha, LinearRgba, Oklaba, Oklcha, Srgba, Xyza,
};
use std::io::{self, Write};

fn main() -> io::Result<()> {
    let mut out = io::stdout().lock();
    let mut rng = 0x589b1234u32;
    for i in 0..2048u32 {
        rng = rng.wrapping_mul(1664525).wrapping_add(1013904223);
        let bytes = match i {
            0 => [0; 4],
            1 => [255; 4],
            2..=257 => [(i - 2) as u8; 4],
            _ => rng.to_le_bytes(),
        };
        out.write_all(&bytes)?;
        let [r, g, b, a] = bytes;
        let c = Srgba::rgba_u8(r, g, b, a);
        let hsl = Hsla::from(c);
        let hsv = Hsva::from(c);
        let hwb = Hwba::from(c);
        let palette = Hsla::sequential_dispersed(i);
        for sample in [
            hwb.to_f32_array(),
            hsv.to_f32_array(),
            hsl.to_f32_array(),
            palette.to_f32_array(),
            hsl.mix(&palette, 0.375).to_f32_array(),
            Srgba::from(hsl).to_f32_array(),
            Srgba::from(Hwba::new(
                i as f32 - 1024.,
                hwb.whiteness,
                hwb.blackness,
                hwb.alpha,
            ))
            .to_f32_array(),
            Xyza::from(c).to_f32_array(),
            Laba::from(c).to_f32_array(),
            Oklaba::from(c).to_f32_array(),
            Lcha::from(c).to_f32_array(),
            Oklcha::from(c).to_f32_array(),
            LinearRgba::from(Lcha::from(c)).to_f32_array(),
            LinearRgba::from(Oklcha::from(c)).to_f32_array(),
            LinearRgba::from(c).to_f32_array(),
        ] {
            for value in sample {
                out.write_all(&value.to_le_bytes())?;
            }
        }
    }
    Ok(())
}
