use bevy_reflect::{PartialReflect, Reflect, ReflectPath};
use std::{
    collections::{BTreeMap, HashSet},
    io::{self, Write},
};

#[derive(Reflect)]
struct Point(u32, u32);

#[derive(Reflect)]
enum Item {
    Unit,
    Pair(u32, u32),
    Named { x: u32, y: u32 },
}

#[derive(Reflect)]
struct Root {
    tuple: (u32, Point),
    items: Vec<Item>,
    pair: [u32; 2],
    map: BTreeMap<i8, u32>,
    names: BTreeMap<String, u32>,
    set: HashSet<u32>,
    value: u32,
}

fn report(value: &dyn PartialReflect) -> String {
    if let Some(v) = value.try_downcast_ref::<u32>() {
        return v.to_string();
    }
    value.reflect_kind().to_string()
}

fn main() -> io::Result<()> {
    let mut out = io::BufWriter::new(io::stdout().lock());
    let mut root = Root {
        tuple: (1, Point(2, 3)),
        items: vec![Item::Unit, Item::Pair(4, 5), Item::Named { x: 6, y: 7 }],
        pair: [8, 9],
        map: BTreeMap::from([(-128, 10), (2, 11)]),
        names: BTreeMap::from([("a.b".to_string(), 12), ("雪".to_string(), 13)]),
        set: HashSet::from([14]),
        value: 15,
    };
    let bases = [
        "", "tuple", "tuple.1", "items", "items[0]", "items[1]", "items[2]", "pair", "map",
        "names", "set", "value", "#2", "#3", "#4", "#5", "#6", "missing", "items[9]",
    ];
    let tails = [
        "",
        ".0",
        ".1",
        ".4",
        ".x",
        ".y",
        ".absent",
        "#0",
        "#1",
        "#9",
        "[0]",
        "[1]",
        "[2]",
        "[7]",
        "[\"a.b\"]",
        "[\"雪\"]",
        "[\"-128\"]",
        "[\"+02\"]",
        "[\"128\"]",
        "[\"14\"]",
        "[\"4294967296\"]",
        ".0.",
        ".x..",
        "[bad]",
    ];
    for base in bases {
        for tail in tails {
            let path = format!("{base}{tail}");
            let read = path
                .as_str()
                .reflect_element(&root)
                .map(report)
                .unwrap_or_else(|e| e.to_string());
            let write = match path.as_str().reflect_element_mut(&mut root) {
                Ok(value) => {
                    if let Some(n) = value.try_downcast_mut::<u32>() {
                        *n += 100;
                    }
                    report(value)
                }
                Err(e) => e.to_string(),
            };
            writeln!(out, "{path}\t{read}\t{write}")?;
        }
    }
    out.flush()
}
