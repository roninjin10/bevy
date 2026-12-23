use std::io::{self, Write};
use taffy::prelude::*;
use taffy::style::Direction;

fn main() -> io::Result<()> {
    let mut out = io::BufWriter::new(io::stdout().lock());
    for i in 0usize..4096 {
        let mut tree = TaffyTree::<()>::new();
        if i & 1 == 0 {
            tree.disable_rounding();
        }
        let scale = if i & 2 == 0 { 1.0 } else { 1.5 };
        let px = |x: f32| x * scale;
        let a = tree
            .new_leaf(Style {
                size: Size {
                    width: if i & 4 == 0 {
                        percent(0.5)
                    } else {
                        length(px(40.))
                    },
                    height: length(px(14.)),
                },
                margin: Rect {
                    left: if i & 8 == 0 { length(px(4.)) } else { auto() },
                    right: length(px(3.)),
                    top: length(px(2.)),
                    bottom: length(px(1.)),
                },
                ..Default::default()
            })
            .unwrap();
        let b = tree
            .new_leaf(Style {
                min_size: Size {
                    width: length(px(11.)),
                    height: length(px(9.)),
                },
                ..Default::default()
            })
            .unwrap();
        let c = tree
            .new_leaf(Style {
                grid_column: span(2),
                size: Size {
                    width: if i & 16 == 0 { auto() } else { length(px(33.)) },
                    height: percent(0.75),
                },
                ..Default::default()
            })
            .unwrap();
        let mark = tree
            .new_leaf(Style {
                size: Size {
                    width: length(px(9.)),
                    height: length(px(8.)),
                },
                ..Default::default()
            })
            .unwrap();
        let d = tree
            .new_with_children(
                Style {
                    grid_column: line(3),
                    grid_row: span(2),
                    justify_self: Some(JustifySelf::STRETCH),
                    align_self: Some(AlignSelf::STRETCH),
                    justify_content: JustifyContent::CENTER,
                    align_items: AlignItems::CENTER,
                    ..Default::default()
                },
                &[mark],
            )
            .unwrap();
        let modes = [
            AlignItems::NORMAL,
            AlignItems::CENTER,
            AlignItems::END,
            AlignItems::SAFE_CENTER,
        ];
        let root = tree
            .new_with_children(
                Style {
                    display: Display::Grid,
                    size: Size {
                        width: length(223.5),
                        height: length(121.25),
                    },
                    direction: if i & 32 == 0 {
                        Direction::Ltr
                    } else {
                        Direction::Rtl
                    },
                    grid_template_columns: vec![length(px(42.)), fr(1.), fr(2.)],
                    grid_template_rows: vec![length(px(30.)), fr(1.)],
                    grid_auto_flow: if i & 64 == 0 {
                        GridAutoFlow::Row
                    } else {
                        GridAutoFlow::ColumnDense
                    },
                    padding: Rect {
                        left: length(px(3.)),
                        right: length(px(5.)),
                        top: length(px(4.)),
                        bottom: length(px(2.)),
                    },
                    gap: Size {
                        width: length(px(4.)),
                        height: length(px(3.)),
                    },
                    justify_items: modes[i / 128 % 4],
                    align_items: modes[i / 512 % 4],
                    border: if i & 2048 == 0 {
                        Rect::zero()
                    } else {
                        Rect {
                            left: length(px(1.)),
                            right: length(px(2.)),
                            top: length(px(2.)),
                            bottom: length(px(1.)),
                        }
                    },
                    ..Default::default()
                },
                &[a, b, c, d],
            )
            .unwrap();
        tree.compute_layout(root, Size::MAX_CONTENT).unwrap();
        for id in [root, a, b, c, d, mark] {
            let l = tree.layout(id).unwrap();
            for value in [l.location.x, l.location.y, l.size.width, l.size.height] {
                out.write_all(&value.to_le_bytes())?;
            }
        }
    }
    out.flush()
}
