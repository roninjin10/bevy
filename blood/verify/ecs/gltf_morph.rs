#[path = "../../../crates/bevy_gltf/src/loader/animation.rs"]
mod animation;
#[path = "../../../crates/bevy_gltf/src/loader/gltf_ext/scene.rs"]
mod scene;

use base64::{engine::general_purpose::STANDARD, Engine};
use bevy_animation::{animation_curves::WeightsCurveSample, AnimationTargetId};
use bevy_platform::collections::HashSet;
use std::io::{self, Write};

#[derive(Debug)]
pub enum GltfError {
    CircularChildren(String),
    MissingAnimationSampler(usize),
}

fn main() -> io::Result<()> {
    let file = gltf::Gltf::from_slice(include_bytes!(
        "../../../assets/models/animated/MorphStressTest.gltf"
    ))
    .unwrap();
    let gltf::buffer::Source::Uri(uri) = file.buffers().next().unwrap().source() else {
        unreachable!()
    };
    let data = STANDARD
        .decode(
            uri.strip_prefix("data:application/octet-stream;base64,")
                .unwrap(),
        )
        .unwrap();
    let buffers = [data];
    let mut out = io::BufWriter::new(io::stdout().lock());
    let paths = scene::collect_node_paths(&file);
    let node = file.nodes().next().unwrap();
    let mut visited = fixedbitset::FixedBitSet::with_capacity(file.nodes().len());
    scene::check_is_part_of_cycle(&node, &mut visited).unwrap();
    let _transform = scene::node_transform(&node);
    let id = AnimationTargetId::from_names(paths[&node.index()].1.iter());
    for anim in file.animations() {
        let clip =
            animation::load_animation(&anim, &buffers, &paths, &mut HashSet::default()).unwrap();
        let curve = &clip.curves_for_target(id).unwrap()[0].0;
        out.write_all(&clip.duration().to_le_bytes())?;
        for j in 0..512 {
            let time = (j as f32 - 8.0) / 48.0;
            let sample = curve
                .sample_clamped(time)
                .downcast::<WeightsCurveSample>()
                .unwrap();
            assert_eq!(sample.0.len(), 8);
            for x in sample.0 {
                out.write_all(&x.to_le_bytes())?;
            }
        }
    }
    out.flush()
}
