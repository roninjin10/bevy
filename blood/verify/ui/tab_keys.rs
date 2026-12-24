//! Execute Bevy's keyboard branch with four direct child headers.
use std::io::{self, Write};
type Entity = u8;
#[derive(Clone, Copy)]
enum KeyCode {
    ArrowLeft,
    ArrowUp,
    ArrowRight,
    ArrowDown,
    Home,
    End,
    Space,
    Enter,
    NumpadEnter,
    Tab,
}
#[derive(PartialEq)]
enum ControlOrientation {
    Horizontal,
    Vertical,
}
#[derive(PartialEq)]
enum TabActivation {
    Manual,
    Automatic,
}
#[derive(PartialEq)]
enum ButtonState {
    Pressed,
    Released,
}
enum FocusCause {
    Navigated,
}
struct TabList {
    orientation: ControlOrientation,
    activation: TabActivation,
}
struct Key {
    key_code: KeyCode,
    state: ButtonState,
    repeat: bool,
}
struct Input {
    input: Key,
    focused_entity: Entity,
}
impl Input {
    fn propagate(&mut self, enabled: bool) {
        assert!(!enabled);
    }
}
struct Tabs(u8);
impl Tabs {
    fn get(&self, id: Entity) -> Result<bool, ()> {
        Ok(self.0 & (1 << id) != 0)
    }
}
struct Selected(Option<Entity>);
struct Parent;
impl Parent {
    fn parent(&self) -> Entity {
        5
    }
}
struct Focus(Entity);
impl Focus {
    fn get(&self) -> Option<Entity> {
        Some(self.0)
    }
    fn set(&mut self, e: Entity, _: FocusCause) {
        self.0 = e;
    }
}
struct Visible(bool);
struct ValueChange<T> {
    source: Entity,
    value: T,
    is_final: bool,
}
struct Changes(Option<Entity>);
impl Changes {
    fn trigger(&mut self, event: ValueChange<Option<Entity>>) {
        assert_eq!(event.source, 5);
        assert!(self.0.is_none() && event.value.is_some() && event.is_final);
        self.0 = event.value;
    }
}
include!("../../.blood/reference/tab_keys.rs");

fn main() -> io::Result<()> {
    use KeyCode::*;
    let keys = [
        ArrowLeft,
        ArrowUp,
        ArrowRight,
        ArrowDown,
        Home,
        End,
        Space,
        Enter,
        NumpadEnter,
        Tab,
    ];
    let mut out = io::BufWriter::new(io::stdout().lock());
    for i in 0..61440usize {
        let start = (i / 16 % 4) as u8;
        let selection = (i / 64 % 6) as u8;
        let input = Input {
            focused_entity: start,
            input: Key {
                key_code: keys[i / 384 % 10],
                repeat: i / 3840 % 2 != 0,
                state: if i / 7680 % 2 == 0 {
                    ButtonState::Pressed
                } else {
                    ButtonState::Released
                },
            },
        };
        let list = TabList {
            orientation: if i / 15360 % 2 == 0 {
                ControlOrientation::Horizontal
            } else {
                ControlOrientation::Vertical
            },
            activation: if i / 30720 == 0 {
                TabActivation::Manual
            } else {
                TabActivation::Automatic
            },
        };
        let mut focus = Focus(start);
        let mut visible = Visible(false);
        let mut changes = Changes(None);
        navigate(
            input,
            list,
            Selected((selection != 5).then_some(selection)),
            Tabs((i % 16) as u8),
            &mut focus,
            &mut visible,
            &mut changes,
        );
        out.write_all(&[focus.0, visible.0 as u8, changes.0.unwrap_or(255)])?;
    }
    out.flush()
}
