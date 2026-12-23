use std::io::{self, Write};
use taffy::prelude::*;
fn main() -> io::Result<()> {
    let mut out = io::BufWriter::new(io::stdout().lock());
    let modes = [
        JustifyContent::NORMAL,
        JustifyContent::START,
        JustifyContent::SAFE_START,
        JustifyContent::END,
        JustifyContent::SAFE_END,
        JustifyContent::FLEX_START,
        JustifyContent::SAFE_FLEX_START,
        JustifyContent::FLEX_END,
        JustifyContent::SAFE_FLEX_END,
        JustifyContent::CENTER,
        JustifyContent::SAFE_CENTER,
        JustifyContent::STRETCH,
        JustifyContent::SPACE_BETWEEN,
        JustifyContent::SPACE_EVENLY,
        JustifyContent::SPACE_AROUND,
    ];
    for justify_content in modes {
        for i in 0..512 {
            let mut tree = TaffyTree::<()>::new();
            tree.disable_rounding();
            let mut items = Vec::new();
            let grow = if i & 2 == 0 {
                0.0
            } else if i & 4 == 0 {
                0.25
            } else {
                1.0
            };
            let shrink = if i & 8 == 0 {
                0.0
            } else if i & 16 == 0 {
                0.125
            } else {
                1.0
            };
            for j in 0..3 {
                let mut style = Style {
                    flex_basis: length([35.5, 60.0, 48.5][j]),
                    flex_grow: [grow, grow * 2., 0.][j],
                    flex_shrink: [shrink, shrink * 2., shrink][j],
                    ..Default::default()
                };
                if j == 1 {
                    style.min_size.width = length(46.0);
                    if i & 32 != 0 {
                        style.max_size.width = length(70.0)
                    }
                    style.margin.left = length(3.25);
                    style.margin.right = length(1.75);
                }
                if j == 0 && i & 64 != 0 {
                    style.margin.left = auto()
                }
                if j == 2 && i & 16 != 0 {
                    style.margin.right = auto()
                }
                items.push(tree.new_leaf(style).unwrap());
            }
            let width = [237.5, 100., 160.0, 35.][i >> 7];
            let root = tree
                .new_with_children(
                    Style {
                        size: Size {
                            width: length(width),
                            height: length(40.0),
                        },
                        gap: Size {
                            width: length(5.5),
                            height: length(0.),
                        },
                        flex_direction: if i & 1 == 0 {
                            FlexDirection::Row
                        } else {
                            FlexDirection::RowReverse
                        },
                        justify_content,
                        ..Default::default()
                    },
                    &items,
                )
                .unwrap();
            tree.compute_layout(root, Size::MAX_CONTENT).unwrap();
            for id in items {
                let layout = tree.layout(id).unwrap();
                for value in [layout.location.x, layout.size.width] {
                    out.write_all(&value.to_le_bytes())?;
                }
            }
        }
    }
    out.flush()
}
