use bevy_color::{ColorToComponents, ColorToPacked, LinearRgba, Luminance, Srgba};
use std::io::{self, Write};

fn main() -> io::Result<()> {
    let mut out = io::stdout().lock();
    let mut rng = 0x029a1badu32;
    for i in 0..4096 {
        let mut channels = [0.; 4];
        for value in &mut channels {
            rng = rng.wrapping_mul(1664525).wrapping_add(1013904223);
            let byte = (rng >> 24) as u8;
            *value = if i < 2048 {
                byte as f32 / 255.
            } else {
                byte as f32 / 128. - 0.25
            };
            out.write_all(&value.to_le_bytes())?;
        }
        let c = Srgba::from_f32_array(channels);
        let linear = LinearRgba::from(c);
        out.write_all(&c.to_u8_array())?;
        out.write_all(&linear.as_u32().to_le_bytes())?;
        out.write_all(&c.luminance().to_le_bytes())?;
        for sample in [
            linear.to_f32_array(),
            Srgba::from(linear).to_f32_array(),
            c.lighter(0.17).to_f32_array(),
            c.darker(0.29).to_f32_array(),
        ] {
            for v in sample {
                out.write_all(&v.to_le_bytes())?;
            }
        }
    }
    Ok(())
}
