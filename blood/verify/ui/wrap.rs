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
        let mut items = Vec::new();
        let row = i & 2 == 0;
        for j in 0..4 {
            let main = length([45.5, 37.75, 60.25, 14.0][j]);
            let cross = if j == 1 {
                auto()
            } else {
                length([15.25, 0., 26.75, 12.][j])
            };
            let size = if row {
                Size {
                    width: main,
                    height: cross,
                }
            } else {
                Size {
                    width: cross,
                    height: main,
                }
            };
            items.push(
                tree.new_leaf(Style {
                    size,
                    flex_grow: if i & 8 != 0 { 1.0 } else { 0.0 },
                    ..Default::default()
                })
                .unwrap(),
            );
        }
        let root = tree
            .new_with_children(
                Style {
                    size: Size {
                        width: length(if i & 48 == 48 && !row { 33.5 } else { 101.5 }),
                        height: length(if i & 48 == 48 && row { 32.25 } else { 90.25 }),
                    },
                    gap: Size {
                        width: length(4.5),
                        height: length(3.25),
                    },
                    flex_direction: [
                        FlexDirection::Row,
                        FlexDirection::Column,
                        FlexDirection::RowReverse,
                        FlexDirection::ColumnReverse,
                    ][(i >> 1) & 3],
                    flex_wrap: [
                        FlexWrap::NoWrap,
                        FlexWrap::Wrap,
                        FlexWrap::WrapReverse,
                        FlexWrap::Wrap,
                    ][(i >> 4) & 3],
                    align_items: [
                        AlignItems::STRETCH,
                        AlignItems::CENTER,
                        AlignItems::FLEX_END,
                        AlignItems::START,
                    ][(i >> 6) & 3],
                    align_content: [
                        AlignContent::NORMAL,
                        AlignContent::FLEX_START,
                        AlignContent::CENTER,
                        AlignContent::SPACE_BETWEEN,
                    ][(i >> 8) & 3],
                    justify_content: if i & 1024 != 0 {
                        JustifyContent::SPACE_AROUND
                    } else {
                        JustifyContent::NORMAL
                    },
                    direction: if i & 2048 != 0 {
                        Direction::Rtl
                    } else {
                        Direction::Ltr
                    },
                    ..Default::default()
                },
                &items,
            )
            .unwrap();
        tree.compute_layout(root, Size::MAX_CONTENT).unwrap();
        for id in items {
            let b = tree.layout(id).unwrap();
            for v in [b.location.x, b.location.y, b.size.width, b.size.height] {
                out.write_all(&v.to_le_bytes())?;
            }
        }
    }
    out.flush()
}
