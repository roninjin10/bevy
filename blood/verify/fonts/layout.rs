use parley::style::{OverflowWrap, TextWrapMode, WordBreak};
use parley::{Alignment, AlignmentOptions};
use parley::{
    FontContext, FontFamily, LayoutContext, LineHeight, PositionedLayoutItem, StyleProperty,
};
use std::io::{self, Write};

fn main() -> io::Result<()> {
    let mut fonts = FontContext::new();
    let bytes = include_bytes!("../../../crates/bevy_text/src/FiraMono-subset.ttf");
    let families = fonts.collection.register_fonts(bytes.to_vec().into(), None);
    assert_eq!(families.len(), 1);
    let mut cx = LayoutContext::<()>::new();
    let mut out = io::BufWriter::new(io::stdout().lock());
    for case in 0..4352 {
        let wrapping = case >= 2048;
        let i = if wrapping { case - 2048 } else { case };
        let text = if wrapping {
            [
                "abc def",
                "A B C D",
                "Hello world!",
                "one two\nx",
                "12 34 5",
                "abc  de",
                "abcde",
                "a b longword c",
            ][i % 8]
        } else {
            [
                "a",
                "A B\n\nA\n",
                "Hello world!",
                "a\nb",
                "A ",
                "a\n",
                "",
                "1234\nx\nyz",
            ][i % 8]
        };
        let px = if !wrapping {
            8.0 + (i / 8) as f32 / 8.0
        } else if i < 1152 {
            20.0
        } else {
            16.0
        };
        let spacing = if wrapping {
            0.0
        } else {
            (i / 16 % 4) as f32 * 0.25
        };
        let width = if wrapping {
            [None, Some(0.), Some(31.), Some(60.), Some(84.), Some(102.5)][i / 192 % 6]
        } else {
            None
        };
        let align = if wrapping {
            [
                Alignment::Left,
                Alignment::Center,
                Alignment::Right,
                Alignment::Start,
                Alignment::End,
                Alignment::Justify,
            ][i / 32 % 6]
        } else {
            Alignment::Left
        };
        let mut b = cx.ranged_builder(&mut fonts, text, 1.0, true);
        b.push_default(StyleProperty::FontFamily(FontFamily::Source(
            "Fira Mono".into(),
        )));
        b.push_default(StyleProperty::FontSize(px));
        b.push_default(StyleProperty::LetterSpacing(spacing));
        b.push_default(StyleProperty::LineHeight(if wrapping || i & 64 == 0 {
            LineHeight::FontSizeRelative(1.2)
        } else {
            LineHeight::Absolute(38.5)
        }));
        b.push_default(match if wrapping { i / 8 % 4 } else { 0 } {
            0 => StyleProperty::WordBreak(WordBreak::Normal),
            1 => StyleProperty::WordBreak(WordBreak::BreakAll),
            2 => StyleProperty::OverflowWrap(OverflowWrap::Anywhere),
            _ => StyleProperty::TextWrapMode(TextWrapMode::NoWrap),
        });
        let mut layout = b.build(text);
        layout.set_alignment(align, AlignmentOptions::default());
        layout.break_all_lines(width);
        for v in [layout.full_width().ceil(), layout.height().ceil()] {
            out.write_all(&v.to_le_bytes())?;
        }
        for (index, line) in layout.lines().enumerate() {
            for item in line.items() {
                if let PositionedLayoutItem::GlyphRun(g) = item {
                    let m = g.run().font_metrics();
                    let glyphs: Vec<_> = g.positioned_glyphs().collect();
                    out.write_all(&[index as u8, glyphs.len() as u8])?;
                    for v in [
                        g.offset(),
                        line.metrics().block_min_coord,
                        g.offset() + g.advance(),
                        line.metrics().block_max_coord,
                        g.baseline() - m.strikethrough_offset,
                        m.strikethrough_size,
                        g.baseline() - m.underline_offset,
                        m.underline_size,
                    ] {
                        out.write_all(&v.to_le_bytes())?;
                    }
                    for glyph in glyphs {
                        out.write_all(&[glyph.id as u8])?;
                        out.write_all(&glyph.x.to_le_bytes())?;
                        out.write_all(&glyph.y.to_le_bytes())?;
                    }
                }
            }
        }
        out.write_all(&[255])?;
    }
    out.flush()
}
