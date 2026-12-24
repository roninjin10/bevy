//! Run the pinned level and visibility traversals with two shapes of the same tree.
use std::io::{self, Write};
type Entity = u8;
struct ChildrenQuery([Vec<Entity>; 12]);
impl ChildrenQuery {
    fn get(&self, id: Entity) -> Result<&[Entity], ()> {
        let children = &self.0[id as usize];
        if children.is_empty() {
            Err(())
        } else {
            Ok(children)
        }
    }
}
struct ContainerQuery;
impl ContainerQuery {
    fn contains(&self, id: Entity) -> bool {
        id >= 7
    }
}
struct RowQuery(u32);
impl RowQuery {
    fn contains(&self, id: Entity) -> bool {
        (1..=6).contains(&id)
    }
    fn get(&self, id: Entity) -> Result<((), bool, bool), ()> {
        if !self.contains(id) {
            return Err(());
        }
        let bit = 1 << (id - 1);
        Ok(((), self.0 & bit != 0, self.0 & (bit << 6) != 0))
    }
}
include!("../../.blood/reference/tree_rows.rs");

fn main() -> io::Result<()> {
    let mut out = io::BufWriter::new(io::stdout().lock());
    for i in 0..8192u32 {
        let mut children = ChildrenQuery(Default::default());
        for (child, parent) in [
            (7, 0),
            (1, 7),
            (6, 7),
            (8, 1),
            (2, 8),
            (3, 8),
            (9, 2),
            (10, 9),
            (4, 10),
            (11, if i < 4096 { 3 } else { 4 }),
            (5, 11),
        ] {
            children.0[parent].push(child);
        }
        let rows = RowQuery(i);
        let mut visible = Vec::new();
        let mut levels = Vec::new();
        visible_rows(0, &children, &rows, &ContainerQuery, &mut visible);
        collect_levels(0, 0, &children, &ContainerQuery, &rows, &mut levels);
        visible.resize(6, 0);
        out.write_all(&visible)?;
        levels.sort();
        for (_, level) in levels {
            out.write_all(&[level as u8])?;
        }
    }
    out.flush()
}
