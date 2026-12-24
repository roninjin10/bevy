//! Generate compact token and syntax tree traces using the pinned Bevy parser.
use bevy_bsn::{
    lex::{LexError, Token},
    parse_stream::{ParseError, ParseStream},
    span::Span,
    types::*,
};
use std::io::{self, Write};

fn count(out: &mut Vec<u8>, n: usize) {
    out.extend(u16::try_from(n).unwrap().to_le_bytes());
}

fn text(out: &mut Vec<u8>, s: &str) {
    count(out, s.len());
    out.extend(s.as_bytes());
}

fn token(out: &mut Vec<u8>, value: Token) {
    use Token::*;
    match value {
        Bool(v) => out.extend([1, u8::from(v)]),
        Ident(s) => {
            out.push(2);
            text(out, &s);
        }
        StringLit(s) => {
            out.push(3);
            text(out, &s);
        }
        Int(v) => {
            out.push(4);
            out.extend(v.to_le_bytes());
        }
        Float(v) => {
            out.push(5);
            out.extend(v.to_le_bytes());
        }
        other => text(out, &format!("{other:?}")),
    }
}

fn path(out: &mut Vec<u8>, p: &Path) {
    out.push(p.leading_colon as u8);
    text(out, &p.to_type_path());
}

fn typed(out: &mut Vec<u8>, t: &BsnType) {
    path(out, &t.path);
    assert!(t.variant.is_none());
    match &t.fields {
        BsnFields::Unit => out.push(0),
        BsnFields::NamedFields(fields) => {
            out.push(1);
            count(out, fields.len());
            for f in fields {
                text(out, &f.name);
                value(out, &f.value);
            }
        }
        BsnFields::UnnamedFields(fields) => {
            out.push(2);
            count(out, fields.len());
            for f in fields {
                value(out, f);
            }
        }
    }
}

fn value(out: &mut Vec<u8>, v: &BsnValue) {
    match v {
        BsnValue::Bool(b) => token(out, Token::Bool(*b)),
        BsnValue::String(s) => token(out, Token::StringLit(s.clone())),
        BsnValue::Int(n) => token(out, Token::Int(*n)),
        BsnValue::Float(n) => token(out, Token::Float(*n)),
        BsnValue::Type(t) => {
            out.push(6);
            typed(out, t);
        }
    }
}

fn scene(out: &mut Vec<u8>, b: &Bsn) {
    count(out, b.entries.len());
    for e in &b.entries {
        match e {
            BsnEntry::Name(name) => {
                out.push(1);
                text(out, &name.0);
            }
            BsnEntry::CachedScene(BsnScene::Asset(a)) => {
                out.push(2);
                text(out, &a.0);
            }
            BsnEntry::FromTemplatePatch(t) => {
                out.push(3);
                typed(out, t);
            }
            BsnEntry::RelatedSceneList {
                relationship_target_path,
                scene_list,
            } => {
                out.push(4);
                path(out, relationship_target_path);
                count(out, scene_list.0.0.len());
                for nested in &scene_list.0.0 {
                    scene(out, nested);
                }
            }
        }
    }
}

fn trace(s: &str) -> Vec<u8> {
    let mut out = Vec::new();
    for item in Span::from(s) {
        match item {
            Ok(item) => {
                out.push(1);
                count(&mut out, item.span.offset);
                count(&mut out, item.span.line as usize);
                text(&mut out, item.span.fragment);
                token(&mut out, item.token);
            }
            Err(LexError::UnexpectedChar(c)) => {
                out.push(2);
                out.extend((c as u32).to_le_bytes());
                break;
            }
        }
    }
    out.push(0);
    let mut input = ParseStream::from(Span::from(s));
    match input.parse::<BsnRoot>() {
        Ok(root) => {
            out.push(0);
            scene(&mut out, &root.0);
        }
        Err(ParseError::LexError(LexError::UnexpectedChar(c))) => {
            out.push(1);
            out.extend((c as u32).to_le_bytes());
        }
        Err(ParseError::UnexpectedToken(t)) => {
            out.push(2);
            count(&mut out, t.span.offset);
        }
        Err(ParseError::EndOfInput) => out.push(3),
        Err(ParseError::SpannedMessage { message, token }) => {
            out.push(4);
            text(&mut out, &message);
            count(&mut out, token.span.offset);
        }
        Err(ParseError::Message(m)) => {
            out.push(5);
            text(&mut out, &m);
        }
    }
    out
}

fn main() -> io::Result<()> {
    let values = [
        "true",
        "false",
        "2.5e-2",
        "1.",
        ".005",
        "+0.5",
        "0",
        "+1",
        "23",
        "170141183460469231731687303715884105727",
        "0x7f",
        "0XABC",
        r#""a\nb\xFF雪""#,
        "\"ab\ncd\"",
        r#""\q\t\"""#,
        "Some(23)",
        "Vec3 { x: 1., y: 0.5, z: 3 }",
        "a::b::C",
        "Color::Srgba(0,1,1,1)",
        "()",
        ":",
        "0x",
        "9e3",
        "-3",
        "trueFoo",
        "@",
        "0x80000000000000000000000000000000",
        "12.34E+56",
        "1.0e-400",
        "1.0e999",
        "?",
        "λ",
    ];
    let endings = [
        "",
        "]",
        ")",
        "}",
        " -- ",
        " ,",
        "\nMarker",
        " #",
        " ::",
        " [",
        " #name",
        " [#A -- #B]",
        " \t[--A----]",
        " {v:}",
        " (1.0,)",
        " M {a: 1,b: \"z\"}",
    ];
    let mut stdout = io::BufWriter::new(io::stdout().lock());
    for i in 0..2048 {
        let v = values[i % values.len()];
        let tail = endings[(i / values.len()) % endings.len()];
        let s = match i / 512 {
            0 => format!("{v}{tail}"),
            1 => format!("#Id{i}\n:\"asset.bsn\" ::game::Thing {{ data: {v}, }} More{tail}"),
            2 => format!("Children[ #A Transform({v},)\r\n-- B Child[ C -- D ]] Nested{tail}"),
            _ => format!("X(a::B{{foo:{v}}}, 0x{i:x}) Children[Body{tail}"),
        };
        let mut row = Vec::new();
        text(&mut row, &s);
        let expected = trace(&s);
        count(&mut row, expected.len());
        row.extend(expected);
        stdout.write_all(&row)?;
    }
    stdout.flush()
}
