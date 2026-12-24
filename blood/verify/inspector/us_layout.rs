use std::io::Write;

include!("../../.blood/reference/us_layout.rs");

fn text(out: &mut impl Write, s: &str) -> std::io::Result<()> {
    out.write_all(&[s.len().try_into().unwrap()])?;
    out.write_all(s.as_bytes())
}

fn main() -> std::io::Result<()> {
    let mut out = std::io::BufWriter::new(std::io::stdout().lock());
    assert!(layout::logical_key(KeyCode::Unmapped).is_none());
    for c in ' '..='~' {
        let (key, shift) = layout::character_key(c).unwrap();
        out.write_all(&[u8::from(shift)])?;
        text(&mut out, &format!("{key:?}"))?;
    }
    for &code in CODES {
        let (key, plain) = layout::logical_key(code).unwrap();
        text(&mut out, &format!("{code:?}"))?;
        match key {
            Key::Character(value) => text(&mut out, &value)?,
            _ => text(&mut out, &format!("{key:?}"))?,
        }
        out.write_all(&[plain.unwrap_or_default() as u8])?;
    }
    out.flush()
}
