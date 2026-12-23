use bevy_asset::Assets;
use bevy_asset::Handle;
use bevy_color::{Color, ColorToComponents, LinearRgba};
use bevy_image::Image;
use bevy_material::{AlphaMode, OpaqueRendererMethod};
use bevy_math::{Affine2, Affine3, Mat2, Mat3, Vec2, Vec3, Vec4};
use bevy_mesh::UvChannel;
use bitflags::bitflags;
use encase::{ShaderType, UniformBuffer};
use std::io::{self, Write};
use wgpu_types::{AstcChannel, Face, TextureChannel, TextureFormat};
mod texture_formats;
include!("../../.blood/reference/standard_types.rs");

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut out = io::BufWriter::new(io::stdout().lock());
    let mut images = Assets::default();
    for (index, format) in texture_formats::formats().into_iter().enumerate() {
        let mut image = Image::default();
        image.texture_descriptor.format = format;
        let texture = images.add(image);
        for j in 0..16 {
            let i = index * 16 + j;
            let x = (i % 64) as f32 / 64.;
            let bound = |bit: usize| (i * 7919 & (1 << bit) != 0).then(|| texture.clone());
            let channel = |bit: usize| {
                if i * 4099 & (1 << bit) == 0 {
                    UvChannel::Uv0
                } else {
                    UvChannel::Uv1
                }
            };
            let mut m = StandardMaterial {
                base_color: Color::linear_rgba(x, 0.5, 1., 0.25),
                specular_tint: Color::linear_rgb(0.25, x, 0.75),
                attenuation_color: Color::linear_rgb(0.125, 0.75, x),
                emissive: LinearRgba::rgb(3.0, x, 1.5),
                emissive_exposure_weight: x,
                attenuation_distance: if i & 1 != 0 { 100. } else { f32::INFINITY },
                clearcoat: if i & 2 != 0 { x } else { 0. },
                anisotropy_strength: if i & 4 != 0 { 1. } else { 0. },
                anisotropy_rotation: x * 3.0,
                metallic: x,
                perceptual_roughness: 1. - x,
                diffuse_transmission: if i & 8 != 0 { 0.5 } else { 0. },
                specular_transmission: x - 0.5,
                thickness: x * 2.,
                dispersion: x * 0.25,
                normal_map_scale: 2. - x,
                flip_normal_map_y: i & 16 != 0,
                fog_enabled: i & 32 != 0,
                double_sided: i & 64 != 0,
                unlit: i & 128 != 0,
                alpha_mode: [
                    AlphaMode::Opaque,
                    AlphaMode::Mask(x),
                    AlphaMode::Blend,
                    AlphaMode::Premultiplied,
                    AlphaMode::Add,
                    AlphaMode::Multiply,
                    AlphaMode::AlphaToCoverage,
                ][i % 7],
                cull_mode: [None, Some(Face::Back), Some(Face::Front)][i % 3],
                depth_bias: i as f32 - 800.25,
                deferred_lighting_pass_id: i as u8,
                parallax_mapping_method: if i & 256 == 0 {
                    ParallaxMappingMethod::Occlusion
                } else {
                    ParallaxMappingMethod::Relief {
                        max_steps: i as u32,
                    }
                },
                uv_transform: Affine2::from_cols(
                    Vec2::new(1.25, 0.125),
                    Vec2::new(0.375, 0.75),
                    Vec2::new(x, 0.25),
                ),
                base_color_texture: bound(0),
                base_color_channel: channel(0),
                emissive_texture: bound(1),
                emissive_channel: channel(1),
                metallic_roughness_texture: bound(2),
                metallic_roughness_channel: channel(2),
                occlusion_texture: bound(3),
                occlusion_channel: channel(3),
                specular_transmission_texture: bound(4),
                specular_transmission_channel: channel(4),
                thickness_texture: bound(5),
                thickness_channel: channel(5),
                diffuse_transmission_texture: bound(6),
                diffuse_transmission_channel: channel(6),
                normal_map_texture: bound(7),
                normal_map_channel: channel(7),
                anisotropy_texture: bound(8),
                anisotropy_channel: channel(8),
                clearcoat_texture: bound(9),
                clearcoat_channel: channel(9),
                clearcoat_roughness_texture: bound(10),
                clearcoat_roughness_channel: channel(10),
                clearcoat_normal_texture: bound(11),
                clearcoat_normal_channel: channel(11),
                specular_texture: bound(12),
                specular_channel: channel(12),
                specular_tint_texture: bound(13),
                specular_tint_channel: channel(13),
                depth_map: bound(14),
                ..Default::default()
            };
            m.flip(i & 1 != 0, i & 2 != 0);
            out.write_all(&StandardMaterialKey::from(&m).bits().to_le_bytes())?;
            let mut buffer = UniformBuffer::new(Vec::new());
            buffer.write(&m.as_bind_group_shader_type(&images))?;
            out.write_all(&buffer.into_inner())?;
        }
    }
    out.flush()?;
    Ok(())
}
