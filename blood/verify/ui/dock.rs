//! Replay deterministic edits against Bevy's DockTree. Record each complete
//! tree in depth-first order, including identities, sizes and active tabs.
use std::{
    collections::BTreeMap,
    io::{self, Write},
};

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ControlOrientation {
    Horizontal,
    Vertical,
}
pub struct Vec2 {
    x: f32,
    y: f32,
}
include!("../../.blood/reference/dock.rs");

fn snapshot(tree: &DockTree, output: &mut Vec<u8>) {
    let nodes = tree.iter_dfs();
    output.push(nodes.len() as u8);
    for (id, depth) in nodes {
        output.extend([id.0 as u8, depth as u8]);
        match tree.node(id).unwrap() {
            DockNode::Leaf(leaf) => {
                output.extend([
                    0,
                    leaf.is_persistent() as u8,
                    leaf.active().map_or(255, |id| id.0 as u8),
                    leaf.tabs().len() as u8,
                ]);
                for tab in leaf.tabs() {
                    output.extend([tab.id.0 as u8, tab.panel.as_str().as_bytes()[0]]);
                }
            }
            DockNode::Split(split) => {
                output.extend([
                    if split.orientation() == ControlOrientation::Horizontal {
                        1
                    } else {
                        2
                    },
                    split.children().len() as u8,
                ]);
                for c in split.children() {
                    output.push(c.node.0 as u8);
                    output.extend(c.size.to_le_bytes());
                }
            }
        }
    }
}

fn main() -> io::Result<()> {
    let mut out = Vec::new();
    let edges = [
        DockEdge::Left,
        DockEdge::Right,
        DockEdge::Top,
        DockEdge::Bottom,
    ];
    let mut state = 19u32;
    let mut next = || {
        state = state.wrapping_mul(1664525).wrapping_add(1013904223);
        (state >> 8) as usize
    };
    for _ in 0..256 {
        let mut t = DockTree::new();
        for step in 0..32 {
            let leaves = t.leaves().map(|(id, _)| id).collect::<Vec<_>>();
            let tabs = t.tabs().map(|(_, tab)| tab.id).collect::<Vec<_>>();
            let mut to = leaves[next() % leaves.len()];
            let tab = if tabs.is_empty() {
                DockTabId(255)
            } else {
                tabs[next() % tabs.len()]
            };
            let op = if tabs.is_empty() {
                0
            } else if step < 4 {
                1
            } else {
                next() % 10
            };
            let arg = next() % 8;
            let edge = edges[arg % 4];
            let panel = if arg < 4 { "A" } else { "B" };
            match op {
                0 | 9 => {
                    t.add_tab(to, panel).unwrap();
                }
                1 | 2 => {
                    if op == 2 {
                        to = t.root();
                    }
                    t.split(to, edge, panel).unwrap();
                }
                3 => {
                    t.move_tab(tab, to, Some(arg)).unwrap();
                }
                4 => {
                    t.move_tab_to_edge(tab, to, edge).unwrap();
                }
                5 => {
                    t.remove_tab(tab).unwrap();
                }
                6 => {
                    to = t.find_leaf_for_tab(tab).unwrap();
                    t.set_active(to, tab).unwrap();
                }
                7 => {
                    t.set_persistent(to, arg % 2 == 0).unwrap();
                    t.simplify();
                }
                _ => {
                    if let Some(parent) = t.parent_of(to) {
                        to = parent;
                        let count = t.node(to).unwrap().as_split().unwrap().children().len();
                        let sizes = (0..count)
                            .map(|i| (1 + (i + arg) % 7) as f32)
                            .collect::<Vec<_>>();
                        t.set_sizes(to, &sizes).unwrap();
                    }
                }
            }
            let x = (next() % 17) as u8;
            let y = (next() % 17) as u8;
            let zone = DockDropZone::at(Vec2 {
                x: x as f32 / 16.,
                y: y as f32 / 16.,
            });
            let drop = match zone {
                DockDropZone::Center => 4,
                DockDropZone::Edge(e) => edges.iter().position(|v| *v == e).unwrap() as u8,
            };
            out.extend([op as u8, to.0 as u8, tab.0 as u8, arg as u8, x, y, drop]);
            snapshot(&t, &mut out);
        }
    }
    io::stdout().lock().write_all(&out)
}
