use bevy_clipboard::{Clipboard, ClipboardRead};
use std::io::{self, Write};

fn capture(mut read: ClipboardRead, out: &mut impl Write) -> io::Result<()> {
    let text = read.poll_result().unwrap().unwrap();
    out.write_all(&[text.len().try_into().unwrap()])?;
    out.write_all(text.as_bytes())?;
    assert!(read.poll_result().is_none());
    Ok(())
}

fn main() -> io::Result<()> {
    let mut out = io::BufWriter::new(io::stdout().lock());
    let samples = ["", "a", "é", "one\ntwo", "🚀", "A\0B", "é中", "e\u{301}"];
    for a in samples {
        for b in samples {
            for c in samples {
                let mut first = Clipboard::default();
                let mut second = Clipboard::default();
                let empty = first.fetch_text();
                first.set_text(a).unwrap();
                let saved = first.fetch_text();
                first.set_text(b).unwrap();
                second.set_text(c).unwrap();
                capture(second.fetch_text(), &mut out)?;
                capture(saved, &mut out)?;
                capture(empty, &mut out)?;
                capture(first.fetch_text(), &mut out)?;
            }
        }
    }
    out.flush()
}
