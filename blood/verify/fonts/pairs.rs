use parley::{
    FontContext, FontFamily, LayoutContext, LineHeight, PositionedLayoutItem, StyleProperty,
};
use std::io::{self, Write};

fn main() -> io::Result<()> {
    let mut out = io::BufWriter::new(io::stdout().lock());
    let bold = include_bytes!("../../../assets/fonts/FiraSans-Bold.ttf");
    let firava = include_bytes!("../../../crates/bevy_feathers/src/assets/fonts/Firava.ttf");
    let mona = include_bytes!("../../../assets/fonts/MonaSans-VariableFont.ttf");
    for size in [20.0, 35.0, 50.0] {
        pairs(&mut out, bold, "Fira Sans", size, 400.0, 1.0)?;
    }
    for (family, bytes) in [("Firava", &firava[..]), ("Mona Sans", &mona[..])] {
        for (weight, size) in [(400.0, 14.0), (700.0, 23.5), (900.0, 32.0)] {
            pairs(&mut out, bytes, family, size, weight, 1.0)?;
        }
    }
    for ratio in [0.75, 0.875, 1.125, 1.25] {
        pairs(&mut out, mona, "Mona Sans", 19.75, 625.0, ratio)?;
    }
    out.flush()
}

fn pairs(
    out: &mut impl Write,
    bytes: &[u8],
    family: &str,
    px: f32,
    weight: f32,
    ratio: f32,
) -> io::Result<()> {
    let mut fonts = FontContext::new();
    let families = fonts.collection.register_fonts(bytes.to_vec().into(), None);
    assert_eq!(families.len(), 1);
    let mut cx = LayoutContext::<()>::new();
    const ALPHABET: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz";
    for &a in ALPHABET {
        for &b in ALPHABET {
            let text = String::from_utf8(vec![a, b]).unwrap();
            let mut builder = cx.ranged_builder(&mut fonts, &text, 1.0, true);
            builder.push_default(StyleProperty::FontFamily(FontFamily::Source(family.into())));
            builder.push_default(StyleProperty::FontWeight(parley::FontWeight::new(weight)));
            builder.push_default(StyleProperty::FontWidth(parley::FontWidth::from_ratio(
                ratio,
            )));
            builder.push_default(StyleProperty::FontSize(px));
            builder.push_default(StyleProperty::LineHeight(LineHeight::FontSizeRelative(1.2)));
            let mut layout = builder.build(&text);
            layout.break_all_lines(None);
            let mut count = 0;
            out.write_all(&layout.full_width().to_le_bytes())?;
            for line in layout.lines() {
                for item in line.items() {
                    if let PositionedLayoutItem::GlyphRun(run) = item {
                        for g in run.positioned_glyphs() {
                            out.write_all(&g.id.to_le_bytes())?;
                            out.write_all(&g.x.to_le_bytes())?;
                            count += 1;
                        }
                    }
                }
            }
            assert!((1..=2).contains(&count));
            if count == 1 {
                out.write_all(&[0; 8])?;
            }
        }
    }
    Ok(())
}
