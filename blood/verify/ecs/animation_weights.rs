use bevy_animation::{
    animation_curves::WeightsCurve,
    gltf_curves::{WideCubicKeyframeCurve, WideLinearKeyframeCurve, WideSteppedKeyframeCurve},
    graph::{BlendGraph, BlendGraphHandle},
    AnimatedBy, AnimationClip, AnimationPlayer, AnimationPlugin, AnimationTargetId,
};
use bevy_app::{App, TaskPoolPlugin};
use bevy_asset::{AssetPlugin, Assets};
use bevy_mesh::morph::MorphWeights;
use bevy_time::Time;
use std::{
    io::{self, Write},
    time::Duration,
};
fn main() -> io::Result<()> {
    let mut out = io::BufWriter::new(io::stdout().lock());
    let mut app = App::new();
    app.add_plugins((
        TaskPoolPlugin::default(),
        AssetPlugin::default(),
        AnimationPlugin,
    ));
    app.insert_resource(Time::<()>::default());
    let target = AnimationTargetId::from_iter(["Root", "Body"]);
    let player = app.world_mut().spawn(AnimationPlayer::default()).id();
    let actor = app.world_mut().spawn((target, AnimatedBy(player))).id();
    for i in 0..128usize {
        let width = 1 + i % 12;
        let size = if i % 3 == 0 {
            width + 2
        } else if i % 3 == 1 {
            width - 1
        } else {
            width
        };
        let mut graph = BlendGraph::new();
        let root = graph.root;
        let a = graph.add_additive_blend((i % 5) as f32 * 0.25, root);
        let b = graph.add_blend(0.75, root);
        let mut p = AnimationPlayer::default();
        for j in 0..6usize {
            let times = [0., 0.5, 1.25];
            let f = |k: usize| ((i * 13 + j * 17 + k * 31) % 127) as f32 / 64. - 0.5;
            let mut clip = AnimationClip::default();
            match j % 3 {
                0 => clip.add_curve_to_target(
                    target,
                    WeightsCurve(
                        WideLinearKeyframeCurve::new(times, (0..3 * width).map(f)).unwrap(),
                    ),
                ),
                1 => clip.add_curve_to_target(
                    target,
                    WeightsCurve(
                        WideSteppedKeyframeCurve::new(times, (0..3 * width).map(f)).unwrap(),
                    ),
                ),
                _ => clip.add_curve_to_target(
                    target,
                    WeightsCurve(
                        WideCubicKeyframeCurve::new(times, (0..9 * width).map(f)).unwrap(),
                    ),
                ),
            }
            let h = app
                .world_mut()
                .resource_mut::<Assets<AnimationClip>>()
                .add(clip);
            let node = graph.add_clip(
                h,
                ((i + j) % 6) as f32 * 0.25,
                if j % 2 == 0 { a } else { b },
            );
            if i % 17 != 0 {
                let active = p
                    .play(node)
                    .repeat()
                    .set_weight(((i + 3 * j) % 5) as f32 * 0.25);
                if (i + j) % 7 == 0 {
                    active.pause();
                }
            }
        }
        let handle = app
            .world_mut()
            .resource_mut::<Assets<BlendGraph>>()
            .add(graph);
        app.world_mut()
            .entity_mut(player)
            .insert((BlendGraphHandle(handle), AnimationPlayer::default()));
        app.world_mut()
            .entity_mut(actor)
            .insert(MorphWeights::new(vec![-1.; size], None).unwrap());
        app.update();
        app.world_mut().entity_mut(player).insert(p);
        for _ in 0..16 {
            app.world_mut()
                .resource_mut::<Time>()
                .advance_by(Duration::from_millis(125));
            app.update();
            for weight in app.world().get::<MorphWeights>(actor).unwrap().weights() {
                out.write_all(&weight.to_le_bytes())?;
            }
        }
    }
    out.flush()
}
