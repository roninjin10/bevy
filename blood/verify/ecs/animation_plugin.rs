use bevy_animation::{
    animated_field,
    animation_curves::BlendableCurve,
    graph::{BlendGraph, BlendGraphHandle},
    transition::AnimationTransitions,
    AnimatedBy, AnimationClip, AnimationPlayer, AnimationPlugin, AnimationTargetId,
};
use bevy_app::{App, TaskPoolPlugin};
use bevy_asset::{AssetPlugin, Assets};
use bevy_curve::{ConstantCurve, Interval};
use bevy_math::Vec3;
use bevy_time::Time;
use bevy_transform::components::Transform;
use std::{
    io::{self, Write},
    sync::{Arc, Mutex},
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
    let target = AnimationTargetId::from_iter(["Root", "Joint"]);
    let player = app
        .world_mut()
        .spawn((AnimationPlayer::default(), AnimationTransitions::new()))
        .id();
    let joint = app
        .world_mut()
        .spawn((target, AnimatedBy(player), Transform::default()))
        .id();
    let events = Arc::new(Mutex::new([0u8; 6]));
    let mut graph = BlendGraph::new();
    let mut nodes = Vec::new();
    for j in 0..3usize {
        let mut clip = AnimationClip::default();
        clip.add_curve_to_target(
            target,
            BlendableCurve::new(
                animated_field!(Transform::translation),
                ConstantCurve::new(Interval::UNIT, Vec3::splat(j as f32 * 2.5 - 1.)),
            ),
        );
        for t in [0., 0.25, 0.75, 1.] {
            let log = events.clone();
            clip.add_event_fn(t, move |_, id, _, _| {
                assert_eq!(id, player);
                log.lock().unwrap()[j] += 1;
            });
            let log = events.clone();
            clip.add_event_fn_to_target(target, t, move |_, id, _, _| {
                assert_eq!(id, joint);
                log.lock().unwrap()[3 + j] += 1;
            });
        }
        let h = app
            .world_mut()
            .resource_mut::<Assets<AnimationClip>>()
            .add(clip);
        nodes.push(graph.add_clip(h, (j + 1) as f32 * 0.25, graph.root));
    }
    let graph = app
        .world_mut()
        .resource_mut::<Assets<BlendGraph>>()
        .add(graph);
    app.world_mut()
        .entity_mut(player)
        .insert(BlendGraphHandle(graph));
    app.update();
    app.update();
    for i in 0..512usize {
        if i % 5 == 0 {
            let w = app.world_mut();
            let (mut p, mut t) = w
                .query::<(&mut AnimationPlayer, &mut AnimationTransitions)>()
                .get_mut(w, player)
                .unwrap();
            t.play(
                &mut p,
                nodes[(i / 5) % 3],
                Duration::from_millis(i as u64 % 11 * 125),
            )
            .repeat()
            .set_speed(if i % 4 == 0 { -1. } else { 1. });
        }
        app.world_mut()
            .resource_mut::<Time>()
            .advance_by(Duration::from_millis([0, 125, 250, 375][i % 4]));
        app.update();
        out.write_all(
            &app.world()
                .get::<Transform>(joint)
                .unwrap()
                .translation
                .x
                .to_le_bytes(),
        )?;
        let p = app.world().get::<AnimationPlayer>(player).unwrap();
        for &node in &nodes {
            out.write_all(&[p.is_playing_animation(node) as u8])?;
        }
        let mut log = events.lock().unwrap();
        out.write_all(&*log)?;
        *log = [0; 6];
    }
    out.flush()
}
