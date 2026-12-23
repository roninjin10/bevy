use glam::Vec2;
use std::io::{self, Write};
use taffy::style::{AvailableSpace, Dimension, LengthPercentageAuto};
use taffy::{MaybeMath, MaybeResolve};

fn resolve_taffy_calc(_: taffy::CalcHandle, _: f32) -> f32 {
    unreachable!("Only lengths, percentages and auto participate in this fixture")
}

include!("../../.blood/reference/measure.rs");

fn main() -> io::Result<()> {
    let mut out = io::BufWriter::new(io::stdout().lock());
    let limits = [
        LengthPercentageAuto::auto(),
        LengthPercentageAuto::length(15.25),
        LengthPercentageAuto::length(85.125),
        LengthPercentageAuto::percent(0.5),
    ];
    let sizes = [
        Dimension::auto(),
        Dimension::length(12.75),
        Dimension::length(100.5),
        Dimension::percent(0.25),
    ];
    let spaces = [
        AvailableSpace::MaxContent,
        AvailableSpace::MinContent,
        AvailableSpace::Definite(0.0),
        AvailableSpace::Definite(222.5),
    ];
    for known in [None, Some(1.5), Some(401.0)] {
        for space in spaces {
            for min in limits {
                for preferred in sizes {
                    for max in limits {
                        let mut style = taffy::Style::default();
                        style.min_size.width = min;
                        style.min_size.height = min;
                        style.size.width = preferred;
                        style.size.height = preferred;
                        style.max_size.width = max;
                        style.max_size.height = max;
                        let args = MeasureArgs {
                            known_width: known,
                            known_height: known,
                            available_width: space,
                            available_height: space,
                            style: &style,
                        };
                        let axis = args.resolve_width();
                        for v in [axis.min, axis.preferred, axis.max, axis.effective] {
                            out.write_all(&v.unwrap_or(-1.0).to_le_bytes())?;
                        }
                        let input = TextInputMeasure {
                            width: None,
                            height: Some(36.5),
                        };
                        let size = input.measure(args);
                        for v in size.to_array() {
                            out.write_all(&v.to_le_bytes())?;
                        }
                    }
                }
            }
        }
    }
    out.flush()
}
