//! Combine Bevy's split drag with Taffy's padded, rounded flex boxes.
include!("../../.blood/reference/split.rs");
use std::io::{self, Write};
use taffy::prelude::*;

fn layout(
    vertical: bool,
    span: f32,
    scale: f32,
    weights: &[f32],
    padding: [f32; 2],
    mins: [f32; 2],
) -> [f32; 4] {
    let mut tree = TaffyTree::<()>::new();
    let mut pane = |i: usize| {
        let p = length(padding[i] * scale);
        let min = length(mins[i] * scale);
        tree.new_leaf(Style {
            flex_basis: length(0.),
            flex_grow: weights[i],
            padding: Rect {
                left: p,
                right: p,
                top: p,
                bottom: p,
            },
            min_size: if vertical {
                Size {
                    width: auto(),
                    height: min,
                }
            } else {
                Size {
                    width: min,
                    height: auto(),
                }
            },
            ..Default::default()
        })
        .unwrap()
    };
    let a = pane(0);
    let b = pane(1);
    let handle = tree
        .new_leaf(Style {
            flex_basis: length(5. * scale),
            flex_shrink: 0.,
            ..Default::default()
        })
        .unwrap();
    let size = length(span * scale);
    let root = tree
        .new_with_children(
            Style {
                flex_direction: if vertical {
                    FlexDirection::Column
                } else {
                    FlexDirection::Row
                },
                size: Size {
                    width: size,
                    height: size,
                },
                ..Default::default()
            },
            &[a, handle, b],
        )
        .unwrap();
    // The gallery's body adds a 14px inset and a 1px border.
    let offset = length(15. * scale);
    let container = tree
        .new_with_children(
            Style {
                padding: Rect {
                    left: offset,
                    top: offset,
                    right: length(0.),
                    bottom: length(0.),
                },
                ..Default::default()
            },
            &[root],
        )
        .unwrap();
    tree.compute_layout(container, Size::MAX_CONTENT).unwrap();
    let extent = |node| {
        let l = tree.layout(node).unwrap();
        if vertical {
            l.size.height
        } else {
            l.size.width
        }
    };
    let pos = tree.layout(handle).unwrap().location;
    [
        extent(a),
        extent(b),
        if vertical { pos.y } else { pos.x },
        extent(handle),
    ]
}

fn main() -> io::Result<()> {
    let mut out = io::BufWriter::new(io::stdout().lock());
    for i in 0..1024usize {
        let vertical = i & 1 != 0;
        let scale = [1.5, 1., 2., 1.25][(i / 2) % 4];
        let span = if vertical { 140. } else { 338. } + (i / 128) as f32 * 17.;
        let weights = if vertical { vec![1., 1.] } else { vec![1., 2.] };
        let padding = [
            if i & 8 == 0 { 4. } else { 0. },
            if vertical ^ (i & 16 != 0) { 4. } else { 0. },
        ];
        let mins = if vertical { [30., 30.] } else { [40., 60.] };
        let before = layout(vertical, span, scale, &weights, padding, mins);
        let a = before[0] * (1. / scale);
        let b = before[1] * (1. / scale);
        let drag = SplitPaneDragState {
            dragging: true,
            start_sizes: weights,
            before: 0,
            after: 1,
            before_px: a,
            pair_px: a + b,
            min_delta: mins[0] - a,
            max_delta: b - mins[1],
        };
        let distance = [42., -17., 500., -500.][i / 32 % 4] / scale;
        let new = drag.proposed_sizes(distance);
        let after = layout(vertical, span, scale, &new, padding, mins);
        for value in before.into_iter().chain(after) {
            out.write_all(&value.to_le_bytes())?;
        }
    }
    out.flush()
}
