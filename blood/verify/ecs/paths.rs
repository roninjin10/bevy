use bevy_asset::{AssetPath, ParseAssetPathError};
use std::io::{self, Write};

fn render(p: Result<AssetPath<'_>, ParseAssetPathError>) -> String {
    match p {
        Ok(value) => value.to_string(),
        Err(err) => format!("!{err:?}"),
    }
}

fn main() -> io::Result<()> {
    let mut out = io::BufWriter::new(io::stdout().lock());
    for base in [
        "",
        ".",
        "root/",
        "a/b",
        "a/b.png#Old",
        "a/./b/../c",
        "../../a/b.gltf",
        "/usr/share/data",
        "pack://",
        "pack://a/b/",
        "http://host/a.glb",
        "zip://木/夕#A",
    ] {
        let parent = AssetPath::parse(base);
        for prefix in [
            "",
            "./",
            "../",
            "../../",
            ".../",
            "/",
            "//",
            "b/./",
            "x//y/../",
            "pack://",
            "s:///",
            "cache://root/",
        ] {
            for suffix in [
                "",
                ".",
                "..",
                "a",
                "../a/",
                "b.c.d?query=1",
                "b.?x",
                "a.txt/.",
                "x///",
                "./a/.hidden",
                ".cfg.ron",
                "木/空色.png#雪",
                "a#b#c",
                "#",
                "#Mesh",
                "#a#b",
                "x#://y",
                "://bad",
                "a://x#b://y",
                "a#b://c#z",
                "v:80/x",
            ] {
                let raw = format!("{prefix}{suffix}");
                let parsed = AssetPath::try_parse(&raw);
                let normal = render(parent.resolve_str(&raw));
                let embed = render(parent.resolve_embed_str(&raw));
                write!(out, "{base}\t{raw}\t{normal}\t{embed}\t")?;
                match parsed {
                    Err(e) => writeln!(out, "!{e:?}")?,
                    Ok(p) => {
                        let folder = p
                            .parent()
                            .map(|v| v.to_string())
                            .unwrap_or_else(|| "-".to_string());
                        writeln!(
                            out,
                            "{p}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
                            p.path().display(),
                            p.label().unwrap_or("-"),
                            folder,
                            p.get_full_extension().unwrap_or("-"),
                            p.get_extension().unwrap_or("-"),
                            p.is_unapproved(),
                            parent.resolve(&p),
                            parent.resolve_embed(&p)
                        )?;
                    }
                }
            }
        }
    }
    out.flush()
}
