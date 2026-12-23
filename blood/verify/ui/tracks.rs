use std::io::{self, Write};
use taffy::prelude::*;
use taffy::style::Direction;
fn tracks(i: usize) -> Vec<GridTemplateComponent<String>> {
    match i % 16 {
        0 => vec![length(15.), length(40.), length(50.)],
        1 => vec![length(10.), fr(1.), fr(2.)],
        2 => vec![length(50.), percent(0.25), flex(1.)],
        3 => vec![minmax(length(32.), fr(1.)), fr(2.), fr(3.)],
        4 => vec![
            minmax(length(5.), length(35.)),
            minmax(length(2.), length(8.)),
            fr(1.),
        ],
        5 => vec![auto(), length(22.), auto()],
        6 => vec![fr(0.2), flex(0.3), length(20.)],
        7 => vec![repeat(3u16, vec![length(8.), length(14.)])],
        8 => vec![repeat(RepetitionCount::AutoFit, vec![length(18.)])],
        9 => vec![repeat(RepetitionCount::AutoFill, vec![length(18.)])],
        10 => vec![repeat(
            RepetitionCount::AutoFit,
            vec![minmax(length(16.), fr(1.))],
        )],
        11 => vec![repeat(
            RepetitionCount::AutoFill,
            vec![minmax(length(16.), fr(1.))],
        )],
        12 => vec![
            length(6.),
            repeat(RepetitionCount::AutoFit, vec![length(12.), length(14.)]),
            length(5.),
        ],
        13 => vec![
            length(6.),
            repeat(RepetitionCount::AutoFill, vec![length(12.), length(14.)]),
            length(5.),
        ],
        14 => vec![
            percent(0.125),
            minmax(length(40.), length(15.)),
            length(10.),
        ],
        _ => vec![],
    }
}
fn main() -> io::Result<()> {
    let mut out = io::BufWriter::new(io::stdout().lock());
    for i in 0usize..4096 {
        let mut tree = TaffyTree::<()>::new();
        tree.disable_rounding();
        let mut items = Vec::new();
        let columns: [Line<GridPlacement<String>>; 4] = if i & 2048 == 0 {
            [line(1), line(3), line(-2), span(1)]
        } else {
            [
                Line {
                    start: span(2),
                    end: line(1),
                },
                line(2),
                Line {
                    start: line(3),
                    end: span(2),
                },
                line(-1),
            ]
        };
        for grid_column in columns {
            items.push(
                tree.new_leaf(Style {
                    grid_column,
                    ..Default::default()
                })
                .unwrap(),
            );
        }
        let root = tree
            .new_with_children(
                Style {
                    display: Display::Grid,
                    size: Size {
                        width: length([44., 81.5, 135., 260.][i / 512 % 4]),
                        height: length(100.),
                    },
                    direction: if i & 128 == 0 {
                        Direction::Ltr
                    } else {
                        Direction::Rtl
                    },
                    grid_template_columns: tracks(i),
                    grid_auto_columns: vec![length(7.), length(13.)],
                    gap: Size {
                        width: length(if i & 256 == 0 { 0. } else { 3.5 }),
                        height: length(0.),
                    },
                    justify_content: [
                        JustifyContent::NORMAL,
                        JustifyContent::CENTER,
                        JustifyContent::END,
                        JustifyContent::SPACE_BETWEEN,
                        JustifyContent::SPACE_AROUND,
                        JustifyContent::SPACE_EVENLY,
                        JustifyContent::SAFE_CENTER,
                        JustifyContent::STRETCH,
                    ][i / 16 % 8],
                    ..Default::default()
                },
                &items,
            )
            .unwrap();
        tree.compute_layout(root, Size::MAX_CONTENT).unwrap();
        for id in items {
            let b = tree.layout(id).unwrap();
            for n in [b.location.x, b.size.width] {
                out.write_all(&n.to_le_bytes())?;
            }
        }
    }
    // Assess the intrinsic track sizes independently of a child's final width.
    for i in 0usize..1024 {
        let mut tree = TaffyTree::<(f32, f32)>::new();
        tree.disable_rounding();
        let mut children = vec![];
        for j in 0..3 {
            children.push(
                tree.new_leaf(Style {
                    grid_column: line(j + 1),
                    ..Default::default()
                })
                .unwrap(),
            );
        }
        let mut add = |start: i16, count: u16, x: f32| {
            let mut style = Style {
                grid_column: Line {
                    start: line(start),
                    end: span(count),
                },
                ..Default::default()
            };
            if i & 256 == 0 {
                style.size.width = length(x);
            } else {
                style.min_size.width = length(0.);
            }
            children.push(tree.new_leaf_with_context(style, (x * 0.5, x)).unwrap());
        };
        add(1, 1, 20.);
        add(3, 1, 36.);
        if i & 64 != 0 {
            add(1, 2, 86.);
        }
        if i & 128 != 0 {
            add(2, 2, 102.);
        }
        if i & 512 != 0 {
            add(2, 1, 18.);
        }
        let grid_template_columns: Vec<GridTemplateComponent<String>> = match i % 8 {
            0 => vec![auto(), auto(), auto()],
            1 => vec![min_content(), max_content(), fit_content(length(14.))],
            2 => vec![auto(), length(12.), auto()],
            3 => vec![fr(1.), fr(2.), length(14.)],
            4 => vec![flex(1.), auto(), flex(2.)],
            5 => vec![minmax(length(10.), auto()), min_content(), max_content()],
            6 => vec![length(15.), fr(1.), fr(1.)],
            _ => vec![fr(1.), auto(), max_content()],
        };
        let width = match i / 8 % 4 {
            0 => auto(),
            1 => length(40.),
            2 => length(110.),
            _ => length(244.),
        };
        let root = tree
            .new_with_children(
                Style {
                    display: Display::Grid,
                    grid_template_columns,
                    size: Size {
                        width,
                        height: length(120.),
                    },
                    justify_content: JustifyContent::START,
                    gap: Size {
                        width: length(if i & 32 == 0 { 0. } else { 4. }),
                        height: length(0.),
                    },
                    ..Default::default()
                },
                &children,
            )
            .unwrap();
        tree.compute_layout_with_measure(root, Size::MAX_CONTENT, |input, _, ctx, _| {
            let (lo, hi) = ctx.copied().unwrap_or_default();
            let width = input
                .known_dimensions
                .width
                .unwrap_or(match input.available_space.width {
                    AvailableSpace::MinContent => lo,
                    AvailableSpace::MaxContent => hi,
                    AvailableSpace::Definite(w) => w.min(hi).max(lo),
                });
            taffy::tree::LayoutOutput::from_outer_size(Size { width, height: 1. })
        })
        .unwrap();
        out.write_all(&tree.layout(root).unwrap().size.width.to_le_bytes())?;
        for id in &children[..3] {
            out.write_all(&tree.layout(*id).unwrap().size.width.to_le_bytes())?;
        }
    }
    out.flush()
}
