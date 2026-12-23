use parley::{
    FontContext, FontFamily, LayoutContext, LineHeight, PositionedLayoutItem, StyleProperty,
};
use std::io::{self, Write};

fn main() -> io::Result<()> {
    let mut fonts = FontContext::new();
    let bytes = include_bytes!("../../../assets/fonts/FiraSans-Bold.ttf");
    let families = fonts.collection.register_fonts(bytes.to_vec().into(), None);
    assert_eq!(families.len(), 1);
    let mut cx = LayoutContext::<()>::new();
    let mut out = io::BufWriter::new(io::stdout().lock());
    const ALPHABET: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz";
    for px in [20.0, 35.0, 50.0] {
        for &a in ALPHABET {
            for &b in ALPHABET {
                let text = String::from_utf8(vec![a, b]).unwrap();
                let mut builder = cx.ranged_builder(&mut fonts, &text, 1.0, true);
                builder.push_default(StyleProperty::FontFamily(FontFamily::Source(
                    "Fira Sans".into(),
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
    }
    out.flush()
}
