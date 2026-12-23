use bevy_reflect::{Access, ParsedPath, ReflectPathError};
use std::io::{self, Write};

fn record(input: &str, out: &mut impl Write) -> io::Result<()> {
    write!(out, "{input}\0")?;
    match ParsedPath::parse(input) {
        Ok(parsed) => {
            write!(out, "P{parsed}")?;
            for part in &parsed.0 {
                let kind = match part.access {
                    Access::Field(_) => "F",
                    Access::TupleIndex(_) => "T",
                    Access::FieldIndex(_) => "I",
                    Access::ListIndex(_) => "L",
                    Access::Key(_) => "K",
                };
                write!(out, " {kind}{}", part.offset.unwrap())?;
            }
        }
        Err(ReflectPathError::ParseError { offset, error, .. }) => {
            write!(out, "E{offset} {error}")?
        }
        Err(other) => panic!("{other:?}"),
    }
    write!(out, "\0")
}

fn main() -> io::Result<()> {
    let mut out = io::BufWriter::new(io::stdout().lock());
    let parts = [
        "",
        ".",
        ".name",
        "field",
        "#",
        "#1",
        "#-1",
        ".0",
        "2",
        "+45",
        "[+11]",
        "[]",
        "[",
        "]",
        "[2]",
        "[3",
        "[xx]",
        "a[b]",
        ".#",
        "[ 1 ]",
        "π.δ",
        "đ",
        "雪",
        "a b",
        "02",
        "++",
        "[\"q\"]",
        "[\"\\n\"]",
        "[\"\\\"\\\\\"]",
        "[\"hi",
        "[\"\"]",
        "[\"a\"no]",
        "[\"[.#]\"]",
        "18446744073709551615",
        "18446744073709551616",
        "[18446744073709551616]",
        "00a",
        "3.",
        "-7",
        "00000000000000000000001",
        "12_345",
        ".+0",
        "0x1f",
        "a\"b",
        "💧[0]",
        "a#2.4",
        "[0]key",
        "x..x",
    ];
    for left in parts {
        for right in parts {
            record(&format!("{left}{right}"), &mut out)?;
        }
    }
    out.flush()
}
