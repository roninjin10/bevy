use bevy_animation::{
    animated_field,
    animation_curves::BlendableCurve,
    graph::{BlendGraph, BlendGraphHandle, BlendNodeIndex},
    AnimatedBy, AnimationClip, AnimationPlayer, AnimationPlugin, AnimationTargetId,
};
use bevy_app::{App, TaskPoolPlugin};
use bevy_asset::{AssetPlugin, Assets};
use bevy_curve::{ConstantCurve, Interval};
use bevy_math::Vec3;
use bevy_time::Time;
use bevy_transform::components::Transform;
use std::io::{self, Write};
fn main() -> io::Result<()> {
    let mut out = io::BufWriter::new(io::stdout().lock());
    let mut app = App::new();
    app.add_plugins((
        TaskPoolPlugin::default(),
        AssetPlugin::default(),
        AnimationPlugin,
    ));
    app.insert_resource(Time::<()>::default());
    let targets = [
        AnimationTargetId::from_iter(["Left"]),
        AnimationTargetId::from_iter(["Right"]),
    ];
    let clips = (0..5)
        .map(|_| {
            app.world()
                .resource::<Assets<AnimationClip>>()
                .reserve_handle()
        })
        .collect::<Vec<_>>();
    let graphs = (0..3)
        .map(|_| {
            app.world()
                .resource::<Assets<BlendGraph>>()
                .reserve_handle()
        })
        .collect::<Vec<_>>();
    let mut actors = Vec::new();
    for graph in &graphs {
        let mut p = AnimationPlayer::default();
        for n in 1..=3 {
            p.play(BlendNodeIndex::new(n)).repeat();
        }
        let player = app
            .world_mut()
            .spawn((p, BlendGraphHandle(graph.clone())))
            .id();
        for target in targets {
            actors.push(
                app.world_mut()
                    .spawn((target, AnimatedBy(player), Transform::default()))
                    .id(),
            );
        }
    }
    for i in 0..256usize {
        if i < 3 || i % 5 == 0 {
            let mut graph = BlendGraph::new();
            let k = i % 3;
            for j in 0..3 {
                graph.add_clip_with_mask(
                    clips[(i + j) % 5].clone(),
                    if (i + j) % 4 == 0 { 1 } else { 0 },
                    (j + 1) as f32 * 0.25,
                    graph.root,
                );
            }
            graph.add_target_to_mask_group(targets[(i / 5) % 2], 0);
            app.world_mut()
                .resource_mut::<Assets<BlendGraph>>()
                .insert(graphs[k].id(), graph)
                .unwrap();
        } else if i % 17 == 0 {
            app.world_mut()
                .resource_mut::<Assets<BlendGraph>>()
                .remove(graphs[i % 3].id());
        }
        let index = (i * 3 + i / 7) % 5;
        if i % 7 == 0 {
            app.world_mut()
                .resource_mut::<Assets<AnimationClip>>()
                .remove(clips[index].id());
        } else if i % 4 != 0 {
            let mut clip = AnimationClip::default();
            for (j, target) in targets.into_iter().enumerate() {
                if (i + j) % 3 == 0 {
                    continue;
                }
                clip.add_curve_to_target(
                    target,
                    BlendableCurve::new(
                        animated_field!(Transform::translation),
                        ConstantCurve::new(Interval::UNIT, Vec3::splat((i * 3 + j) as f32 * 0.125)),
                    ),
                );
            }
            app.world_mut()
                .resource_mut::<Assets<AnimationClip>>()
                .insert(clips[index].id(), clip)
                .unwrap();
        }
        app.update();
        for actor in &actors {
            app.world_mut()
                .get_mut::<Transform>(*actor)
                .unwrap()
                .translation = Vec3::splat(-1.);
        }
        app.update();
        for actor in &actors {
            out.write_all(
                &app.world()
                    .get::<Transform>(*actor)
                    .unwrap()
                    .translation
                    .x
                    .to_le_bytes(),
            )?;
        }
    }
    out.flush()
}
