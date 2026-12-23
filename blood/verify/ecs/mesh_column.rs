use bevy_mesh::{VertexAttributeValues, VertexFormat};

pub fn column(i: usize, n: usize) -> VertexAttributeValues {
    macro_rules! column {
        ($($name:ident),+) => {{
            let constructors: &[fn(usize,usize)->VertexAttributeValues]=&[$(|seed,count|{
                let width=VertexFormat::$name.size() as usize;
                let raw:Vec<_>=(0..width*count).map(|k|(seed*37+k*13) as u8).collect();
                VertexAttributeValues::$name(raw.chunks_exact(width).map(bytemuck::pod_read_unaligned).collect())
            }),+];
            constructors[i%constructors.len()](i,n)
        }}
    }
    column!(
        Uint8,
        Uint8x2,
        Uint8x4,
        Sint8,
        Sint8x2,
        Sint8x4,
        Unorm8,
        Unorm8x2,
        Unorm8x4,
        Snorm8,
        Snorm8x2,
        Snorm8x4,
        Uint16,
        Uint16x2,
        Uint16x4,
        Sint16,
        Sint16x2,
        Sint16x4,
        Unorm16,
        Unorm16x2,
        Unorm16x4,
        Snorm16,
        Snorm16x2,
        Snorm16x4,
        Float16,
        Float16x2,
        Float16x4,
        Float32,
        Float32x2,
        Float32x3,
        Float32x4,
        Uint32,
        Uint32x2,
        Uint32x3,
        Uint32x4,
        Sint32,
        Sint32x2,
        Sint32x3,
        Sint32x4,
        Float64,
        Float64x2,
        Float64x3,
        Float64x4,
        Unorm10_10_10_2,
        Snorm10_10_10_2,
        Unorm8x4Bgra
    )
}
