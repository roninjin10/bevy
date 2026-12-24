//! Compare every parent layout, popup layout and relevant key. The generator retains
//! Bevy's guard order and replaces side effects with discriminants in the output.
use std::io::{self, Write};
#[derive(Clone, Copy, PartialEq)]
enum KeyCode {
    ArrowUp,
    ArrowDown,
    ArrowLeft,
    ArrowRight,
    Home,
    End,
    Escape,
    Enter,
    Space,
    Tab,
}
enum NavAction {
    Previous = 3,
    Next,
    First,
    Last,
}
struct MenuPopup {
    layout: MenuLayout,
}
include!("../../.blood/reference/menu_keys.rs");
fn main() -> io::Result<()> {
    use KeyCode::*;
    use MenuLayout::*;
    let mut out = io::BufWriter::new(io::stdout().lock());
    for layout in [Column, Row, Grid] {
        for parent in [None, Some(Column), Some(Row), Some(Grid)] {
            for key in [
                ArrowUp, ArrowDown, ArrowLeft, ArrowRight, Home, End, Escape, Enter, Space, Tab,
            ] {
                out.write_all(&[
                    (open_key(&layout) == Some(key)) as u8,
                    (close_key(&layout) == Some(key)) as u8,
                    popup_key(MenuPopup { layout }, parent, key),
                ])?;
            }
        }
    }
    out.flush()
}
