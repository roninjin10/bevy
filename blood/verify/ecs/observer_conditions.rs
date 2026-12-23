use bevy_ecs::{prelude::*, system::SystemChangeTick};
use std::{fmt::Write, sync::Mutex};

#[derive(Component)]
struct Counter(u32);
#[derive(Resource)]
struct Frame(u32);
#[derive(Resource, Default)]
struct Trace(Mutex<[String; 2]>);
#[derive(EntityEvent)]
#[entity_event(propagate, auto_propagate)]
struct Ping {
    entity: Entity,
    value: u32,
}

fn record(code: u32, t: SystemChangeTick, q: Query<Ref<Counter>>, log: Res<Trace>, n: u32) {
    let v = q.single().unwrap();
    write!(
        log.0.lock().unwrap()[usize::from(code >= 4)],
        " {code}:{n}:{}:{}:{}:{}:{}",
        t.last_run().get(),
        t.this_run().get(),
        v.0,
        v.is_added() as u32,
        v.is_changed() as u32
    )
    .unwrap();
}
fn check<const CODE: u32>(
    time: SystemChangeTick,
    q: Query<Ref<Counter>>,
    log: Res<Trace>,
    f: Res<Frame>,
    mut count: Local<u32>,
) -> bool {
    *count += 1;
    record(CODE, time, q, log, *count);
    f.0 & (1 << CODE) == 0 && (CODE != 2 || *count % 3 != 2)
}
fn fire<const CODE: u32>(
    mut event: On<Ping>,
    time: SystemChangeTick,
    q: Query<Ref<Counter>>,
    log: Res<Trace>,
    f: Res<Frame>,
    mut count: Local<u32>,
) {
    *count += 1;
    record(CODE, time, q, log, *count);
    event.value = event.value * 10 + CODE;
    if CODE == 5 && f.0 & 16 != 0 {
        event.propagate(false);
    }
}
fn main() {
    let mut w = World::new();
    w.init_resource::<Trace>();
    w.insert_resource(Frame(0));
    let root = w.spawn_empty().id();
    let child = w.spawn(ChildOf(root)).id();
    let row = w.spawn(Counter(1)).id();
    w.spawn(
        Observer::new(fire::<4>)
            .run_if(check::<0>)
            .run_if(check::<1>),
    );
    w.spawn(
        Observer::new(fire::<5>)
            .with_entities([root, child])
            .run_if(check::<2>)
            .run_if(check::<3>),
    );
    w.flush();
    for i in 0..512 {
        w.resource_mut::<Frame>().0 = i;
        if i % 7 < 3 {
            w.get_mut::<Counter>(row).unwrap().0 += 1;
        }
        if i % 5 != 2 {
            w.clear_trackers();
        }
        let mut event = Ping {
            entity: if i & 32 == 0 { child } else { root },
            value: 0,
        };
        w.trigger_ref(&mut event);
        let text = std::mem::take(&mut *w.resource::<Trace>().0.lock().unwrap());
        println!(
            "{} {} {} {}{}",
            event.value,
            event.entity == root,
            w.last_change_tick().get(),
            w.read_change_tick().get(),
            text.concat()
        );
    }
}
