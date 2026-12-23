use bevy_camera::visibility::InheritedVisibility;
use bevy_ecs::{prelude::*, system::SystemState};
use bevy_input_focus::{
    Focusable, InputFocus,
    tab_navigation::{NavAction, TabGroup, TabIndex, TabNavigation, TabNavigationError},
};
use std::io::{self, Write};

fn main() -> io::Result<()> {
    let mut out = io::BufWriter::new(io::stdout().lock());
    for sample in 0..256u32 {
        let mut w = World::new();
        let ids = [(); 10].map(|_| w.spawn_empty().id());
        let group = |order, flag| TabGroup {
            order,
            modal: sample & flag != 0,
        };
        w.entity_mut(ids[0]).insert(group(0, 1));
        w.entity_mut(ids[1])
            .insert(group(if sample & 2 == 0 { -1 } else { 1 }, 4));
        w.entity_mut(ids[2]).insert(group(2, 8));
        for (i, parent) in [0, 3, 0, 1, 2, 2].into_iter().enumerate() {
            w.entity_mut(ids[i + 3]).insert(ChildOf(ids[parent]));
        }
        w.entity_mut(ids[2])
            .insert(ChildOf(ids[if sample & 16 != 0 { 3 } else { 0 }]));
        w.entity_mut(ids[3]).insert(Focusable);
        if sample & 32 != 0 {
            w.entity_mut(ids[3]).insert(InheritedVisibility::HIDDEN);
        }
        w.entity_mut(ids[4])
            .insert(TabIndex(if sample & 64 == 0 { 0 } else { -1 }));
        w.entity_mut(ids[5]).insert(TabIndex(1));
        if sample & 128 != 0 {
            w.entity_mut(ids[5]).remove::<Focusable>();
        }
        w.entity_mut(ids[6]).insert(TabIndex(3));
        w.entity_mut(ids[7]).insert(TabIndex(2));
        w.entity_mut(ids[8]).insert(TabIndex(1));
        w.entity_mut(ids[9]).insert(Focusable);
        let mut state = SystemState::<TabNavigation>::new(&mut w);
        let nav = state.get(&w).unwrap();
        let slot = |id| ids.iter().position(|e| *e == id).unwrap() as u8;
        for index in 0..21 {
            for action in [
                NavAction::Next,
                NavAction::Previous,
                NavAction::First,
                NavAction::Last,
            ] {
                let result = match index {
                    0 => nav.navigate(&InputFocus::default(), action),
                    1..=10 => nav.navigate(&InputFocus::from_entity(ids[index - 1]), action),
                    _ => nav.initialize(ids[index - 11], action),
                };
                let byte = match result {
                    Ok(id) => slot(id),
                    Err(TabNavigationError::NoTabGroups) => 10,
                    Err(TabNavigationError::NoFocusableEntities) => 11,
                    Err(TabNavigationError::FailedToNavigateToNextFocusableEntity) => 12,
                    Err(TabNavigationError::NoTabGroupForCurrentFocus {
                        previous_focus,
                        new_focus,
                    }) => {
                        assert_eq!(previous_focus, ids[index - 1]);
                        20 + slot(new_focus)
                    }
                };
                out.write_all(&[byte])?;
            }
        }
    }
    out.flush()
}
