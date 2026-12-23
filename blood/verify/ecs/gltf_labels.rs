// Include the pinned modules directly so the fixture also exercises their
// crate-private coordinate conversions without a renderer or a GPU.
#[path = "../../../crates/bevy_gltf/src/convert_coordinates.rs"]
mod convert_coordinates;
#[path = "../../../crates/bevy_gltf/src/label.rs"]
mod label;

use bevy_math::Vec3;
use convert_coordinates::{ConvertCoordinates, GltfConvertCoordinates};
use label::GltfAssetLabel;
use std::io::{self, Write};

fn main() -> io::Result<()> {
    let mut out = io::BufWriter::new(io::stdout().lock());
    for i in 0..1024usize {
        let n = if i % 17 == 0 { usize::MAX } else { i * 131 };
        for label in [
            GltfAssetLabel::Scene(n),
            GltfAssetLabel::Primitive {
                mesh: n,
                primitive: i,
            },
            GltfAssetLabel::Texture(n),
            GltfAssetLabel::Animation(n),
            GltfAssetLabel::InverseBindMatrices(n),
        ] {
            let asset = label.from_asset("pack://models/fox.glb#Old").to_string();
            out.write_all(&(asset.len() as u16).to_le_bytes())?;
            out.write_all(asset.as_bytes())?;
        }
        let options = GltfConvertCoordinates {
            rotate_scene_entity: i % 2 == 0,
            rotate_meshes: i % 4 < 2,
        };
        let v = [i as f32 * 0.125, i as f32 - 11., 1. - i as f32];
        let t = [v[0], v[1], v[2], if i % 3 == 0 { -1. } else { 1. }];
        for x in options
            .scene_conversion_transform()
            .rotation
            .to_array()
            .into_iter()
            .chain(options.mesh_conversion_transform().rotation.to_array())
            .chain(
                options
                    .mesh_conversion_transform_inverse()
                    .rotation
                    .to_array(),
            )
            .chain(options.mesh_conversion_mat4().to_cols_array())
            .chain(Vec3::from_array(v).convert_coordinates().to_array())
            .chain(v.convert_coordinates())
            .chain(t.convert_coordinates())
        {
            out.write_all(&x.to_le_bytes())?;
        }
    }
    out.flush()
}
