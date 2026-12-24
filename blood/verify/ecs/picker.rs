//! Replay edits and source changes through the pinned Feathers state methods.
use bevy_color::{Color, ColorToComponents, Hsla, Hsva, Hwba, Srgba};
use std::io::{self, Write};
include!("../../.blood/reference/picker_types.rs");

fn main() -> io::Result<()> {
    use ColorChannel::*;
    let mut out = io::BufWriter::new(io::stdout().lock());
    let mut seed = 0xb00c52b9u32;
    let mut s = ColorInputState {
        source: SourceColorSpace::Rgb,
        rgb: Srgba::WHITE,
        hsl: Hsla::default(),
    };
    for i in 0..8192u32 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let [r, g, b, a] = seed.to_le_bytes();
        let c = Srgba::rgba_u8(r, g, b, a);
        let hue = c.red * 360.;
        let op = a % 14;
        if op == 2 {
            s.change_source(SourceColorSpace::Rgb);
        }
        if (3..=8).contains(&op) {
            s.change_source(SourceColorSpace::Hsl);
        }
        let channel = match s.source {
            SourceColorSpace::Rgb => [Red, Green, Blue, Alpha][(r % 4) as usize],
            SourceColorSpace::Hsl => [HslHue, HslSaturation, HslLightness, Alpha][(r % 4) as usize],
        };
        let value = if matches!(channel, HslHue) {
            c.blue * 360.
        } else {
            c.blue
        };
        match op {
            0 => s.change_source(SourceColorSpace::Rgb),
            1 => s.change_source(SourceColorSpace::Hsl),
            2 => s.rgb = c,
            3 => s.set_hsl_from_color(Color::Srgba(Srgba::new(c.red, c.red, c.red, c.alpha))),
            4 => s.set_hsl_from_color(Color::Srgba(if i % 2 == 0 {
                Srgba::BLACK
            } else {
                Srgba::WHITE
            })),
            5 => s.set_hsl_from_color(Color::Hsla(Hsla::new(hue, c.green, c.blue, c.alpha))),
            6 => s.set_hsl_from_color(Color::Hwba(Hwba::new(hue, 1., 0., c.alpha))),
            7 => s.set_hsl_from_color(Color::Hsva(Hsva::new(hue, c.green, 0., c.alpha))),
            8 => s.set_hsl_from_color(Color::Srgba(c)),
            _ => {
                s.set_channel(channel, value);
            }
        }
        let native = match channel {
            Red => s.rgb.red,
            Green => s.rgb.green,
            Blue => s.rgb.blue,
            HslHue => s.hsl.hue,
            HslSaturation => s.hsl.saturation,
            HslLightness => s.hsl.lightness,
            Alpha => s.to_alpha(),
            _ => unreachable!(),
        };
        out.write_all(&[op, r, g, b, a, s.source as u8])?;
        for x in s
            .rgb
            .to_f32_array()
            .into_iter()
            .chain(s.hsl.to_f32_array())
            .chain([s.to_alpha(), display(channel, native)])
        {
            out.write_all(&x.to_le_bytes())?;
        }
        assert_eq!(s.to_color().alpha(), s.to_alpha());
    }
    Ok(())
}
