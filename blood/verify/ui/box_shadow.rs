//! The length resolver and body of prepare_shadows are extracted by parity.sh.
use glam::{Affine2, Vec2, vec2};
use std::cell::Cell;
use std::io::{self, Write};

include!("../../.blood/reference/lengths.rs");

// The test has one calc function. No global function registry is required.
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

struct ResolvedBorderRadius {
    top_left: Vec2,
    top_right: Vec2,
    bottom_left: Vec2,
    bottom_right: Vec2,
}

struct Style {
    x_offset: Val,
    y_offset: Val,
    spread_radius: Val,
    blur_radius: Val,
}
struct Shadow {
    style: Style,
}
struct Geometry {
    transform: Affine2,
}
struct FontSize(f32);
struct Node {
    size: Vec2,
    border_radius: ResolvedBorderRadius,
    em_size: FontSize,
    rem_size: FontSize,
}
impl Node {
    fn size(&self) -> Vec2 {
        self.size
    }
}

fn resolve(
    shadow: &Shadow,
    geometry: &Geometry,
    uinode: &Node,
    physical_viewport_size: Vec2,
    scale_factor: f32,
) -> Option<(Affine2, Vec2, Vec2, ResolvedBorderRadius, f32)> {
    include!("../../.blood/reference/box_shadow.rs")
}

fn main() -> io::Result<()> {
    let mut out = io::BufWriter::new(io::stdout().lock());
    let geometry = Geometry {
        transform: Affine2::from_cols(vec2(0., 1.5), vec2(-0.75, 0.), vec2(120., 40.)),
    };
    let values = [
        Val::Auto,
        Val::Px(-11.5),
        Val::Percent(22.5),
        Val::Vw(1.5),
        Val::Vh(4.5),
        Val::VMin(1.),
        Val::VMax(3.),
        Val::Em(0.75),
        Val::Rem(1.125),
        Val::Calc {
            calc: CalcId,
            scalar: 0.25,
        },
        Val::Percent(-100.),
        Val::Percent(-25.),
    ];
    for i in 0usize..4096 {
        let node = Node {
            size: vec2(8. + (i % 101) as f32, 13. + (i % 59) as f32),
            em_size: FontSize(14.),
            rem_size: FontSize(18.),
            border_radius: ResolvedBorderRadius {
                top_left: vec2(4., 3.),
                top_right: vec2(3., 3.5),
                bottom_left: vec2(1., 2.),
                bottom_right: vec2(1.5, 0.),
            },
        };
        let shadow = Shadow {
            style: Style {
                spread_radius: values[i % 12],
                x_offset: values[i / 12 % 12],
                y_offset: values[i / 144 % 12],
                blur_radius: values[2 + (i / 7) % 8],
            },
        };
        let row = resolve(
            &shadow,
            &geometry,
            &node,
            vec2(960., 540.),
            1. + 0.5 * (i / 13 % 3) as f32,
        )
        .map(|(m, s, b, r, blur)| {
            [
                1.,
                m.translation.x,
                m.translation.y,
                s.x,
                s.y,
                b.x,
                b.y,
                blur,
                r.top_left.x,
                r.top_left.y,
                r.top_right.x,
                r.top_right.y,
                r.bottom_left.x,
                r.bottom_left.y,
                r.bottom_right.x,
                r.bottom_right.y,
            ]
        })
        .unwrap_or([0.; 16]);
        for x in row {
            out.write_all(&x.to_le_bytes())?;
        }
    }
    out.flush()
}
