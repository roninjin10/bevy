use bevy_ecs::prelude::*;

#[derive(EntityEvent)]
#[entity_event(propagate, auto_propagate)]
struct Pulse {
    entity: Entity,
    value: u32,
    trace: u64,
}

fn main() {
    for i in 0..256 {
        let mut w = World::new();
        let root = w.spawn_empty().id();
        let mid = w.spawn(ChildOf(root)).id();
        let leaf = w.spawn(ChildOf(mid)).id();
        let nodes = [root, mid, leaf];
        let targets = nodes
            .iter()
            .enumerate()
            .filter_map(|(j, &e)| (i & (1 << j) != 0).then_some(e))
            .collect::<Vec<_>>();
        let global = w
            .add_observer(move |mut event: On<Pulse>| {
                let target = event.entity;
                let pos = nodes.iter().position(|&e| e == target).unwrap() as u64;
                event.trace = event.trace * 10 + pos + 1;
                event.value += 1;
                if i & 8 != 0 && target == mid {
                    event.propagate(false);
                }
                if i & 16 != 0 && target == leaf {
                    event.propagate(false);
                }
            })
            .id();
        let local = w
            .spawn(
                Observer::new(move |mut event: On<Pulse>| {
                    let target = event.entity;
                    let pos = nodes.iter().position(|&e| e == target).unwrap() as u64;
                    event.trace = event.trace * 10 + pos + 4;
                    event.value = event.value * 2 + u32::from(event.get_propagate());
                    if i & 32 != 0 {
                        event.propagate(true);
                    }
                    if i & 64 != 0 && event.original_event_target() == leaf {
                        event.propagate(false);
                    }
                })
                .with_entities(if targets.is_empty() {
                    vec![mid]
                } else {
                    targets
                }),
            )
            .id();
        w.flush();
        for phase in 0..4 {
            match phase {
                1 => {
                    if i & 128 != 0 {
                        w.despawn(global);
                    } else {
                        w.despawn(leaf);
                    }
                }
                2 => {
                    w.despawn(mid);
                }
                3 => {
                    w.despawn(root);
                }
                _ => {}
            }
            w.flush();
            let mut event = Pulse {
                entity: if phase == 2 { root } else { leaf },
                value: 1,
                trace: 0,
            };
            w.trigger_ref(&mut event);
            println!(
                "{} {} {} {} {}",
                event.trace,
                event.value,
                nodes.iter().position(|&e| e == event.entity).unwrap(),
                w.entities().contains(global),
                w.entities().contains(local)
            );
        }
    }
}
