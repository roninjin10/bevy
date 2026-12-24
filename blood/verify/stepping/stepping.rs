use bevy_ecs::{
    prelude::*,
    schedule::{NodeId, ScheduleLabel, Stepping},
    system::SystemState,
};
use std::io::{self, Write};

#[derive(ScheduleLabel, Clone, Debug, PartialEq, Eq, Hash)]
struct Update;

fn main() {
    let mut world = World::new();
    let mut schedule = Schedule::new(Update);
    schedule.add_systems((|| {}, || {}, || {}).chain());
    schedule.initialize(&mut world).unwrap();
    let nodes: Vec<_> = schedule
        .systems()
        .unwrap()
        .map(|(id, _)| NodeId::System(id))
        .collect();
    let mut state: SystemState<Option<ResMut<Stepping>>> = SystemState::new(&mut world);
    let mut output = Vec::new();
    for rules in 0..64 {
        for actions in 0..81 {
            let mut step = Stepping::new();
            step.add_schedule(Update).enable();
            for (index, &node) in nodes.iter().enumerate() {
                match (rules >> (2 * index)) & 3 {
                    1 => step.always_run_node(Update, node),
                    2 => step.never_run_node(Update, node),
                    3 => step.set_breakpoint_node(Update, node),
                    _ => continue,
                };
            }
            world.insert_resource(step);
            let mut sequence = actions;
            for _ in 0..4 {
                {
                    let mut step = world.resource_mut::<Stepping>();
                    match sequence % 3 {
                        1 => {
                            step.step_frame();
                        }
                        2 => {
                            step.continue_frame();
                        }
                        _ => {}
                    }
                    sequence /= 3;
                }
                Stepping::begin_frame(state.get_mut(&mut world).unwrap());
                let mut step = world.resource_mut::<Stepping>();
                for _ in 0..2 {
                    let skipped = step.skipped_systems(&schedule).unwrap();
                    let mask = skipped.ones().fold(0u8, |m, index| m | (1 << index));
                    let cursor = step.cursor().map_or(3, |(_, node)| {
                        nodes.iter().position(|&id| id == node).unwrap() as u8
                    });
                    output.push(mask | (cursor << 3));
                }
            }
        }
    }
    io::stdout().write_all(&output).unwrap();
}
