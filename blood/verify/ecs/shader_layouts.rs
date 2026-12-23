//! Use Bevy's shader structs with its encase serializer. parity.sh extracts
//! the declarations without pulling a graphics backend into the fixture.
use bevy_math::{IVec2, Mat4, UVec2, UVec3, Vec2, Vec3, Vec4};
use encase::{ShaderType, StorageBuffer, UniformBuffer};
use std::io::{self, Write};

include!("../../.blood/reference/shader_types.rs");

#[derive(ShaderType)]
struct Block {
    frame: u32,
    shift: IVec2,
    scale: Vec2,
    viewport: UVec2,
    cells: UVec3,
    offset: i32,
    cascades: [GpuDirectionalCascade; 2],
    rect: GpuRectLight,
    gain: f32,
}

#[derive(ShaderType)]
struct Weights {
    size: u32,
    weights: [f32; 3],
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut out = io::BufWriter::new(io::stdout().lock());
    for i in 0..512u32 {
        let x = i as f32;
        let a = GpuDirectionalCascade {
            clip_from_world: Mat4::from_translation(Vec3::new(x, -x, 0.25)),
            texel_size: x / 512.0,
            far_bound: 2.0 + x,
        };
        let b = GpuDirectionalCascade {
            clip_from_world: Mat4::from_scale(Vec3::new(1.0, 2.0, x + 1.0)),
            texel_size: 0.125,
            far_bound: 8.0 + x,
        };
        let block = Block {
            frame: i,
            shift: IVec2::new(-(i as i32), 1),
            scale: Vec2::new(1.0, x),
            viewport: UVec2::new(i, i + 100),
            cells: UVec3::new(2, 3, i),
            offset: 33 - i as i32,
            cascades: [a, b],
            rect: GpuRectLight {
                color: Vec4::new(x, 1.0, 0.25, 0.5),
                position: Vec3::new(1.0, 2.0, x),
                width: x + 1.0,
                right: Vec3::X,
                height: 3.0,
                up: Vec3::Y,
                range: 4.0 + x,
            },
            gain: x * 0.125,
        };
        let mut uniform = UniformBuffer::new(Vec::new());
        uniform.write(&block)?;
        out.write_all(&uniform.into_inner())?;
        let mut storage = StorageBuffer::new(Vec::new());
        storage.write(&Weights {
            size: i,
            weights: [x, -x, 0.25],
        })?;
        out.write_all(&storage.into_inner())?;
    }
    Ok(out.flush()?)
}
