use glam::Vec2;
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

fn main() -> io::Result<()> {
    let mut out = io::BufWriter::new(io::stdout().lock());
    let mut values = vec![
        Val::Auto,
        Val::MinContent,
        Val::MaxContent,
        Val::FitContent,
        Val::Stretch,
        Val::Content,
    ];
    for v in [-2.75, 0., 0.5, 30., 95.] {
        for unit in ValUnit::ALL {
            values.push(unit.with_value(v));
        }
    }
    values.push(Val::Calc {
        calc: CalcId,
        scalar: -0.25,
    });
    values.push(Val::Calc {
        calc: CalcId,
        scalar: 1.5,
    });
    for scale_factor in [1., 1.5, 2.] {
        let ctx = ValContext {
            scale_factor,
            physical_size: Vec2::new(960., 540.),
            em_size: 15.,
            rem_size: 22.,
        };
        let size = Vec2::new(135., 62.);
        for (i, &x) in values.iter().enumerate() {
            for (j, &y) in values.iter().enumerate() {
                let anchor = Vec2::new((i % 3) as f32 * 0.5 - 0.5, (j % 3) as f32 * 0.5 - 0.5);
                let p = UiPosition::new(anchor, x, y).resolve(&ctx, size);
                let r = CornerRadius::new(x, y).resolve(&ctx, size);
                let sum = x
                    .try_add(y)
                    .and_then(|v| v.resolve(&ctx, size.x))
                    .unwrap_or(-9999.);
                let sub = x
                    .try_sub(y)
                    .and_then(|v| v.resolve(&ctx, size.y))
                    .unwrap_or(-9999.);
                out.write_all(&[u8::from(x == y)])?;
                for v in [p.x, p.y, r.x, r.y, sum, sub] {
                    out.write_all(&v.to_le_bytes())?
                }
            }
        }
    }
    out.flush()
}
