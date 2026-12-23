use bevy_animation::{
    AnimatedBy, AnimationClip, AnimationPlayer, AnimationPlugin, AnimationTargetId, animated_field,
    animation_curves::{BlendableCurve, BlendableKeyframeCurve, WeightsCurve},
    blendable::interpolate_with_cubic_bezier,
    gltf_curves::{SteppedKeyframeCurve, WideLinearKeyframeCurve},
    graph::{BlendGraph, BlendGraphHandle},
};
use bevy_app::{App, TaskPoolPlugin};
use bevy_asset::{AssetPlugin, Assets};
use bevy_math::{Quat, Vec3};
use bevy_mesh::morph::MorphWeights;
use bevy_time::Time;
use bevy_transform::components::Transform;
use std::{
    io::{self, Write},
    time::Duration,
};

fn rotation(i: usize) -> Quat {
    match i % 7 {
        0 => Quat::IDENTITY,
        1 => Quat::from_xyzw(1., 0., 0., 0.),
        2 => Quat::from_xyzw(0., 1., 0., 0.),
        3 => Quat::from_xyzw(0., 0., 1., 0.),
        4 => Quat::from_xyzw(0.5, 0.5, 0.5, 0.5),
        5 => Quat::from_xyzw(-0.5, 0.5, -0.5, 0.5),
        _ => -Quat::IDENTITY,
    }
}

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
        let mut graph = BlendGraph::new();
        let layer = graph.add_additive_blend(0.75, graph.root);
        let ordinary = graph.add_blend(1., graph.root);
        let mut p = AnimationPlayer::default();
        for j in 0..6usize {
            let k = 5 * i + j;
            let f = |n: usize| ((k * 31 + n * 43) % 197) as f32 / 64. - 1.;
            let mut clip = AnimationClip::default();
            let times = [0., 0.5, 1.25];
            if k % 4 != 0 {
                let keys = times
                    .into_iter()
                    .enumerate()
                    .map(|(n, t)| (t, Vec3::new(f(n), f(n + 1), f(n + 2))));
                clip.add_curve_to_target(
                    target,
                    BlendableCurve::new(
                        animated_field!(Transform::translation),
                        BlendableKeyframeCurve::new(keys).unwrap(),
                    ),
                );
            }
            if k % 5 != 0 {
                let keys = times
                    .into_iter()
                    .enumerate()
                    .map(|(n, t)| (t, rotation(k + n)));
                clip.add_curve_to_target(
                    target,
                    BlendableCurve::new(
                        animated_field!(Transform::rotation),
                        BlendableKeyframeCurve::new(keys).unwrap(),
                    ),
                );
            }
            if k % 3 != 0 {
                let keys = times
                    .into_iter()
                    .enumerate()
                    .map(|(n, t)| (t, Vec3::splat(f(n))));
                clip.add_curve_to_target(
                    target,
                    BlendableCurve::new(
                        animated_field!(Transform::scale),
                        SteppedKeyframeCurve::new(keys).unwrap(),
                    ),
                );
            }
            clip.add_curve_to_target(
                target,
                WeightsCurve(WideLinearKeyframeCurve::new(times, (0..6).map(f)).unwrap()),
            );
            let time = j as f32 * 0.5 - 0.75;
            let v = clip
                .sample_clamped(animated_field!(Transform::translation), target, time)
                .unwrap_or(Vec3::splat(-9.));
            for x in v.to_array() {
                out.write_all(&x.to_le_bytes())?;
            }
            let handle = app
                .world_mut()
                .resource_mut::<Assets<AnimationClip>>()
                .add(clip);
            let node = graph.add_clip(
                handle,
                (1 + k % 4) as f32 * 0.25,
                if j % 2 == 0 { layer } else { ordinary },
            );
            if i % 11 != 0 {
                let active = p
                    .play(node)
                    .repeat()
                    .set_weight(((i + 3 * j) % 5) as f32 * 0.25);
                if k % 7 == 0 {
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
        app.world_mut().entity_mut(actor).insert((
            Transform::default(),
            MorphWeights::new(vec![-1.; 3], None).unwrap(),
        ));
        app.update();
        app.world_mut().entity_mut(player).insert(p);
        for frame in 0..16 {
            app.world_mut()
                .resource_mut::<Time>()
                .advance_by(Duration::from_millis(125));
            app.update();
            let pose = app.world().get::<Transform>(actor).unwrap();
            let weights = app.world().get::<MorphWeights>(actor).unwrap().weights();
            let q = interpolate_with_cubic_bezier(
                &rotation(i),
                &rotation(i + 1),
                &rotation(i + 2),
                &rotation(i + 3),
                frame as f32 * 0.125 - 0.25,
                (i % 9) as f32 * 0.25,
            );
            for v in pose
                .translation
                .to_array()
                .into_iter()
                .chain(pose.rotation.to_array())
                .chain(pose.scale.to_array())
                .chain(weights.iter().copied())
                .chain(q.to_array())
            {
                out.write_all(&v.to_le_bytes())?;
            }
        }
    }
    out.flush()
}
