use bevy_animation::{animated_field, animation_curves::BlendableCurve};
use bevy_animation::{
    graph::{BlendGraph, BlendGraphHandle},
    AnimatedBy, AnimationClip, AnimationPlayer, AnimationPlugin, AnimationTargetId,
};
use bevy_app::{App, TaskPoolPlugin};
use bevy_asset::{AssetPlugin, Assets, Handle};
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
    let other = AnimationTargetId::from_iter(["Root", "Other"]);
    let log = Arc::new(Mutex::new(Vec::new()));
    let player = app.world_mut().spawn(AnimationPlayer::default()).id();
    let joint = app
        .world_mut()
        .spawn((target, AnimatedBy(player), Transform::default()))
        .id();
    let mut clips = Vec::new();
    for j in 0..12u8 {
        let mut clip = AnimationClip::default();
        let events = log.clone();
        clip.add_event_fn_to_target(
            if j % 5 == 4 { other } else { target },
            0.,
            move |_, id, t, w| {
                assert_eq!(id, joint);
                assert_eq!(t, 0.);
                events.lock().unwrap().push((j, w));
            },
        );
        if j % 3 != 1 {
            let v = Vec3::new(j as f32 - 2.5, (j * j) as f32 * 0.0625, 1.);
            clip.add_curve_to_target(
                if j % 5 == 4 { other } else { target },
                BlendableCurve::new(
                    animated_field!(Transform::translation),
                    ConstantCurve::new(Interval::EVERYWHERE, v),
                ),
            );
        }
        clip.set_duration(1.);
        clips.push(
            app.world_mut()
                .resource_mut::<Assets<AnimationClip>>()
                .add(clip),
        );
    }
    for i in 0..512usize {
        let mut graph = BlendGraph::new();
        let root = graph.root;
        let a = graph.add_blend_with_mask((i % 4) as u64, 0.5, root);
        let b = graph.add_additive_blend_with_mask(((i >> 2) % 4) as u64, 2., root);
        let c = graph.add_blend_with_mask(((i >> 4) % 4) as u64, 1., a);
        graph.add_target_to_mask_group(target, ((i / 7) % 4) as u32);
        if i % 11 == 0 {
            graph.add_target_to_mask_group(target, 63);
        }
        if i % 13 == 0 {
            graph[c].add_mask_group(63);
        }
        if i % 17 == 0 {
            graph.add_edge(b, c);
        }
        if i % 19 == 0 {
            assert!(graph.remove_edge(root, a));
        }
        let mut p = AnimationPlayer::default();
        for (j, h) in clips.iter().enumerate() {
            let parent = [a, b, c, root][(i + j) % 4];
            let mask = if (i + j) % 5 == 0 {
                1 << ((i + j) % 4)
            } else {
                0
            };
            let clip = if (i + j) % 17 == 0 {
                Handle::default()
            } else {
                h.clone()
            };
            let node = graph.add_clip_with_mask(clip, mask, ((i + j) % 8) as f32 * 0.125, parent);
            if (i + j) % 9 == 0 {
                graph.add_edge(b, node);
            }
            if (i + j) % 7 != 0 {
                let active = p.play(node).set_weight(((i + 3 * j) % 6) as f32 * 0.25);
                if (i + j) % 11 == 0 {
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
        app.update();
        app.world_mut()
            .entity_mut(joint)
            .insert(Transform::from_translation(Vec3::splat(-99.)));
        app.world_mut().entity_mut(player).insert(p);
        app.world_mut()
            .resource_mut::<Time>()
            .advance_by(Duration::from_millis(125));
        app.update();
        for component in app
            .world()
            .get::<Transform>(joint)
            .unwrap()
            .translation
            .to_array()
        {
            out.write_all(&component.to_le_bytes())?;
        }
        let mut events = log.lock().unwrap();
        out.write_all(&[events.len() as u8])?;
        for (code, w) in events.drain(..) {
            out.write_all(&[code])?;
            out.write_all(&w.to_le_bytes())?;
        }
    }
    out.flush()
}
