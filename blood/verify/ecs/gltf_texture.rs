// Exercise the pinned helpers without compiling the renderer.
extern crate self as bevy_material;
#[path = "../../../crates/bevy_material/src/alpha.rs"]
mod alpha;
pub use alpha::AlphaMode;
#[allow(dead_code, unexpected_cfgs)]
#[path = "../../../crates/bevy_gltf/src/loader/gltf_ext/material.rs"]
mod material;
#[path = "../../../crates/bevy_gltf/src/loader/gltf_ext/texture.rs"]
mod texture;

use bevy_asset::RenderAssetUsages;
use bevy_image::{
    CompressedImageFormats, Image, ImageAddressMode, ImageFilterMode, ImageSampler,
    ImageSamplerDescriptor, ImageType,
};
use bevy_mesh::UvChannel;
use serde_json::json;
use std::io::{self, Write};

fn address(m: ImageAddressMode) -> u8 {
    match m {
        ImageAddressMode::Repeat => 0,
        ImageAddressMode::MirrorRepeat => 1,
        ImageAddressMode::ClampToEdge => 2,
        _ => unreachable!(),
    }
}

fn main() -> io::Result<()> {
    let mut out = io::BufWriter::new(io::stdout().lock());
    let wraps = [10497, 33648, 33071];
    for i in 0..567usize {
        let mut sampler = json!({"wrapS":wraps[i%3],"wrapT":wraps[i/3%3]});
        let mag = [0, 9728, 9729][i / 9 % 3];
        let min = [0, 9728, 9729, 9984, 9985, 9986, 9987][i / 27 % 7];
        if mag != 0 {
            sampler["magFilter"] = json!(mag);
        }
        if min != 0 {
            sampler["minFilter"] = json!(min);
        }
        let mut m = json!({
            "alphaMode":(["OPAQUE","MASK","BLEND"][i%3]), "doubleSided":i%2==0,
            "pbrMetallicRoughness":{"baseColorTexture":{"index":0,"texCoord":i/3%4,
                "extensions":{"KHR_texture_transform":{
                    "rotation":(i as f32 - 280.) / 128.,
                    "offset":[(i%17) as f32 / 8.,-0.75],
                    "scale":[1.25,(i%19) as f32 / 8.]
                }}},
                "baseColorFactor":[0.5,0.25,0.125,(i%9) as f32 / 8.],
                "metallicFactor":(i%11) as f32 / 16.,
                "roughnessFactor":(i%13) as f32 / 16.}
        });
        if i % 2 == 0 {
            m["alphaCutoff"] = json!((i % 7) as f32 / 8.);
        }
        if i % 5 != 0 {
            m["normalTexture"] = json!({"index":0,"scale":(i%23) as f32/8.});
        }
        let bytes = serde_json::to_vec(&json!({"asset":{"version":"2.0"},"images":[{"uri":"a.png"}],"textures":[{"source":0,"sampler":0}],"samplers":[sampler],"materials":[m]})).unwrap();
        let file = gltf::Gltf::from_slice(&bytes).unwrap();
        out.write_all(&(bytes.len() as u16).to_le_bytes())?;
        out.write_all(&bytes)?;
        let mut default = ImageSamplerDescriptor::linear();
        if i / 189 == 1 {
            default = ImageSamplerDescriptor::nearest();
        }
        if i / 189 == 2 {
            default.set_anisotropic_filter(8);
        }
        let s = texture::texture_sampler(&file.textures().next().unwrap(), &default);
        let mat = file.materials().next().unwrap();
        let pbr = mat.pbr_metallic_roughness();
        let info = pbr.base_color_texture().unwrap();
        let transform = texture::texture_transform_to_affine2(info.texture_transform().unwrap());
        let (alpha, cutoff) = match material::alpha_mode(&mat) {
            AlphaMode::Opaque => (0, 0.),
            AlphaMode::Blend => (1, 0.),
            AlphaMode::Mask(c) => (2, c),
            _ => unreachable!(),
        };
        out.write_all(&[
            address(s.address_mode_u),
            address(s.address_mode_v),
            (s.mag_filter == ImageFilterMode::Linear) as u8,
            (s.min_filter == ImageFilterMode::Linear) as u8,
            (s.mipmap_filter == ImageFilterMode::Linear) as u8,
            s.anisotropy_clamp as u8,
            alpha,
            matches!(
                material::uv_channel(&mat, "base", info.tex_coord()),
                UvChannel::Uv1
            ) as u8,
            material::needs_tangents(&mat) as u8,
            mat.double_sided() as u8,
        ])?;
        for x in [
            cutoff,
            pbr.metallic_factor(),
            pbr.roughness_factor(),
            mat.normal_texture().map_or(1., |n| n.scale()),
        ]
        .into_iter()
        .chain(pbr.base_color_factor())
        .chain(transform.to_cols_array())
        {
            out.write_all(&x.to_le_bytes())?;
        }
    }
    let file =
        gltf::Gltf::from_slice(include_bytes!("../../../assets/models/animated/Fox.glb")).unwrap();
    let t = file.textures().next().unwrap();
    let gltf::image::Source::View { view, mime_type } = t.source().source() else {
        unreachable!()
    };
    let bytes = &file.blob.as_ref().unwrap()[view.offset()..view.offset() + view.length()];
    let s = texture::texture_sampler(&t, &ImageSamplerDescriptor::linear());
    let image = Image::from_buffer(
        bytes,
        ImageType::MimeType(mime_type),
        CompressedImageFormats::empty(),
        true,
        ImageSampler::Descriptor(s),
        RenderAssetUsages::default(),
    )
    .unwrap();
    out.write_all(&image.data.unwrap())?;
    out.flush()
}
