use bevy_animation::{
    advance_animations,
    graph::{BlendGraph, BlendGraphHandle, BlendNodeIndex},
    transition::{advance_transitions, expire_completed_transitions, AnimationTransitions},
    AnimationClip, AnimationPlayer, RepeatAnimation,
};
use bevy_asset::{Assets, Handle};
use bevy_ecs::{prelude::*, system::RunSystemOnce};
use bevy_time::Time;
use std::{
    io::{self, Write},
    time::Duration,
};

fn main() -> io::Result<()> {
    let mut out = io::BufWriter::new(io::stdout().lock());
    let mut clips = Assets::<AnimationClip>::default();
    let mut graphs = Assets::<BlendGraph>::default();
    let mut graph = BlendGraph::new();
    let mut nodes = vec![graph.root];
    for duration in [0., 0.25, 1.125, 3.5] {
        let mut clip = AnimationClip::default();
        clip.set_duration(duration);
        nodes.push(graph.add_clip(clips.add(clip), 1., graph.root));
    }
    nodes.push(graph.add_clip(Handle::default(), 1., graph.root));
    nodes.push(graph.add_additive_blend(0.75, graph.root));
    nodes.push(BlendNodeIndex::new(99));
    let handle = graphs.add(graph);
    let mut w = World::new();
    w.insert_resource(Time::<()>::default());
    w.insert_resource(clips);
    w.insert_resource(graphs);
    let entity = w
        .spawn((
            AnimationPlayer::default(),
            AnimationTransitions::new(),
            BlendGraphHandle(handle),
        ))
        .id();
    for i in 0..2048usize {
        let mut q = w.query::<(&mut AnimationPlayer, &mut AnimationTransitions)>();
        let (mut p, mut t) = q.get_mut(&mut w, entity).unwrap();
        let node = nodes[(i * 17 + i / 9 + i / 43) % 8];
        let fraction = (i % 19) as f32 * 0.125 - 0.25;
        match (i * 7 + i / 13) % 29 {
            0 => {
                p.start(node)
                    .set_seek_time(fraction)
                    .set_repeat(RepeatAnimation::Count((i % 4) as u32));
            }
            1 => {
                p.play(node).repeat().set_speed(-1.5);
            }
            2 => {
                p.play(node).pause();
            }
            3 => {
                p.resume_all();
            }
            4 => {
                p.play(node).set_weight(fraction);
            }
            5 => {
                p.play(node).seek_to(fraction);
            }
            6 => {
                p.rewind_all();
            }
            7 => {
                p.play(node).set_speed(0.);
            }
            8 => {
                p.stop(node);
            }
            9 => {
                p.adjust_speeds(-0.5);
            }
            10 => {
                p.seek_all_by(fraction);
            }
            11 => {
                p.start(node)
                    .set_speed(2.)
                    .set_repeat(RepeatAnimation::Never);
            }
            12 => {
                p.pause_all();
            }
            13 => {
                p.play(node).resume();
            }
            14 => {
                p.play(node).rewind();
            }
            15 => {
                p.play(node).replay();
            }
            16 if i % 5 == 0 => {
                p.stop_all();
            }
            17..=22 => {
                t.play(&mut p, node, Duration::from_millis((i % 7) as u64 * 125))
                    .repeat();
            }
            _ => {
                p.play(node);
            }
        }
        w.resource_mut::<Time>().advance_by(Duration::from_millis(
            [0, 16, 83, 125, 250, 1000, 3500][i % 7],
        ));
        w.run_system_once(advance_transitions).unwrap();
        w.run_system_once(advance_animations).unwrap();
        if i % 4 != 0 {
            w.run_system_once(expire_completed_transitions).unwrap();
        }
        let p = w.get::<AnimationPlayer>(entity).unwrap();
        let t = w.get::<AnimationTransitions>(entity).unwrap();
        out.write_all(&[
            t.get_main_animation().map_or(255, |n| n.index() as u8),
            p.all_finished() as u8,
            p.all_finished_and_applied() as u8,
            p.any_just_completed() as u8,
            p.all_paused() as u8,
        ])?;
        for node in &nodes {
            let Some(a) = p.animation(*node) else {
                out.write_all(&[0])?;
                continue;
            };
            out.write_all(&[
                1,
                a.is_paused() as u8,
                a.is_finished() as u8,
                a.is_finished_and_applied() as u8,
                a.just_completed() as u8,
                a.is_playback_reversed() as u8,
                match a.repeat_mode() {
                    RepeatAnimation::Never => 254,
                    RepeatAnimation::Forever => 255,
                    RepeatAnimation::Count(n) => n as u8,
                },
            ])?;
            for x in [
                a.elapsed(),
                a.seek_time(),
                a.speed(),
                a.weight(),
                a.last_seek_time().unwrap_or(-100000.),
            ] {
                out.write_all(&x.to_le_bytes())?;
            }
            out.write_all(&a.completions().to_le_bytes())?;
        }
    }
    out.flush()
}
