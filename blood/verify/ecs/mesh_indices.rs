use bevy_asset::RenderAssetUsages;
use bevy_mesh::{Indices, Mesh, MeshWindingInvertError, PrimitiveTopology::*};
use std::io::{self, Write};

fn main() -> io::Result<()> {
    let mut out = io::BufWriter::new(io::stdout().lock());
    for i in 0..4096u32 {
        let topology =
            [PointList, LineList, LineStrip, TriangleList, TriangleStrip][(i % 5) as usize];
        let mut mesh = Mesh::new(topology, RenderAssetUsages::default());
        let mut indices = if i & 1 == 0 {
            Indices::U16(Vec::new())
        } else {
            Indices::U32(Vec::new())
        };
        let n = (i / 5) % 25;
        for j in 0..n {
            let ix = if j == n / 2 {
                [0, 65534, 65535, 65536, 0xffffffff, 1][((i / 125) % 6) as usize]
            } else {
                i * j % 65535
            };
            indices.push(ix);
        }
        if i % 17 != 0 {
            mesh.insert_indices(indices);
        }
        let result = match mesh.invert_winding() {
            Ok(()) => 0,
            Err(MeshWindingInvertError::WrongTopology) => 1,
            Err(MeshWindingInvertError::AbruptIndicesEnd) => 2,
            Err(e) => panic!("{e}"),
        };
        let width = match mesh.indices() {
            None => 0,
            Some(Indices::U16(_)) => 2,
            Some(Indices::U32(_)) => 4,
        };
        out.write_all(&[result, width])?;
        out.write_all(mesh.get_index_buffer_bytes().unwrap_or_default())?;
    }
    out.flush()
}
