use bevy_math::{Mat3, Mat4, Vec2, Vec3, Vec4, mat3, vec2, vec3};
use encase::{ShaderType, UniformBuffer};
use std::io::{self, Write};
use std::ops::Range;

include!("../../.blood/reference/grading_types.rs");

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut out = io::BufWriter::new(io::stdout().lock());
    for i in 0..4096u32 {
        let mut grading = ColorGrading::default();
        if i > 0 {
            let x = (i % 64) as f32 / 64.0;
            let y = (i / 64) as f32 / 64.0;
            grading.global = ColorGradingGlobal {
                exposure: x * 8.0 - 4.0,
                temperature: (x - 0.5) * 0.25,
                tint: (y - 0.5) * 0.25,
                hue: y * 6.0,
                post_saturation: x + y,
                midtones_range: (x * 0.5)..(0.5 + y * 0.5),
            };
            grading.shadows.gain = x * 2.0;
            grading.shadows.lift = y - 0.5;
            grading.midtones.saturation = y + 0.25;
            grading.midtones.contrast = 1.5 - x;
            grading.highlights.gamma = 0.5 + x;
            grading.highlights.lift = -x;
        }
        let mut uniform = UniformBuffer::new(Vec::new());
        uniform.write(&ColorGradingUniform::from(grading))?;
        out.write_all(&uniform.into_inner())?;
    }
    out.flush()?;
    Ok(())
}
