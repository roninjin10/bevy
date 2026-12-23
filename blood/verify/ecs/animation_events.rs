use bevy_animation::{
    graph::{BlendGraph, BlendGraphHandle},
    AnimatedBy, AnimationClip, AnimationPlayer, AnimationPlugin, AnimationTargetId,
    RepeatAnimation,
};
use bevy_app::{App, TaskPoolPlugin};
use bevy_asset::{AssetPlugin, Assets};
use bevy_time::Time;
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
    let target = AnimationTargetId::from_iter(["Root", "Jaw"]);
    let mut clip = AnimationClip::default();
    let log = Arc::new(Mutex::new(Vec::new()));
    let player = app.world_mut().spawn(AnimationPlayer::default()).id();
    let joint = app.world_mut().spawn((target, AnimatedBy(player))).id();
    for (n, time) in [
        0.25, 1., 0., 0.25, 0.75, 0.25, 0., 0.5, 1., 0.125, 0.875, 0.5,
    ]
    .into_iter()
    .enumerate()
    {
        let a = log.clone();
        clip.add_event_fn(time, move |_, id, t, w| {
            assert_eq!(id, player);
            a.lock().unwrap().push((n as u8, t, w));
        });
        let b = log.clone();
        clip.add_event_fn_to_target(target, time, move |_, id, t, w| {
            assert_eq!(id, joint);
            b.lock().unwrap().push((n as u8 + 16, t, w));
        });
    }
    let handle = app
        .world_mut()
        .resource_mut::<Assets<AnimationClip>>()
        .add(clip);
    let (graph, index) = BlendGraph::from_clip(handle);
    let h = app
        .world_mut()
        .resource_mut::<Assets<BlendGraph>>()
        .add(graph);
    app.world_mut()
        .entity_mut(player)
        .insert(BlendGraphHandle(h));
    app.update();
    app.update();
    for i in 0..1024usize {
        let mut p = app.world_mut().get_mut::<AnimationPlayer>(player).unwrap();
        let active = p.play(index);
        if i % 16 == 0 {
            active.replay();
            let reversed = (i / 16) % 2 == 1;
            active
                .set_seek_time(if reversed { 1. } else { 0. })
                .set_speed(if reversed { -1. } else { 1. });
            active.set_repeat(match (i / 32) % 3 {
                0 => RepeatAnimation::Never,
                1 => RepeatAnimation::Count(2),
                _ => RepeatAnimation::Forever,
            });
        }
        if i % 13 == 2 {
            active.pause();
        } else {
            active.resume();
        }
        active.set_weight((i % 5) as f32 * 0.25);
        app.world_mut()
            .resource_mut::<Time>()
            .advance_by(Duration::from_millis(
                [0, 125, 250, 375, 500, 1000, 1500][(i + i / 16) % 7],
            ));
        app.update();
        let mut events = log.lock().unwrap();
        out.write_all(&[events.len() as u8])?;
        for (code, time, weight) in events.drain(..) {
            out.write_all(&[code])?;
            out.write_all(&time.to_le_bytes())?;
            out.write_all(&weight.to_le_bytes())?;
        }
    }
    out.flush()
}
