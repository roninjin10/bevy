use bevy_reflect::{enums::DynamicEnum, structs::DynamicStruct, PartialReflect, Reflect};
use std::{
    cmp::Ordering,
    collections::{BTreeMap, HashSet},
    io::{self, Write},
};

#[derive(Reflect)]
struct Pair(i32, i32);

fn point(x: i32, y: i32, reverse: bool) -> DynamicStruct {
    let mut p = DynamicStruct::default();
    if reverse {
        p.insert("y", y);
    }
    p.insert("x", x);
    if !reverse {
        p.insert("y", y);
    }
    p
}

fn main() -> io::Result<()> {
    let mut out = io::BufWriter::new(io::stdout().lock());
    let mut values: Vec<Box<dyn PartialReflect>> = Vec::new();
    let mut add = |v: &dyn PartialReflect| values.push(v.to_dynamic().unwrap());
    add(&false);
    add(&true);
    add(&0u8);
    add(&0i32);
    add(&-1i32);
    add(&-0.0f32);
    add(&0f32);
    add(&f32::NAN);
    add(&f32::INFINITY);
    add(&String::from("abc"));
    add(&String::from("λ"));
    add(&());
    add(&(1i32,));
    add(&(1i32, 2i32));
    add(&(1i32, 3i32));
    add(&Pair(1, 2));
    add(&Pair(1, 3));
    add(&None::<i32>);
    add(&Some(1i32));
    add(&Some(2i32));
    for (i, (x, y)) in [(1, 2), (2, 1), (1, 3), (1, 2)].into_iter().enumerate() {
        for reverse in [false, true] {
            let p = point(x, y, reverse);
            add(&p);
            add(&DynamicEnum::new_with_index(i, "Point", p));
        }
    }
    for a in [vec![], vec![1], vec![1, 2], vec![2, 1], vec![1, 2, 3]] {
        add(&a);
    }
    add(&[1i32]);
    add(&[1i32, 2]);
    add(&[2i32, 1]);
    for (x, y) in [(1, 2), (2, 1), (1, 3)] {
        add(&BTreeMap::from([(1, x), (2, y)]));
        add(&HashSet::from([x, y]));
    }
    eprintln!("{} dynamic values", values.len());
    for a in &values {
        for b in &values {
            let eq = match a.reflect_partial_eq(b.as_ref()) {
                Some(true) => 1,
                Some(false) => 0,
                None => 2,
            };
            let order = match a.reflect_partial_cmp(b.as_ref()) {
                None => 0,
                Some(Ordering::Equal) => 1,
                Some(Ordering::Less) => 2,
                Some(Ordering::Greater) => 3,
            };
            out.write_all(&[eq, order])?;
        }
    }
    out.flush()
}
