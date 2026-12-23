use bevy_asset::io::{
    memory::{MemoryAssetReader, MemoryAssetWriter},
    AssetReader, AssetWriter,
};
use futures_lite::{future::block_on, StreamExt};
use std::{
    io::{self, Write},
    path::Path,
};

const FILES: [&str; 6] = ["a", "x/b", "x/y/c", "x/y/d", "z/e", "q/#f"];
const DIRS: [&str; 6] = ["", "x", "x/y", "z", "q", "x/t"];

fn main() -> io::Result<()> {
    block_on(async {
        let mut out = io::BufWriter::new(io::stdout().lock());
        let reader = MemoryAssetReader::default();
        let writer = MemoryAssetWriter {
            root: reader.root.clone(),
        };
        for i in 0..1024 {
            let slot = (i * 7 + i / 11) % 6;
            let file = Path::new(FILES[slot]);
            let next = Path::new(FILES[(slot + 1) % 6]);
            let folder = Path::new(DIRS[1 + (i / 3) % 5]);
            let data = [1 + (i % 250) as u8, i as u8];
            let result = match (i * 5 + i / 9) % 12 {
                0 | 1 => writer.write_bytes(file, &data).await,
                2 | 3 => writer.write_meta_bytes(file, &data).await,
                4 => writer.remove(file).await,
                5 => writer.remove_meta(file).await,
                6 => writer.rename(file, next).await,
                7 => writer.rename_meta(file, next).await,
                8 => writer.create_directory(folder).await,
                9 => writer.remove_empty_directory(folder).await,
                10 => writer.remove_directory(folder).await,
                _ => writer.remove_assets_in_directory(folder).await,
            };
            out.write_all(&[result.is_ok() as u8])?;
            for name in FILES {
                let path = Path::new(name);
                for item in [reader.root.get_asset(path), reader.root.get_metadata(path)] {
                    if let Some(value) = item {
                        out.write_all(value.value())?;
                    } else {
                        out.write_all(&[0, 0])?;
                    }
                }
            }
            for name in DIRS {
                let dir = Path::new(name);
                let mut mask: u16 = 0;
                if let Ok(mut entries) = reader.read_directory(dir).await {
                    mask = 1 << 15;
                    while let Some(path) = entries.next().await {
                        let bit = DIRS
                            .iter()
                            .chain(FILES.iter())
                            .position(|s| path == Path::new(s))
                            .unwrap();
                        mask |= 1 << bit;
                    }
                }
                out.write_all(&mask.to_le_bytes())?;
            }
        }
        out.flush()
    })
}
