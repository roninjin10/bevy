use bevy_color::{Color, ColorToComponents};

pub fn convert(c: Color, space: u8) -> Color {
    match space {
        0 => Color::Srgba(c.into()),
        1 => Color::LinearRgba(c.into()),
        2 => Color::Hsla(c.into()),
        3 => Color::Hsva(c.into()),
        4 => Color::Hwba(c.into()),
        5 => Color::Laba(c.into()),
        6 => Color::Lcha(c.into()),
        7 => Color::Oklaba(c.into()),
        8 => Color::Oklcha(c.into()),
        9 => Color::Xyza(c.into()),
        10 => Color::Okhsla(c.into()),
        11 => Color::Okhsva(c.into()),
        12 => Color::Okhwba(c.into()),
        _ => unreachable!(),
    }
}

pub fn components(c: Color) -> [f32; 4] {
    match c {
        Color::Srgba(x) => x.to_f32_array(),
        Color::LinearRgba(x) => x.to_f32_array(),
        Color::Hsla(x) => x.to_f32_array(),
        Color::Hsva(x) => x.to_f32_array(),
        Color::Hwba(x) => x.to_f32_array(),
        Color::Laba(x) => x.to_f32_array(),
        Color::Lcha(x) => x.to_f32_array(),
        Color::Oklaba(x) => x.to_f32_array(),
        Color::Oklcha(x) => x.to_f32_array(),
        Color::Xyza(x) => x.to_f32_array(),
        Color::Okhsla(x) => x.to_f32_array(),
        Color::Okhsva(x) => x.to_f32_array(),
        Color::Okhwba(x) => x.to_f32_array(),
    }
}
