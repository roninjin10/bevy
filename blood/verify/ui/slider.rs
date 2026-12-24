//! Feed Bevy's pointer handlers measured geometry in place of the ECS queries.
use glam::{Affine2, Vec2, vec2};
use std::{
    io::{self, Write},
    ops::{Deref, RangeInclusive},
};
macro_rules! warn_once {
    ($($arg:tt)*) => {};
}
mod ops {
    pub fn powf(x: f32, y: f32) -> f32 {
        x.powf(y)
    }
}
pub struct ComputedNode {
    size: Vec2,
    inverse_scale_factor: f32,
}
impl ComputedNode {
    fn size(&self) -> Vec2 {
        self.size
    }
}
#[derive(Clone, Copy)]
pub struct UiGlobalTransform(Affine2);
impl Deref for UiGlobalTransform {
    type Target = Affine2;
    fn deref(&self) -> &Affine2 {
        &self.0
    }
}
struct Pointer {
    position: Vec2,
}
struct Press {
    pointer: Pointer,
}
#[derive(Clone, Copy)]
struct Scale(f32);
impl Scale {
    fn scale_factor(&self) -> f32 {
        self.0
    }
}

include!("../../.blood/reference/slider.rs");

#[derive(Clone, Copy, PartialEq)]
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
    key_code: KeyCode,
    repeat: bool,
    state: ButtonState,
}

include!("../../.blood/reference/control_keys.rs");

fn main() -> io::Result<()> {
    let mut stream = io::BufWriter::new(io::stdout().lock());
    for i in 0u32..8192 {
        let slider = &Slider {
            track_click: match i % 3 {
                0 => TrackClick::Drag,
                1 => TrackClick::Step,
                _ => TrackClick::Snap,
            },
            orientation: match i / 3 % 3 {
                0 => SliderOrientation::Auto,
                1 => SliderOrientation::Horizontal,
                _ => SliderOrientation::Vertical,
            },
        };
        let ui_scale = Scale((1 + i % 5) as f32 * 0.5);
        let node_target = Scale((1 + i / 5 % 4) as f32 * 0.5);
        let node = &ComputedNode {
            size: vec2((i % 113) as f32, (i % 79) as f32),
            inverse_scale_factor: 1. / node_target.0,
        };
        let thumb_size = (i % 17) as f32;
        let transform = &UiGlobalTransform(Affine2::from_cols(
            vec2((i % 4) as f32, 0.),
            vec2(0.25, 1.),
            vec2(40., 20.),
        ));
        let range = &SliderRange::new(-12., -12. + (i % 127) as f32);
        let precision = (i % 7 != 0).then_some(SliderPrecision((i % 6) as i32 - 2));
        let precision = precision.as_ref();
        let value = Scale((i % 45) as f32 - 3.);
        let step = Scale(1.25);
        let drag = SliderDragState {
            dragging: true,
            offset: value.0,
        };
        let press = Press {
            pointer: Pointer {
                position: vec2((i % 97) as f32, (i % 59) as f32),
            },
        };
        let distance = vec2((i % 19) as f32 - 10., (i % 13) as f32 - 6.);
        let mut clicked = -999.0f32;
        let out = &mut clicked;
        (|| {
            press_value!(
                slider,
                node,
                transform,
                press,
                node_target,
                ui_scale,
                range,
                precision,
                thumb_size,
                value,
                step,
                out
            )
        })();
        let dragged = drag_value!(
            slider, node, transform, ui_scale, range, precision, thumb_size, drag, distance
        );
        for x in [clicked, dragged] {
            stream.write_all(&x.to_le_bytes())?;
        }
    }
    use KeyCode::*;
    let codes = [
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
    for i in 0usize..10240 {
        let enabled = i % 16;
        let checked = i / 16 % 16;
        let key = Key {
            key_code: codes[i / 256 % 10],
            repeat: i / 2560 % 2 != 0,
            state: if i / 5120 == 0 {
                ButtonState::Pressed
            } else {
                ButtonState::Released
            },
        };
        let choices = (0u8..4)
            .filter(|j| enabled & (1 << j) != 0)
            .map(|j| (j, checked & (1 << j) != 0))
            .collect::<Vec<_>>();
        let mut selected = 255;
        radio(&key, &choices, &mut selected);
        let disabled = enabled & 1 == 0;
        let change = if disabled {
            255
        } else {
            checkbox(&key, checked & 1 != 0)
        };
        stream.write_all(&[selected, button(&key, disabled), change])?;
    }
    Ok(())
}
