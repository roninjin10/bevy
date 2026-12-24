//! Flex items whose only definite size is a minimum and an aspect ratio.
use std::io::{self, Write};
use taffy::prelude::*;

fn main() -> io::Result<()> {
    let mut out = io::BufWriter::new(io::stdout().lock());
    for i in 0usize..256 {
        let mut tree = TaffyTree::<()>::new();
        tree.disable_rounding();
        let ratio = [0.5, 1., 1.5, 2.][i % 4];
        let scale = [1., 1.5, 2., 3.][(i / 4) % 4];
        let minimum = length(100. * scale);
        let padding = length(if i & 16 != 0 { 4. * scale } else { 0. });
        let inner = tree
            .new_leaf(Style {
                flex_grow: 1.,
                align_self: Some(AlignItems::STRETCH),
                ..Default::default()
            })
            .unwrap();
        let panel = tree
            .new_with_children(
                Style {
                    align_self: Some(AlignItems::FLEX_START),
                    aspect_ratio: Some(ratio),
                    min_size: if i & 32 != 0 {
                        Size {
                            width: minimum,
                            height: auto(),
                        }
                    } else {
                        Size {
                            width: auto(),
                            height: minimum,
                        }
                    },
                    padding: Rect {
                        left: padding,
                        right: padding,
                        top: padding,
                        bottom: padding,
                    },
                    box_sizing: if i & 128 != 0 {
                        BoxSizing::ContentBox
                    } else {
                        BoxSizing::BorderBox
                    },
                    ..Default::default()
                },
                &[inner],
            )
            .unwrap();
        let root = tree
            .new_with_children(
                Style {
                    flex_direction: if i & 64 != 0 {
                        FlexDirection::Row
                    } else {
                        FlexDirection::Column
                    },
                    size: Size {
                        width: length(300. * scale),
                        height: length(300. * scale),
                    },
                    ..Default::default()
                },
                &[panel],
            )
            .unwrap();
        tree.compute_layout(root, Size::MAX_CONTENT).unwrap();
        for node in [panel, inner] {
            let layout = tree.layout(node).unwrap();
            for v in [
                layout.location.x,
                layout.location.y,
                layout.size.width,
                layout.size.height,
            ] {
                out.write_all(&v.to_le_bytes())?;
            }
        }
    }
    Ok(())
}
