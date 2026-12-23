use bevy_animation::{
    graph::{BlendGraph, BlendGraphSaveError},
    AnimationClip, AnimationPlugin, AnimationTargetId,
};
use bevy_app::{App, TaskPoolPlugin};
use bevy_asset::{AssetPlugin, AssetServer, Handle};
use std::io::{self, Write};

fn main() -> io::Result<()> {
    let mut app = App::new();
    app.add_plugins((
        TaskPoolPlugin::default(),
        AssetPlugin::default(),
        AnimationPlugin,
    ));
    let server = app.world().resource::<AssetServer>();
    let clips = (0..5)
        .map(|n| server.load::<AnimationClip>(format!("models/animated/Fox.glb#Animation{n}")))
        .collect::<Vec<_>>();
    let mut out = io::BufWriter::new(io::stdout().lock());
    let source = include_str!("../../../assets/blend_graphs/Fox.blendgraph.ron");
    out.write_all(&(source.len() as u32).to_le_bytes())?;
    out.write_all(source.as_bytes())?;
    let mut invalid = BlendGraph::new();
    invalid.add_clip(Handle::default(), 0., invalid.root);
    assert!(matches!(
        invalid.save(&mut String::new()),
        Err(BlendGraphSaveError::ConvertToSerialized(..))
    ));
    for i in 0..256usize {
        let mut g = BlendGraph::new();
        let root = g.root;
        let layer = g.add_blend_with_mask((i % 8) as u64, (i % 5) as f32 * 0.25, root);
        let extra = g.add_additive_blend_with_mask(1 << ((i / 3) % 64), -0.5, root);
        if i % 7 == 0 {
            g.root = layer;
        }
        if i % 2 == 0 {
            g.add_target_to_mask_group(AnimationTargetId::from_iter(["Joint"]), (i % 64) as u32);
        }
        for j in 0..i % 9 {
            let parent = [root, layer, extra][(j + i) % 3];
            let id = g.add_clip_with_mask(
                clips[(i + j) % 5].clone(),
                (i * j) as u64,
                (i * j) as f32 * 0.0625,
                parent,
            );
            if j % 3 == 1 {
                g.add_edge(layer, id);
            }
            if j % 4 == 2 {
                assert!(g.remove_edge(parent, id));
            }
        }
        let mut bytes = String::new();
        g.save(&mut bytes).unwrap();
        out.write_all(&(bytes.len() as u32).to_le_bytes())?;
        out.write_all(bytes.as_bytes())?;
    }
    out.flush()
}
