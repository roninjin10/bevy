//! Token names selected by the pinned Feathers style systems. Keep aliases
//! distinct even when they currently map to the same semantic color.
use std::io::{self, Write};
#[derive(Clone, Copy)]
struct ThemeToken(&'static str);
impl ThemeToken {
    const fn new_static(s: &'static str) -> Self {
        Self(s)
    }
}
include!("../../.blood/reference/controls.rs");

fn main() -> io::Result<()> {
    let mut out = Vec::new();
    let mut push = |token: ThemeToken| {
        out.push(u8::try_from(token.0.len()).unwrap());
        out.extend(token.0.as_bytes());
    };
    for mask in 0..32 {
        let (d, c, p, h, a) = (
            mask & 1 != 0,
            mask & 2 != 0,
            mask & 4 != 0,
            mask & 8 != 0,
            mask & 16 != 0,
        );
        if !a && !c {
            for variant in [
                ButtonVariant::Normal,
                ButtonVariant::Primary,
                ButtonVariant::Plain,
            ] {
                button(variant, d, p, h).into_iter().for_each(&mut push);
            }
            slider(d, p, h).into_iter().for_each(&mut push);
        }
        checkbox(d, c, p, h, a).into_iter().for_each(&mut push);
        switch(d, c, p, h, a).into_iter().for_each(&mut push);
        radio(d, c, p, h, a).into_iter().for_each(&mut push);
    }
    io::stdout().lock().write_all(&out)
}
