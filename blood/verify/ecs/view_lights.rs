//! Exercise the actual light uniform declarations on both shader profiles.
use bevy_light::SunDisk;
use bevy_math::{Mat4, UVec4, Vec3, Vec4};
use encase::{DynamicUniformBuffer, ShaderType};
use std::io::{self, Write};

macro_rules! profile {
    ($name:ident, $lights:literal, $cascades:literal) => {
        mod $name {
            use super::*;
            const MAX_DIRECTIONAL_LIGHTS: usize = $lights;
            const MAX_CASCADES_PER_LIGHT: usize = $cascades;
            const MAX_RECT_LIGHTS: usize = 8;
            include!("../../.blood/reference/view_types.rs");

            pub fn write(out: &mut impl Write) -> Result<(), Box<dyn std::error::Error>> {
                let mut dynamic = DynamicUniformBuffer::new(Vec::new());
                for i in 0..128u32 {
                    let x = i as f32;
                    let mut view = GpuLights {
                        ambient_color: Vec4::new(0.5, x, 2., 0.25),
                        cluster_dimensions: UVec4::new(i, 4, 16, i * 64),
                        cluster_factors: Vec4::new(0.125, 0.25, 4., -x),
                        n_directional_lights: i % (MAX_DIRECTIONAL_LIGHTS as u32 + 1),
                        spot_light_shadowmap_offset: 15 - i as i32,
                        ambient_light_flags: i % 2,
                        n_rect_lights: i % 9,
                        ..Default::default()
                    };
                    for j in 0..view.n_directional_lights {
                        let disk = match (i + j) % 3 {
                            0 => SunDisk::EARTH,
                            1 => SunDisk::MARS,
                            _ => SunDisk::OFF,
                        };
                        let mut light = GpuDirectionalLight {
                            color: Vec4::splat(x + j as f32),
                            dir_to_light: Vec3::Z,
                            flags: (i + j) & 15,
                            soft_shadow_size: 0.125,
                            shadow_depth_bias: 0.25,
                            shadow_normal_bias: 1.5,
                            num_cascades: (i + j) % (MAX_CASCADES_PER_LIGHT as u32 + 1),
                            cascades_overlap_proportion: 0.125,
                            depth_texture_base_index: j * 4,
                            decal_index: u32::MAX - j,
                            sun_disk_angular_size: disk.angular_size,
                            sun_disk_intensity: disk.intensity,
                            ..Default::default()
                        };
                        for k in 0..light.num_cascades {
                            light.cascades[k as usize] = GpuDirectionalCascade {
                                clip_from_world: Mat4::from_translation(Vec3::new(
                                    x, j as f32, k as f32,
                                )),
                                texel_size: 0.5,
                                far_bound: k as f32 + x,
                            };
                        }
                        view.directional_lights[j as usize] = light;
                    }
                    for j in 0..view.n_rect_lights {
                        view.rect_lights[j as usize] = GpuRectLight {
                            position: Vec3::new(x, j as f32, 0.),
                            right: Vec3::X,
                            up: Vec3::Y,
                            width: 3.,
                            height: 4.,
                            range: 5.,
                            color: Vec4::ONE,
                        };
                    }
                    out.write_all(&dynamic.write(&view)?.to_le_bytes())?;
                }
                let bytes = dynamic.into_inner();
                out.write_all(&(bytes.len() as u64).to_le_bytes())?;
                out.write_all(&bytes)?;
                Ok(())
            }
        }
    };
}

profile!(desktop, 10, 4);
profile!(webgl, 1, 1);

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut out = io::BufWriter::new(io::stdout().lock());
    desktop::write(&mut out)?;
    webgl::write(&mut out)?;
    Ok(out.flush()?)
}
