use parley::{
    Affinity, Cursor, FontContext, FontFamily, LayoutContext, LineHeight, Selection, StyleProperty,
};
use std::io::{self, Write};

fn main() -> io::Result<()> {
    let mut fonts = FontContext::new();
    let bytes = include_bytes!("../../../assets/fonts/FiraSans-Bold.ttf");
    assert_eq!(
        fonts
            .collection
            .register_fonts(bytes.to_vec().into(), None)
            .len(),
        1
    );
    let mut cx = LayoutContext::<()>::new();
    let mut out = io::BufWriter::new(io::stdout().lock());
    for text in [
        "",
        "a",
        "Hello",
        "a b c",
        "one\ntwo\n",
        "\n\n",
        "fi",
        "flattr",
        "AéB",
        "AV",
        "a\n\nb",
        "abc defgh",
    ] {
        for size in [16., 20., 23.5] {
            for width in [None, Some(32.), Some(48.)] {
                let mut b = cx.ranged_builder(&mut fonts, text, 1., true);
                b.push_default(StyleProperty::FontFamily(FontFamily::Source(
                    "Fira Sans".into(),
                )));
                b.push_default(StyleProperty::FontSize(size));
                b.push_default(StyleProperty::LineHeight(LineHeight::FontSizeRelative(1.2)));
                let mut layout = b.build(text);
                layout.break_all_lines(width);
                for affinity in [Affinity::Downstream, Affinity::Upstream] {
                    for i in 0..=text.len() {
                        let focus = Cursor::from_byte_index(&layout, i, affinity);
                        let rect = focus.geometry(&layout, 1.25);
                        out.write_all(&[focus.index() as u8])?;
                        for v in [rect.x0, rect.y0, rect.x1, rect.y1] {
                            out.write_all(&(v as f32).to_le_bytes())?;
                        }
                        for j in 0..=text.len() {
                            let anchor = Cursor::from_byte_index(&layout, j, affinity);
                            let rectangles = Selection::new(anchor, focus).geometry(&layout);
                            out.write_all(&[rectangles.len() as u8])?;
                            for (r, _) in rectangles {
                                for v in [r.x0, r.y0, r.x1, r.y1] {
                                    out.write_all(&(v as f32).to_le_bytes())?;
                                }
                            }
                        }
                    }
                }
                for y in [-5., 0., 10., 22., 32., 45., 66., 150.] {
                    for x in [-5., 0., 4., 8., 14., 24., 32., 120.] {
                        let hit = Cursor::from_point(&layout, x, y);
                        out.write_all(&[
                            hit.index() as u8,
                            (hit.affinity() == Affinity::Upstream) as u8,
                        ])?;
                    }
                }
            }
        }
    }
    out.flush()
}
