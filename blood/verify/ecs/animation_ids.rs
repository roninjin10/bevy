use bevy_animation::AnimationTargetId;
use std::io::{self, Write};
fn main() -> io::Result<()> {
    let mut out = io::BufWriter::new(io::stdout().lock());
    for i in 0..2048usize {
        let mut names = Vec::new();
        for j in 0..i % 9 {
            let s = match (i + 3 * j) % 7 {
                0 => String::new(),
                1 => format!("joint_{i}_{j}"),
                2 => "骨🦴".repeat(j + 1),
                3 => "Root".to_string(),
                4 => "A".repeat((i * 17 + j) % 2049),
                5 => "a/b".to_string(),
                _ => "é".repeat((i + j) % 128),
            };
            names.push(s);
        }
        let target = AnimationTargetId::from_iter(&names);
        out.write_all(&[names.len() as u8])?;
        for s in names {
            out.write_all(&(s.len() as u16).to_le_bytes())?;
            out.write_all(s.as_bytes())?;
        }
        out.write_all(target.0.as_bytes())?;
    }
    out.flush()
}
