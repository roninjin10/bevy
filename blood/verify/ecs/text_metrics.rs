use bevy_math::Vec2;
use std::{
    io::{self, Write},
    sync::Arc,
};

include!("../../.blood/reference/text_types.rs");

// The source RemSize derives Deref. Its derive macro is omitted by extraction.
impl std::ops::Deref for RemSize {
    type Target = f32;
    fn deref(&self) -> &f32 {
        &self.0
    }
}

fn main() -> io::Result<()> {
    let mut out = io::BufWriter::new(io::stdout().lock());
    for i in 0..65536u32 {
        let bits = i.wrapping_mul(2654435769);
        let view = Vec2::new(
            (bits & 4095) as f32 * 0.25,
            ((bits >> 12) & 4095) as f32 * 0.25,
        );
        let rem = (bits >> 24) as f32 / 8.;
        let value = (i % 117) as f32 / 7. - 4.;
        let factor = (i % 19) as f32 / 5. - 1.;
        let unit = match i % 8 {
            0 => FontSize::Px(value),
            1 => FontSize::Vw(value),
            2 => FontSize::Vh(value),
            3 => FontSize::VMin(value),
            4 => FontSize::VMax(value),
            5 => FontSize::Rem(value),
            6 => FontSize::calc(move |ctx| ctx.rem(value) + ctx.vmin(1.25) - ctx.vmax(0.5)),
            _ => FontSize::default(),
        };
        let base = unit.eval(view, RemSize(rem));
        let scaled = EmSize::from_font_size(&(unit * factor), view, RemSize(rem)).0;
        let spacing = if bits & 256 == 0 {
            LetterSpacing::Px(value)
        } else {
            LetterSpacing::Rem(value)
        };
        for field in [base, scaled, spacing.eval(RemSize(rem))] {
            out.write_all(&field.to_le_bytes())?;
        }
        out.write_all(&FontWeight(i as u16).clamp().0.to_le_bytes())?;
        let position = Vec2::new(
            (i as f32 - 32768.) / 32.,
            ((bits % 4096) as f32 - 2048.) / 16.,
        );
        let smoothing = if bits & 8192 == 0 {
            FontSmoothing::None
        } else {
            FontSmoothing::AntiAliased
        };
        let (key, origin) = GlyphCacheKey::new(i as u16, position, smoothing);
        out.write_all(&[key.subpixel_bin])?;
        for v in [origin.x, origin.y, key.subpixel_offset()] {
            out.write_all(&v.to_le_bytes())?;
        }
    }
    out.flush()
}
