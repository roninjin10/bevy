//! Run the pinned length, implicit stop interpolation, sorting and shape functions.
//! Color identities travel through the sort as integers to isolate stop placement.
#[allow(unexpected_cfgs)]
#[path = "../../../crates/bevy_math/src/float_ord.rs"]
mod float_ord;
use float_ord::FloatOrd;
use glam::Vec2;
use std::cell::Cell;
use std::io::{self, Write};
fn sin(a: f32) -> f32 {
    a.sin()
}
fn cos(a: f32) -> f32 {
    a.cos()
}

include!("../../.blood/reference/lengths.rs");
include!("../../.blood/reference/gradient.rs");

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CalcId;
impl CalcId {
    fn resolve(self, context: &ValContext, basis: f32) -> (f32, bool) {
        resolve_calc(
            |c| c.percent(30.) - c.vmin(5.) + c.em(1.5) + c.rem(0.25),
            context,
            basis,
        )
    }
}

#[derive(Clone, Copy)]
struct LinearRgba(u32);
impl LinearRgba {
    fn to_linear(self) -> Self {
        self
    }
}
struct ColorStop {
    point: Val,
    color: LinearRgba,
    hint: f32,
}

fn main() -> io::Result<()> {
    let mut out = io::BufWriter::new(io::stdout().lock());
    let mut scratch = Vec::new();
    let units = [
        Val::Auto,
        Val::Percent(-10.),
        Val::Auto,
        Val::Px(14.),
        Val::Percent(130.),
        Val::Auto,
        Val::Em(1.25),
        Val::Vh(3.),
        Val::Px(14.),
        Val::Auto,
        Val::Calc {
            calc: CalcId,
            scalar: 1.5,
        },
    ];
    for i in 0usize..4096 {
        let ctx = ValContext {
            scale_factor: 1. + (i % 3) as f32 * 0.5,
            physical_size: Vec2::new(800., 480.),
            em_size: 16.,
            rem_size: 18.,
        };
        let size = Vec2::new(10. + (i % 85) as f32, 30. + (i % 59) as f32);
        let p = Vec2::new((i % 97) as f32 - 48., (i % 51) as f32 - 25.);
        let shape = [
            RadialGradientShape::ClosestSide,
            RadialGradientShape::FarthestSide,
            RadialGradientShape::ClosestCorner,
            RadialGradientShape::FarthestCorner,
            RadialGradientShape::Circle(Val::Vw(4.)),
            RadialGradientShape::Ellipse(Val::Percent(15.), Val::Px(6.)),
        ][i % 6];
        let radius = shape.resolve(&ctx, size, p);
        let angle = (i as f32 - 2048.) * 0.0078125;
        let line = compute_gradient_line_length(angle, size);
        for v in [radius.x, radius.y, line] {
            out.write_all(&v.to_le_bytes())?;
        }
        let stops = (0..7)
            .map(|j| ColorStop {
                point: units[(i / (1 << j) + j * j + 3 * j) % units.len()],
                color: LinearRgba(j as u32),
                hint: j as f32 * 0.125,
            })
            .collect::<Vec<_>>();
        for (c, pos, hint) in compute_color_stops(&stops, &ctx, radius.x, &mut scratch) {
            out.write_all(&c.0.to_le_bytes())?;
            out.write_all(&pos.to_le_bytes())?;
            out.write_all(&hint.to_le_bytes())?;
        }
    }
    out.flush()
}
