use std::io::{self, Write};
use taffy::prelude::*;
use taffy::style::Overflow;

fn main() -> io::Result<()> {
    let mut out = io::BufWriter::new(io::stdout().lock());
    for i in 0usize..2048 {
        let mut tree = TaffyTree::<()>::new();
        if i & 1 == 0 {
            tree.disable_rounding();
        }
        let scale = if i & 2 == 0 { 1.0 } else { 1.5 };
        let px = |x: f32| x * scale;
        let row = i & 4 == 0;
        let fill = Size {
            width: percent(1.0),
            height: percent(1.0),
        };
        let leaf = tree
            .new_leaf(Style {
                size: Size {
                    width: length(px(78.5)),
                    height: length(px(24.0)),
                },
                flex_shrink: 0.,
                ..Default::default()
            })
            .unwrap();
        let mut mid = Style {
            size: Size {
                width: percent(0.5),
                height: percent(0.5),
            },
            flex_grow: if i & 8 == 0 { 0. } else { 1. },
            padding: Rect {
                left: length(px(3.5)),
                right: length(px(1.5)),
                top: length(px(2.)),
                bottom: length(px(1.)),
            },
            ..Default::default()
        };
        if i & 16 != 0 {
            mid.overflow.x = Overflow::Clip
        }
        let group = tree.new_with_children(mid, &[leaf]).unwrap();
        let mut end = Style {
            size: Size {
                width: length(px(30.)),
                height: length(px(12.)),
            },
            margin: Rect {
                left: length(px(1.)),
                right: length(px(1.)),
                top: length(px(2.)),
                bottom: length(px(2.)),
            },
            ..Default::default()
        };
        if i & 32 != 0 {
            end.display = Display::None;
        }
        let last = tree.new_leaf(end).unwrap();
        let mut root = Style {
            size: fill,
            flex_direction: if row {
                FlexDirection::Row
            } else {
                FlexDirection::Column
            },
            align_items: if i & 64 == 0 {
                AlignItems::START
            } else {
                AlignItems::CENTER
            },
            justify_content: if i & 128 == 0 {
                JustifyContent::NORMAL
            } else {
                JustifyContent::SPACE_BETWEEN
            },
            gap: Size {
                width: length(px(4.)),
                height: length(px(4.)),
            },
            padding: Rect {
                left: length(px(3.)),
                right: length(px(3.)),
                top: length(px(4.)),
                bottom: length(px(4.)),
            },
            scrollbar_width: px(5.),
            ..Default::default()
        };
        if i & 256 != 0 {
            root.overflow.x = Overflow::Scroll;
        }
        if i & 512 != 0 {
            root.overflow.y = Overflow::Scroll;
        }
        if i & 1024 != 0 {
            root.border = Rect {
                left: length(px(1.)),
                right: length(px(2.)),
                top: length(px(1.)),
                bottom: length(px(2.)),
            };
        }
        let panel = tree.new_with_children(root, &[group, last]).unwrap();
        tree.compute_layout(
            panel,
            Size {
                width: AvailableSpace::Definite(146.),
                height: AvailableSpace::Definite(102.),
            },
        )
        .unwrap();
        for id in [panel, group, leaf, last] {
            let b = tree.layout(id).unwrap();
            for n in [
                b.location.x,
                b.location.y,
                b.size.width,
                b.size.height,
                b.scrollable_overflow_rect.right(),
                b.scrollable_overflow_rect.bottom(),
            ] {
                out.write_all(&n.to_le_bytes())?;
            }
        }
    }
    out.flush()
}
