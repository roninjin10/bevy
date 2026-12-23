use std::io::{self, Write};
use taffy::prelude::*;

fn placement(seed: &mut usize) -> Line<GridPlacement<String>> {
    *seed = (*seed * 48271) % 2147483647;
    let n = *seed;
    let start = [-6, -3, -1, 1, 2, 3, 6][(n / 16) % 7];
    let end = [-5, -2, -1, 1, 2, 4, 5][(n / 112) % 7];
    let width = ((n / 784) % 4 + 1) as u16;
    match n % 16 {
        0..=3 => Line {
            start: line(start),
            end: span(width),
        },
        4..=6 => Line {
            start: span(width),
            end: line(end),
        },
        7..=8 => Line {
            start: line(start),
            end: line(end),
        },
        9..=12 => span(width),
        _ => span(1),
    }
}

fn main() -> io::Result<()> {
    let mut out = io::BufWriter::new(io::stdout().lock());
    for i in 0usize..4096 {
        let mut tree = TaffyTree::<()>::new();
        tree.disable_rounding();
        let mut seed = i / 4 + 1;
        let mut items = vec![];
        for _ in 0..8 {
            items.push(
                tree.new_leaf(Style {
                    grid_column: placement(&mut seed),
                    grid_row: placement(&mut seed),
                    ..Default::default()
                })
                .unwrap(),
            );
        }
        let root = tree
            .new_with_children(
                Style {
                    display: Display::Grid,
                    grid_auto_flow: [
                        GridAutoFlow::Row,
                        GridAutoFlow::RowDense,
                        GridAutoFlow::Column,
                        GridAutoFlow::ColumnDense,
                    ][i % 4],
                    grid_template_columns: vec![length(10.); i / 4 % 6],
                    grid_template_rows: vec![length(6.); i / 24 % 5],
                    grid_auto_columns: vec![length(10.)],
                    grid_auto_rows: vec![length(6.)],
                    gap: Size {
                        width: length(1.),
                        height: length(2.),
                    },
                    ..Default::default()
                },
                &items,
            )
            .unwrap();
        tree.compute_layout(root, Size::MAX_CONTENT).unwrap();
        let b = tree.layout(root).unwrap();
        for n in [b.size.width, b.size.height] {
            out.write_all(&n.to_le_bytes())?;
        }
        for id in items {
            let b = tree.layout(id).unwrap();
            for n in [b.location.x, b.location.y, b.size.width, b.size.height] {
                out.write_all(&n.to_le_bytes())?;
            }
        }
    }
    out.flush()
}
