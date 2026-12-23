use std::io::{self, Write};
use taffy::prelude::*;
use taffy::style::Direction;
fn main() -> io::Result<()> {
    let mut out = io::BufWriter::new(io::stdout().lock());
    for i in 0usize..8192 {
        let mut tree = TaffyTree::<()>::new();
        tree.disable_rounding();
        let grid = i % 4 == 2;
        let first = tree
            .new_leaf(Style {
                position: Position::Relative,
                size: Size {
                    width: length(24.),
                    height: length(16.),
                },
                inset: Rect {
                    left: percent(0.125),
                    right: length(5.),
                    top: auto(),
                    bottom: length(4.),
                },
                ..Default::default()
            })
            .unwrap();
        let last = tree
            .new_leaf(Style {
                size: Size {
                    width: length(14.),
                    height: length(18.),
                },
                ..Default::default()
            })
            .unwrap();
        let mut style = Style {
            position: Position::Absolute,
            size: Size {
                width: if i & 4 == 0 { length(33.) } else { auto() },
                height: if i & 8 == 0 { length(19.) } else { auto() },
            },
            inset: Rect {
                left: if i & 16 == 0 { auto() } else { percent(0.25) },
                right: if i & 32 == 0 { auto() } else { length(14.) },
                top: if i & 64 == 0 { auto() } else { length(11.) },
                bottom: if i & 128 == 0 { auto() } else { percent(0.125) },
            },
            margin: Rect {
                left: if i & 256 == 0 { length(3.) } else { auto() },
                right: length(4.),
                top: length(2.),
                bottom: if i & 256 == 0 { length(5.) } else { auto() },
            },
            ..Default::default()
        };
        if grid && i & 512 != 0 {
            style.grid_column = Line {
                start: line(2),
                end: span(1),
            };
            style.grid_row = Line {
                start: line(1),
                end: span(1),
            };
        }
        if i & 1024 != 0 {
            style.justify_self = Some(JustifySelf::CENTER);
            style.align_self = Some(AlignSelf::END);
        }
        let overlay = tree.new_leaf(style).unwrap();
        let root = tree
            .new_with_children(
                Style {
                    position: Position::Relative,
                    display: [Display::Flex, Display::Flex, Display::Grid, Display::Block][i % 4],
                    flex_direction: if i % 4 == 1 {
                        FlexDirection::Column
                    } else if i & 512 != 0 {
                        FlexDirection::RowReverse
                    } else {
                        FlexDirection::Row
                    },
                    direction: if i & 2048 == 0 {
                        Direction::Ltr
                    } else {
                        Direction::Rtl
                    },
                    size: Size {
                        width: length(182.),
                        height: length(115.),
                    },
                    border: Rect {
                        left: length(2.),
                        right: length(4.),
                        top: length(3.),
                        bottom: length(2.),
                    },
                    padding: Rect {
                        left: length(6.),
                        right: length(8.),
                        top: length(5.),
                        bottom: length(7.),
                    },
                    grid_template_columns: vec![length(50.), length(70.)],
                    grid_template_rows: vec![length(38.), length(40.)],
                    gap: Size {
                        width: length(4.),
                        height: length(3.),
                    },
                    justify_content: if i & 4096 == 0 {
                        JustifyContent::NORMAL
                    } else {
                        JustifyContent::CENTER
                    },
                    align_items: if i & 4096 == 0 {
                        AlignItems::NORMAL
                    } else {
                        AlignItems::CENTER
                    },
                    ..Default::default()
                },
                &[first, overlay, last],
            )
            .unwrap();
        tree.compute_layout(root, Size::MAX_CONTENT).unwrap();
        for id in [first, overlay, last] {
            let l = tree.layout(id).unwrap();
            for v in [l.location.x, l.location.y, l.size.width, l.size.height] {
                out.write_all(&v.to_le_bytes())?;
            }
        }
    }
    out.flush()
}
