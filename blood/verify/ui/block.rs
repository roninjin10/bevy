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
        let scale = if i & 2 == 0 { 1. } else { 1.5 };
        let px = |x: f32| x * scale;
        let margins = |l, r, t, b| Rect {
            left: length(px(l)),
            right: length(px(r)),
            top: length(px(t)),
            bottom: length(px(b)),
        };
        let padding = |l, r, t, b| Rect {
            left: length(px(l)),
            right: length(px(r)),
            top: length(px(t)),
            bottom: length(px(b)),
        };
        let a = tree
            .new_leaf(Style {
                size: Size {
                    width: auto(),
                    height: length(px(17.)),
                },
                margin: margins(5., 4., 3., if i & 4 == 0 { 12. } else { -4. }),
                ..Default::default()
            })
            .unwrap();
        let spacer = tree
            .new_leaf(Style {
                display: Display::Block,
                margin: margins(0., 0., -5., if i & 8 == 0 { 14. } else { -7. }),
                size: Size {
                    width: auto(),
                    height: if i & 16 == 0 { auto() } else { length(px(6.)) },
                },
                ..Default::default()
            })
            .unwrap();
        let leaf = tree
            .new_leaf(Style {
                margin: margins(1., 2., 10., 9.),
                size: Size {
                    width: percent(0.5),
                    height: length(px(15.)),
                },
                ..Default::default()
            })
            .unwrap();
        let group = tree
            .new_with_children(
                Style {
                    display: Display::Block,
                    margin: margins(2., 4., if i & 32 == 0 { 3. } else { -1. }, 7.),
                    padding: if i & 64 == 0 {
                        Rect::zero()
                    } else {
                        padding(1., 2., 3., 4.)
                    },
                    ..Default::default()
                },
                &[leaf],
            )
            .unwrap();
        let mut end_margin = margins(3., 6., 5., 2.);
        if i & 128 != 0 {
            end_margin.left = auto();
            end_margin.right = auto();
        }
        let b = tree
            .new_leaf(Style {
                margin: end_margin,
                size: Size {
                    width: length(px(45.)),
                    height: length(px(20.)),
                },
                ..Default::default()
            })
            .unwrap();
        let root = tree
            .new_with_children(
                Style {
                    display: Display::Block,
                    direction: if i & 256 == 0 {
                        Direction::Ltr
                    } else {
                        Direction::Rtl
                    },
                    size: Size {
                        width: length(181.),
                        height: if i & 512 == 0 { auto() } else { length(142.) },
                    },
                    align_content: [
                        AlignContent::NORMAL,
                        AlignContent::CENTER,
                        AlignContent::END,
                        AlignContent::SAFE_CENTER,
                    ][i / 1024],
                    padding: padding(4., 2., 5., 3.),
                    ..Default::default()
                },
                &[a, spacer, group, b],
            )
            .unwrap();
        tree.compute_layout(root, Size::MAX_CONTENT).unwrap();
        for id in [root, a, spacer, group, leaf, b] {
            let l = tree.layout(id).unwrap();
            for value in [l.location.x, l.location.y, l.size.width, l.size.height] {
                out.write_all(&value.to_le_bytes())?;
            }
        }
    }
    // Use the same one-cell grid as Bevy's viewport for shrink-wrapped roots.
    for i in 0usize..1024 {
        let mut tree = TaffyTree::<()>::new();
        tree.disable_rounding();
        let child = tree
            .new_leaf(Style {
                aspect_ratio: Some(2.0),
                size: Size {
                    width: if i & 1 == 0 { auto() } else { percent(0.5) },
                    height: auto(),
                },
                box_sizing: if i & 2 == 0 {
                    BoxSizing::BorderBox
                } else {
                    BoxSizing::ContentBox
                },
                padding: Rect {
                    left: length(4.),
                    right: length(4.),
                    top: length(3.),
                    bottom: length(3.),
                },
                margin: Rect {
                    left: length(3.),
                    right: length(5.),
                    top: length(2.),
                    bottom: length(7.),
                },
                ..Default::default()
            })
            .unwrap();
        let spacer = tree
            .new_leaf(Style {
                display: Display::Block,
                size: Size {
                    width: auto(),
                    height: length(0.),
                },
                margin: Rect {
                    left: length(0.),
                    right: length(0.),
                    top: length(-3.),
                    bottom: length(12.),
                },
                ..Default::default()
            })
            .unwrap();
        let label = tree
            .new_leaf(Style {
                size: Size {
                    width: length(56.),
                    height: length(13.),
                },
                justify_self: if i & 4 == 0 {
                    None
                } else {
                    Some(JustifySelf::END)
                },
                margin: Rect {
                    left: if i & 8 == 0 { length(2.) } else { auto() },
                    right: length(6.),
                    top: length(8.),
                    bottom: length(5.),
                },
                ..Default::default()
            })
            .unwrap();
        let root = tree
            .new_with_children(
                Style {
                    display: Display::Block,
                    direction: if i & 16 == 0 {
                        Direction::Ltr
                    } else {
                        Direction::Rtl
                    },
                    size: Size {
                        width: if i & 32 == 0 {
                            percent(1.)
                        } else {
                            length(151.)
                        },
                        height: if i & 64 == 0 { auto() } else { length(135.) },
                    },
                    padding: Rect {
                        left: length(5.),
                        right: length(4.),
                        top: length(4.),
                        bottom: length(2.),
                    },
                    align_content: if i & 128 == 0 {
                        AlignContent::NORMAL
                    } else {
                        AlignContent::CENTER
                    },
                    justify_items: [
                        JustifyItems::NORMAL,
                        JustifyItems::STRETCH,
                        JustifyItems::START,
                        JustifyItems::CENTER,
                    ][i / 256],
                    ..Default::default()
                },
                &[child, spacer, label],
            )
            .unwrap();
        let viewport = tree
            .new_with_children(
                Style {
                    display: Display::Grid,
                    size: Size {
                        width: length(201.),
                        height: length(160.),
                    },
                    grid_template_columns: vec![flex(1.)],
                    grid_template_rows: vec![flex(1.)],
                    align_items: AlignItems::START,
                    justify_items: JustifyItems::START,
                    ..Default::default()
                },
                &[root],
            )
            .unwrap();
        tree.compute_layout(viewport, Size::MAX_CONTENT).unwrap();
        for id in [root, child, spacer, label] {
            let l = tree.layout(id).unwrap();
            for value in [l.location.x, l.location.y, l.size.width, l.size.height] {
                out.write_all(&value.to_le_bytes())?;
            }
        }
    }
    out.flush()
}
