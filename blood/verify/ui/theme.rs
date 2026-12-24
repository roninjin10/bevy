//! Bevy's dark theme, token table, contextual lookup and Oklcha lightening.
//! The wire format retains the native color space and exact f32 values.
use std::{
    collections::HashMap,
    io::{self, Write},
};
#[derive(Clone, Copy, Eq, PartialEq, Hash)]
pub struct Token(&'static str);
impl Token {
    const fn new_static(name: &'static str) -> Self {
        Self(name)
    }
}
type ThemeToken = Token;
type SemanticToken = Token;

#[derive(Clone, Copy)]
pub struct Color {
    lightness: f32,
    chroma: f32,
    hue: f32,
    alpha: f32,
    linear: bool,
}
impl Color {
    const NONE: Self = Self {
        linear: true,
        ..Self::new(0., 0., 0., 0.)
    };
    const fn new(lightness: f32, chroma: f32, hue: f32, alpha: f32) -> Self {
        Self {
            lightness,
            chroma,
            hue,
            alpha,
            linear: false,
        }
    }
    const fn oklcha(l: f32, c: f32, h: f32, a: f32) -> Self {
        Self::new(l, c, h, a)
    }
    fn with_alpha(self, alpha: f32) -> Self {
        Self { alpha, ..self }
    }
}
include!("../../.blood/reference/theme.rs");

fn main() -> io::Result<()> {
    let theme = create_dark_theme();
    let mut keys: Vec<_> = theme.token_assignments.keys().collect();
    keys.sort_by_key(|key| key.0);
    let mut out = Vec::new();
    for key in keys {
        for label in [key.0, theme.token_assignments[key].0] {
            out.push(label.len().try_into().unwrap());
            out.extend(label.as_bytes());
        }
        use SurfaceLevel::*;
        for surface in [Base, Higher, Highest, Floating] {
            let c = theme.context_color(key, surface);
            out.push(c.linear as u8);
            for x in [c.lightness, c.chroma, c.hue, c.alpha] {
                out.extend(x.to_le_bytes());
            }
        }
    }
    io::stdout().lock().write_all(&out)
}
