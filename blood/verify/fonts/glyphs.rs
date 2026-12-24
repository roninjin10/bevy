use std::io::{self, Write};
use swash::{
    FontRef,
    scale::{Render, ScaleContext, Scaler, Source, StrikeWith},
    zeno::{Format, Vector},
};

const SUBSET: &[u8] = include_bytes!("../../../crates/bevy_text/src/FiraMono-subset.ttf");

fn capture(out: &mut impl Write, scaler: &mut Scaler<'_>, id: u16, bin: u8) -> io::Result<()> {
    let image = Render::new(&[
        Source::ColorOutline(0),
        Source::ColorBitmap(StrikeWith::BestFit),
        Source::Outline,
    ])
    .format(Format::Alpha)
    .offset(Vector::new(bin as f32 / 4., 0.))
    .render(scaler, id)
    .unwrap();
    let p = image.placement;
    for v in [p.left, p.top, p.width as i32, p.height as i32] {
        out.write_all(&v.to_le_bytes())?;
    }
    out.write_all(&image.data)
}

fn main() -> io::Result<()> {
    let font = FontRef::from_index(SUBSET, 0).unwrap();
    let mut context = ScaleContext::new();
    let mut out = io::BufWriter::new(io::stdout().lock());
    for px in [12.0, 20.0, 32.0, 64.0] {
        let mut scaler = context.builder(font).size(px).hint(false).build();
        for ch in ' '..='~' {
            let id = font.charmap().map(ch);
            for bin in 0..4 {
                capture(&mut out, &mut scaler, id, bin)?;
            }
        }
    }
    for bytes in [
        SUBSET,
        include_bytes!("../../../assets/fonts/FiraMono-Medium.ttf"),
        include_bytes!("../../../assets/fonts/FiraSans-Bold.ttf"),
        include_bytes!("../../../assets/fonts/MonaSans-VariableFont.ttf"),
    ] {
        let font = FontRef::from_index(bytes, 0).unwrap();
        let mut scaler = context.builder(font).size(23.5).hint(false).build();
        for id in 0..font.metrics(&[]).glyph_count {
            capture(&mut out, &mut scaler, id, 1)?;
        }
    }
    for bytes in [
        &include_bytes!("../../../crates/bevy_feathers/src/assets/fonts/Firava.ttf")[..],
        &include_bytes!("../../../crates/bevy_feathers/src/assets/fonts/FiravaItalic.ttf")[..],
        &include_bytes!("../../../assets/fonts/MonaSans-VariableFont.ttf")[..],
    ] {
        let font = FontRef::from_index(bytes, 0).unwrap();
        // The scaler context retains normalized coordinates by index. Reset
        // between faces so Firava's weight cannot set Mona Sans's width.
        let mut context = ScaleContext::new();
        for (weight, size, bin) in [(400.0, 14.0, 0), (700.0, 23.5, 1), (900.0, 32.0, 3)] {
            let mut scaler = context
                .builder(font)
                .size(size)
                .hint(false)
                .variations([("wght", weight)])
                .build();
            for id in 0..font.metrics(&[]).glyph_count {
                capture(&mut out, &mut scaler, id, bin)?;
            }
        }
    }
    let font = FontRef::from_index(
        include_bytes!("../../../assets/fonts/MonaSans-VariableFont.ttf"),
        0,
    )
    .unwrap();
    for width in [75.0, 87.5, 112.5, 125.0] {
        let mut scaler = context
            .builder(font)
            .size(19.75)
            .hint(false)
            .variations([("wght", 625.0)])
            .variations([("wdth", width)])
            .build();
        for id in 0..font.metrics(&[]).glyph_count {
            capture(&mut out, &mut scaler, id, 2)?;
        }
    }
    out.flush()
}
