use bevy_asset::AssetId;
use bevy_image::{Image, TextureAtlasLayout, TextureAtlasSources};
use bevy_math::UVec2;
use std::io::{self, Write};

fn main() -> io::Result<()> {
    let mut out = io::BufWriter::new(io::stdout().lock());
    let id = AssetId::<Image>::default();
    let mut sources = TextureAtlasSources {
        texture_ids: Default::default(),
    };
    for i in 0..2048u32 {
        let tile = UVec2::new(i % 37 + 1, i % 89 + 1);
        let padding = (i / 80 & 1 != 0).then(|| UVec2::new(i % 7, i % 9));
        let offset = (i / 80 & 2 != 0).then(|| UVec2::new(i % 11, i % 13));
        let layout = TextureAtlasLayout::from_grid(tile, i % 10, (i / 10) % 8, padding, offset);
        for n in [layout.size.x, layout.size.y, layout.len() as u32] {
            out.write_all(&n.to_le_bytes())?;
        }
        for idx in 0..layout.len() {
            sources.texture_ids.insert(id, idx);
            let r = sources.texture_rect(&layout, id).unwrap();
            let uv = sources.uv_rect(&layout, id).unwrap();
            for n in [
                r.min.x,
                r.min.y,
                r.max.x,
                r.max.y,
                uv.min.x.to_bits(),
                uv.min.y.to_bits(),
                uv.max.x.to_bits(),
                uv.max.y.to_bits(),
            ] {
                out.write_all(&n.to_le_bytes())?;
            }
        }
    }
    out.flush()
}
