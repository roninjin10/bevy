//! Feed the original Bevy keyboard decision code a sequence of descendants.
//! Record the emitted selection, active descendant and scrolling commands.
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
enum ButtonState {
    Pressed,
    Released,
}
struct Key {
    state: ButtonState,
    repeat: bool,
    key_code: KeyCode,
}
#[derive(Clone, Copy)]
struct ActiveDescendant(Option<Entity>);
struct Visible(bool);
struct ValueChange<T> {
    source: Entity,
    value: T,
    is_final: bool,
}
struct ReselectListRow {
    source: Entity,
    row: Entity,
}
enum ScrollIntoViewContainer {
    Nearest,
}
struct ScrollIntoView {
    entity: Entity,
    container: ScrollIntoViewContainer,
}
struct Changes {
    active: ActiveDescendant,
    event: u8,
    reveal: u8,
}
impl Changes {
    fn trigger(&mut self, e: impl Record) {
        e.record(self)
    }
    fn entity(&mut self, id: Entity) -> &mut Self {
        assert_eq!(id, 9);
        self
    }
    fn insert(&mut self, row: ActiveDescendant) {
        self.active = row;
    }
}
trait Record {
    fn record(self, out: &mut Changes);
}
impl Record for ValueChange<Entity> {
    fn record(self, out: &mut Changes) {
        assert!(self.is_final && self.source == 9);
        out.event = self.value;
    }
}
impl Record for ReselectListRow {
    fn record(self, out: &mut Changes) {
        assert_eq!(self.source, 9);
        out.event = self.row + 4;
    }
}
impl Record for ScrollIntoView {
    fn record(self, out: &mut Changes) {
        assert!(matches!(self.container, ScrollIntoViewContainer::Nearest));
        out.reveal = self.entity;
    }
}
include!("../../.blood/reference/listbox.rs");
fn main() -> io::Result<()> {
    use KeyCode::*;
    let mut out = io::BufWriter::new(io::stdout().lock());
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
    for i in 0..61440usize {
        let rows: Vec<_> = (0..4)
            .map(|j| (j as u8, i & (16 << j) != 0, i & (1 << j) != 0))
            .collect();
        let active = ActiveDescendant(match i / 10240 {
            0 => None,
            n => Some((n - 1) as u8),
        });
        let event = Key {
            key_code: keys[i / 256 % 10],
            repeat: i / 2560 % 2 != 0,
            state: if i / 5120 % 2 == 0 {
                ButtonState::Pressed
            } else {
                ButtonState::Released
            },
        };
        let mut visible = Visible(false);
        let mut changes = Changes {
            active,
            event: 255,
            reveal: 255,
        };
        navigate(&event, &rows, active, &mut visible, &mut changes);
        out.write_all(&[
            changes.active.0.unwrap_or(255),
            visible.0 as u8,
            changes.event,
            changes.reveal,
        ])?;
    }
    out.flush()
}
