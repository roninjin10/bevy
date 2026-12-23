use parley::{
    Affinity, FontContext, FontFamily, LayoutContext, LineHeight, PlainEditor, StyleProperty,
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
        "fi",
        "AéB",
        "a b c",
        "abc defgh",
        "one\ntwo\n",
        "\n\n",
        "a\n\nb",
        "We fix it.\nOK",
        "foo  bar",
        "42.5%",
    ] {
        for width in [None, Some(32.), Some(48.)] {
            for start in 0..=text.chars().count() {
                for ops in [
                    &[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10][..],
                    &[11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21],
                    &[22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 32],
                    &[33, 34, 35, 36, 37, 38, 39, 40, 41, 42, 43],
                    &[44, 45, 46, 47, 48, 49, 50, 51, 52, 53, 54],
                    &[55, 56, 57, 58, 59, 60, 61, 62, 63, 64, 65],
                    &[66, 67, 68, 69, 70, 71, 72, 73, 74, 75, 76],
                ] {
                    let mut editor = PlainEditor::new(20.);
                    editor.set_width(width);
                    editor.set_quantize(true);
                    editor
                        .edit_styles()
                        .insert(StyleProperty::FontFamily(FontFamily::Source(
                            "Fira Sans".into(),
                        )));
                    editor
                        .edit_styles()
                        .insert(StyleProperty::LineHeight(LineHeight::FontSizeRelative(1.2)));
                    editor.set_text(text);
                    let mut d = editor.driver(&mut fonts, &mut cx);
                    d.refresh_layout();
                    d.move_to_text_start();
                    for _ in 0..start {
                        d.move_right();
                    }
                    for op in ops {
                        match op {
                            0 => d.move_left(),
                            1 => d.select_right(),
                            2 => d.insert_or_replace_selection("é"),
                            3 => d.backdelete(),
                            4 => d.delete(),
                            5 => d.select_to_text_end(),
                            6 => d.move_left(),
                            7 => d.select_to_text_start(),
                            8 => d.move_right(),
                            9 => d.select_all(),
                            10 => d.insert_or_replace_selection("fi"),
                            11 => d.select_left(),
                            12 => d.set_compose("ab", None),
                            13 => d.set_compose("éé", Some((4, 0))),
                            14 => d.clear_compose(),
                            15 => d.set_compose("e", Some((1, 1))),
                            16 => {
                                d.clear_compose();
                                d.insert_or_replace_selection("é");
                            }
                            17 => d.select_right(),
                            18 => d.collapse_selection(),
                            19 => d.insert_or_replace_selection("\n"),
                            20 => d.select_left(),
                            21 => d.backdelete(),
                            22 => d.move_to_line_end(),
                            23 => d.select_to_line_start(),
                            24 => d.move_to_hard_line_end(),
                            25 => d.select_to_hard_line_start(),
                            26 => d.move_down(),
                            27 => d.select_down(),
                            28 => d.move_up(),
                            29 => d.select_up(),
                            30 => d.move_to_point(12., 25.),
                            31 => d.extend_selection_to_point(4., 45.),
                            32 => d.select_to_hard_line_end(),
                            33 => d.move_right(),
                            34 => d.move_down(),
                            35 => d.move_down(),
                            36 => d.move_up(),
                            37 => d.select_to_line_end(),
                            38 => d.move_left(),
                            39 => d.move_to_line_start(),
                            40 => d.select_to_line_end(),
                            41 => d.move_to_hard_line_start(),
                            42 => d.select_to_hard_line_end(),
                            43 => d.delete(),
                            44 => d.move_word_left(),
                            45 => d.select_word_right(),
                            46 => d.move_word_right(),
                            47 => d.select_word_left(),
                            48 => d.delete_word(),
                            49 => d.move_to_text_end(),
                            50 => d.backdelete_word(),
                            51 => d.move_to_text_start(),
                            52 => d.delete_word(),
                            53 => d.move_to_text_end(),
                            54 => d.backdelete_word(),
                            55 => d.delete_word(),
                            56 => d.backdelete_word(),
                            57 => d.select_word_at_point(8., 5.),
                            58 => d.extend_selection_to_point(49., 5.),
                            59 => d.shift_click_extension(0., 5.),
                            60 => d.select_word_at_point(20., 25.),
                            61 => d.extend_selection_to_point(1., 5.),
                            62 => d.select_line_at_point(15., 25.),
                            63 => d.extend_selection_to_point(0., 5.),
                            64 => d.select_hard_line_at_point(14., 25.),
                            65 => d.shift_click_extension(9., 5.),
                            66 => d.backdelete_word(),
                            67 => d.move_word_right(),
                            68 => d.select_word_right(),
                            69 => d.select_word_right(),
                            70 => d.select_word_left(),
                            71 => d.collapse_selection(),
                            72 => d.move_word_left(),
                            73 => d.select_word_right(),
                            74 => d.backdelete_word(),
                            75 => d.delete_word(),
                            76 => d.move_word_right(),
                            _ => unreachable!(),
                        }
                        let raw = d.editor.raw_text();
                        let sel = d.editor.raw_selection();
                        let range = d.editor.raw_compose().clone().unwrap_or(255..255);
                        out.write_all(&[
                            raw.len() as u8,
                            sel.anchor().index() as u8,
                            sel.focus().index() as u8,
                            (sel.anchor().affinity() == Affinity::Upstream) as u8,
                            (sel.focus().affinity() == Affinity::Upstream) as u8,
                            range.start as u8,
                            range.end as u8,
                        ])?;
                        out.write_all(raw.as_bytes())?;
                    }
                }
            }
        }
    }
    out.flush()
}
