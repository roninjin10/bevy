use bevy_app::App;
use bevy_ecs::prelude::*;
use bevy_input_focus::{FocusCause, FocusGained, FocusLost, InputFocus, InputFocusPlugin};
use std::io::{self, Write};

#[derive(Default, Resource)]
struct Events(Vec<(Entity, u8)>);

fn main() -> io::Result<()> {
    let mut app = App::new();
    app.add_plugins(InputFocusPlugin)
        .init_resource::<Events>()
        .add_observer(|ev: On<FocusGained>, mut events: ResMut<Events>| {
            let cause = match ev.cause {
                FocusCause::Auto => 1,
                FocusCause::Pressed => 2,
                FocusCause::Navigated => 3,
            };
            events.0.push((ev.entity, cause));
        })
        .add_observer(|ev: On<FocusLost>, mut events: ResMut<Events>| {
            events.0.push((ev.entity, 0))
        });
    app.update();
    let ids = [0, 1, 2].map(|_| app.world_mut().spawn_empty().id());
    let slot = |id| ids.iter().position(|e| *e == id).unwrap() as u8;
    let causes = [FocusCause::Auto, FocusCause::Pressed, FocusCause::Navigated];
    let mut out = io::BufWriter::new(io::stdout().lock());
    for case in 0..4096usize {
        app.insert_resource(InputFocus::default());
        let mut digits = case;
        for frame in 0..2 {
            let mut focus = app.world_mut().resource_mut::<InputFocus>();
            for i in 0..3 {
                match digits % 4 {
                    0 => focus.clear(),
                    n => focus.set(ids[n - 1], causes[(case + frame + i) % 3]),
                }
                digits /= 4;
            }
            let mut bytes = [0u8; 8];
            bytes[0] = focus.get().map(|id| slot(id) + 1).unwrap_or(0);
            app.update();
            let mut log = app.world_mut().resource_mut::<Events>();
            bytes[1] = log.0.len().try_into().unwrap();
            for (index, (id, event)) in log.0.drain(..).enumerate() {
                bytes[index + 2] = 1 + slot(id) * 4 + event;
            }
            out.write_all(&bytes)?;
        }
    }
    out.flush()
}
