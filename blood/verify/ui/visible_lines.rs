use glam::Vec2;
use std::io::{self, Write};
use taffy::style::AvailableSpace;
use taffy::{MaybeMath, MaybeResolve};

fn resolve_taffy_calc(_: taffy::CalcHandle, _: f32) -> f32 {
    unreachable!("Only intrinsic dimensions participate in this fixture")
}
include!("../../.blood/reference/measure.rs");

enum LineHeight {
    Px(f32),
    RelativeToFont(f32),
}
struct Target(f32);
impl Target {
    fn scale_factor(&self) -> f32 {
        self.0
    }
}

fn main() -> io::Result<()> {
    let mut out = io::BufWriter::new(io::stdout().lock());
    let style = taffy::Style::default();
    for scale in [0.75, 1.0, 1.25, 1.5, 1.75, 2.0, 2.5, 3.0] {
        let target = Target(scale);
        for visible_lines in [0.25, 0.5, 1.0, 1.5, 2.0, 3.0, 5.0, 7.5] {
            for size in 1..=64 {
                let font_size = size as f32;
                for line_height in [
                    &LineHeight::RelativeToFont(1.2),
                    &LineHeight::Px(font_size + 0.25),
                ] {
                    let height = include!("../../.blood/reference/visible_lines.rs");
                    let input = TextInputMeasure {
                        width: None,
                        height: Some(height),
                    };
                    let measured = input.measure(MeasureArgs {
                        style: &style,
                        known_width: None,
                        known_height: None,
                        available_width: AvailableSpace::MaxContent,
                        available_height: AvailableSpace::MaxContent,
                    });
                    out.write_all(&measured.y.to_le_bytes())?;
                }
            }
        }
    }
    out.flush()
}
