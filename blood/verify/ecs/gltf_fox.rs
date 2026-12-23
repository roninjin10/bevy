// Include the exact scene and animation loader modules to exercise the same
// code paths as bevy_gltf while keeping GPU dependencies out of the fixture.
#[path = "../../../crates/bevy_gltf/src/loader/animation.rs"]
mod animation;
#[path = "../../../crates/bevy_gltf/src/convert_coordinates.rs"]
mod convert_coordinates;
#[path = "../../../crates/bevy_gltf/src/loader/gltf_ext/scene.rs"]
mod scene;

use bevy_animation::{animated_field, AnimationTargetId};
use bevy_platform::collections::HashSet;
use bevy_transform::components::Transform;
use std::io::{self, Write};

// Error constructors referenced by the two included modules.
#[derive(Debug)]
pub enum GltfError {
    CircularChildren(String),
    MissingAnimationSampler(usize),
}

fn main() -> io::Result<()> {
    let mut out = io::BufWriter::new(io::stdout().lock());
    let mut file =
        gltf::Gltf::from_slice(include_bytes!("../../../assets/models/animated/Fox.glb")).unwrap();
    let buffers = [file.blob.take().unwrap()];
    let paths = scene::collect_node_paths(&file);
    let mut visited = fixedbitset::FixedBitSet::with_capacity(file.nodes().len());
    for node in file.nodes() {
        scene::check_is_part_of_cycle(&node, &mut visited).unwrap();
        let (root, path) = &paths[&node.index()];
        let id = AnimationTargetId::from_names(path.iter());
        out.write_all(&[*root as u8])?;
        out.write_all(id.0.as_bytes())?;
        let t = scene::node_transform(&node);
        for x in t
            .translation
            .to_array()
            .into_iter()
            .chain(t.rotation.to_array())
            .chain(t.scale.to_array())
        {
            out.write_all(&x.to_le_bytes())?;
        }
    }
    for animation in file.animations() {
        let mut roots = HashSet::default();
        let clip = animation::load_animation(&animation, &buffers, &paths, &mut roots).unwrap();
        out.write_all(&clip.duration().to_le_bytes())?;
        for node in file.nodes() {
            out.write_all(&[roots.contains(&node.index()) as u8])?;
            let id = AnimationTargetId::from_names(paths[&node.index()].1.iter());
            for j in 0..64 {
                let t = j as f32 * 0.0625 - 0.125;
                macro_rules! channel {
                    ($field:ident) => {
                        if let Some(value) =
                            clip.sample_clamped(animated_field!(Transform::$field), id, t)
                        {
                            out.write_all(&[1])?;
                            for x in value.to_array() {
                                out.write_all(&x.to_le_bytes())?;
                            }
                        } else {
                            out.write_all(&[0])?;
                        }
                    };
                }
                channel!(translation);
                channel!(rotation);
                channel!(scale);
            }
        }
    }
    // Follow the inverse-bind multiplication in bevy_gltf's loader/mod.rs.
    for rotate_meshes in [false, true] {
        let options = convert_coordinates::GltfConvertCoordinates {
            rotate_scene_entity: false,
            rotate_meshes,
        };
        let skin = file.skins().next().unwrap();
        let matrices = skin
            .reader(|buffer| Some(&buffers[buffer.index()]))
            .read_inverse_bind_matrices()
            .unwrap();
        for (node, m) in skin.joints().zip(matrices) {
            out.write_all(&[node.index() as u8])?;
            let bind = bevy_math::Mat4::from_cols_array_2d(&m) * options.mesh_conversion_mat4();
            for x in bind.to_cols_array() {
                out.write_all(&x.to_le_bytes())?;
            }
        }
    }
    out.flush()
}
