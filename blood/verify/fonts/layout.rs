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
    let sans = include_bytes!("../../../assets/fonts/FiraSans-Bold.ttf");
    assert_eq!(
        fonts
            .collection
            .register_fonts(sans.to_vec().into(), None)
            .len(),
        1
    );
    let mut cx = LayoutContext::<()>::new();
    let mut out = io::BufWriter::new(io::stdout().lock());
    for case in 0..4608 {
        let words = case >= 4352;
        let wrapping = (2048..4352).contains(&case);
        let i = if words {
            case - 4352
        } else if wrapping {
            case - 2048
        } else {
            case
        };
        let text = if words {
            [
                "office",
                "file",
                "afflict",
                "flow",
                "AVATAR",
                "translation",
                "rotation",
                "scale",
                " Anchor::TOP_RIGHT ",
                "this text wraps in the box\n(Unicode linebreaks)",
                "FontSmoothing::None",
                "And Justify::Center",
                "AV fi fl",
                "first floor",
                "The quick brown fox",
                "Way To Go",
            ][i % 16]
        } else if wrapping {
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
        let px = if words {
            [20.0, 35.0, 50.0, 23.5][i / 16 % 4]
        } else if !wrapping {
            8.0 + (i / 8) as f32 / 8.0
        } else if i < 1152 {
            20.0
        } else {
            16.0
        };
        let spacing = if wrapping || words {
            0.0
        } else {
            (i / 16 % 4) as f32 * 0.25
        };
        let width = if words {
            [None, Some(300.0), Some(140.0), Some(80.0)][i / 64]
        } else if wrapping {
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
            (if words { "Fira Sans" } else { "Fira Mono" }).into(),
        )));
        b.push_default(StyleProperty::FontSize(px));
        b.push_default(StyleProperty::LetterSpacing(spacing));
        b.push_default(StyleProperty::LineHeight(
            if words || wrapping || i & 64 == 0 {
                LineHeight::FontSizeRelative(1.2)
            } else {
                LineHeight::Absolute(38.5)
            },
        ));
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
                        out.write_all(&u16::try_from(glyph.id).unwrap().to_le_bytes())?;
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
