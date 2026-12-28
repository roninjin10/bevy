//! Record the imports Bevy discovers in the upstream shader corpus.
use bevy_shader::{Shader, ShaderImport};
use std::io::{self, Write};

fn text(out: &mut impl Write, value: &str) -> io::Result<()> {
    out.write_all(&(value.len() as u32).to_le_bytes())?;
    out.write_all(value.as_bytes())
}

fn import(out: &mut impl Write, path: &ShaderImport) -> io::Result<()> {
    match path {
        ShaderImport::AssetPath(name) => {
            out.write_all(&[0])?;
            text(out, name)
        }
        ShaderImport::Custom(name) => {
            out.write_all(&[1])?;
            text(out, name)
        }
    }
}

fn main() -> io::Result<()> {
    let mut out = io::BufWriter::new(io::stdout().lock());
    for line in io::stdin().lines() {
        let file = line?;
        let path = match file.strip_prefix("../crates/") {
            Some(rest) => format!("embedded://{}", rest.replacen("/src/", "/", 1)),
            None => file.strip_prefix("../assets/").unwrap().to_string(),
        };
        let source = std::fs::read_to_string(&file)?;
        text(&mut out, &path)?;
        text(&mut out, &source)?;
        let shader = Shader::from_wesl(source, path);
        import(&mut out, &shader.import_path)?;
        out.write_all(&(shader.imports.len() as u32).to_le_bytes())?;
        for dep in &shader.imports {
            import(&mut out, dep)?;
        }
    }
    out.flush()
}
