use glam::Vec2;
use glam::{Affine2, BVec2, Mat2};
use std::cell::Cell;
use std::io::{self, Write};
use taffy::tree::ScrollableOverflow;
use taffy::{Layout, Point, Rect, Size};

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

include!("../../.blood/reference/ui_transform.rs");

struct IgnoreScroll(BVec2);
#[derive(PartialEq)]
enum OverflowAxis {
    Hidden,
    Scroll,
}
struct Overflow {
    x: OverflowAxis,
    y: OverflowAxis,
}
struct Style {
    overflow: Overflow,
}

fn main() -> io::Result<()> {
    let mut out = io::BufWriter::new(io::stdout().lock());
    for factor in [1.0f32, 1.5, 2.0] {
        let inverse_target_scale_factor = factor.recip();
        let context = ValContext {
            scale_factor: inverse_target_scale_factor.recip(),
            physical_size: Vec2::new(960., 540.),
            em_size: 15.,
            rem_size: 22.,
        };
        for i in 0..2048 {
            let bit = |n| (i & (1i32 << n)) != 0;
            let axis = |n| {
                if bit(n) {
                    OverflowAxis::Scroll
                } else {
                    OverflowAxis::Hidden
                }
            };
            let style = Style {
                overflow: Overflow {
                    x: axis(0),
                    y: axis(1),
                },
            };
            let maybe_scroll_position = Some(Vec2::new(
                if bit(2) { 4.75 } else { 99.75 },
                if bit(3) { -1. } else { 18.95 },
            ));
            let maybe_scroll_sticky = Some(IgnoreScroll(BVec2::new(bit(4), bit(5))));
            let parent_scroll_position = Vec2::new(41., 73.);
            let parent_size = Vec2::new(475., 221.);
            let mut inherited_transform =
                Affine2::from_cols(Vec2::new(0., 2.), Vec2::new(-1., 0.), Vec2::new(212., 87.));
            let transform = UiTransform {
                rotation: if bit(6) {
                    Rot2 { cos: 0., sin: -1. }
                } else {
                    Rot2::IDENTITY
                },
                scale: Vec2::new(if bit(7) { -1.25 } else { 0.5 }, 2.),
                translation: Val2::new(
                    Val::Percent(25.),
                    if bit(8) { Val::Em(-1.5) } else { Val::Px(17.) },
                ),
            };
            let layout = Layout {
                size: Size {
                    width: 150.,
                    height: 73.5,
                },
                location: Point { x: 32.75, y: 16.25 },
                border: Rect {
                    left: 3.,
                    right: 2.,
                    top: 0.,
                    bottom: 5.,
                },
                scrollbar_size: Size {
                    width: 8.,
                    height: 10.,
                },
                scrollable_overflow_rect: ScrollableOverflow::new(
                    Rect {
                        left: -12.,
                        right: 175.25,
                        top: -9.,
                        bottom: 84.25,
                    },
                    Point {
                        x: bit(9),
                        y: bit(10),
                    },
                ),
                ..Layout::new()
            };
            let (global, scroll) = include!("../../.blood/reference/ui_place.rs");
            for v in global.to_cols_array().into_iter().chain(scroll.to_array()) {
                out.write_all(&v.to_le_bytes())?;
            }
        }
    }
    out.flush()
}
