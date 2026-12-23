use bevy_asset::meta::{AssetAction, AssetActionMinimal, AssetMeta, AssetMetaMinimal};
use std::io::{self, Write};

fn main() -> io::Result<()> {
    let mut out = io::BufWriter::new(io::stdout().lock());
    let actions = [
        r#"Load(loader:"demo::A",settings:())"#,
        r#"Load(loader:"demo::A")"#,
        r#"Load(settings:(), loader:"démo::λ",)"#,
        r##"Load(loader:r#"a::B"#,settings:())"##,
        r#"Load(loader:"a\u{3a}:B",settings:(x:4.5,y:-3,flags:[true,false]))"#,
        r#"Load(loader:"x",settings:(),unknown:Some((a:5)))"#,
        r#"Load(loader:12,settings:())"#,
        r#"Load(settings:())"#,
        r#"Process(processor:"pack",settings:())"#,
        r#"Process(processor:"pack")"#,
        r#"Process(loader:"pack",settings:())"#,
        r#"Process(processor:"",settings:())"#,
        "Ignore",
        "Ignore()",
        "Ignored",
        "42",
    ];
    let hashes = (0..32).map(|v| v.to_string()).collect::<Vec<_>>().join(",");
    let info = format!(
        r#"processed_info:Some((hash:({hashes}),full_hash:({hashes}),process_dependencies:[(full_hash:({hashes}),path:"dir/a.bin#x")])),"#
    );
    for action in actions {
        for version in [
            "",
            r#"meta_format_version:"1.0","#,
            r#"meta_format_version:"0.5","#,
            "meta_format_version:1,",
            r#"meta_format_version:"","#,
        ] {
            for processed in [
                "",
                "processed_info:None,",
                "processed_info:Some(()),",
                "processed_info:0,",
                &info,
                "unknown: {1: 3,2:4},",
            ] {
                for source in [
                    format!("({version}{processed}asset:{action})"),
                    format!("(/* a */asset: {action}, {processed} {version} /* b */)"),
                ] {
                    let minimal = match ron::de::from_str::<AssetMetaMinimal>(&source) {
                        Ok(meta) => match meta.asset {
                            AssetActionMinimal::Load { loader } => format!("L{loader}"),
                            AssetActionMinimal::Process { processor } => format!("P{processor}"),
                            AssetActionMinimal::Ignore => "I".into(),
                        },
                        Err(_) => "-".into(),
                    };
                    let full = match AssetMeta::<(), ()>::deserialize(source.as_bytes()) {
                        Ok(meta) => {
                            let tag = match meta.asset {
                                AssetAction::Load { loader, .. } => format!("L{loader}"),
                                AssetAction::Process { processor, .. } => format!("P{processor}"),
                                AssetAction::Ignore => "I".into(),
                            };
                            let deps = meta
                                .processed_info
                                .map(|info| info.process_dependencies.len())
                                .unwrap_or(0);
                            format!("{}|{tag}|{deps}", meta.meta_format_version)
                        }
                        Err(_) => "-".into(),
                    };
                    writeln!(out, "{source}\t{minimal}\t{full}")?;
                }
            }
        }
    }
    out.flush()
}
