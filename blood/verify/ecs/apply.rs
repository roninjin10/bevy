use bevy_reflect::{
    enums::DynamicEnum, structs::DynamicStruct, tuple::DynamicTuple, PartialReflect, Reflect,
    ReflectRef,
};
use std::{
    collections::{BTreeMap, HashSet},
    io::{self, Write},
};

#[derive(Reflect)]
struct Pair(i32, i32);

fn samples() -> Vec<Box<dyn PartialReflect>> {
    let mut values = Vec::new();
    let mut add = |v: &dyn PartialReflect| values.push(v.to_dynamic().unwrap());
    add(&1i32);
    add(&2u32);
    add(&3i32);
    add(&vec![1]);
    add(&vec![2, 3]);
    add(&vec![4u32, 5]);
    add(&Vec::<i32>::new());
    add(&[1]);
    add(&[2, 3]);
    add(&[4, 5]);
    add(&(1, 2));
    add(&(9, 3u32));
    add(&Pair(4, 5));
    add(&Pair(6, 7));
    let mut xy = DynamicStruct::default();
    xy.insert("x", 1);
    xy.insert("y", 2);
    let mut yx = DynamicStruct::default();
    yx.insert("y", 9);
    yx.insert("x", 3u32);
    let mut yz = DynamicStruct::default();
    yz.insert("y", 7);
    yz.insert("z", 8);
    add(&xy);
    add(&yx);
    add(&yz);
    add(&DynamicStruct::default());
    add(&None::<i32>);
    add(&Some(5));
    add(&Some(6));
    add(&DynamicEnum::new_with_index(5, "Named", xy));
    add(&DynamicEnum::new_with_index(7, "Named", yx));
    let mut t = DynamicTuple::default();
    t.insert(17);
    add(&DynamicEnum::new_with_index(4, "Named", t));
    add(&DynamicEnum::new_with_index(2, "Other", yz));
    add(&BTreeMap::from([(1u8, vec![8, 9]), (2, vec![5])]));
    add(&BTreeMap::from([(1u8, vec![3]), (3, vec![2, 1])]));
    add(&BTreeMap::<u8, Vec<i32>>::new());
    add(&HashSet::from([1u8, 2]));
    add(&HashSet::from([2u8, 3]));
    add(&HashSet::<u8>::new());
    add(&vec![vec![1, 2], vec![3]]);
    assert_eq!(values.len(), 32);
    values
}

fn snapshot(v: &dyn PartialReflect) -> String {
    let mut result = String::new();
    match v.reflect_ref() {
        ReflectRef::Opaque(_) => {
            if let Some(n) = v.try_downcast_ref::<i32>() {
                return format!("i{n}");
            }
            if let Some(n) = v.try_downcast_ref::<u32>() {
                return format!("u{n}");
            }
            panic!("unexpected leaf")
        }
        ReflectRef::Struct(s) => {
            for i in 0..s.field_len() {
                result += &format!(
                    "{}={},",
                    s.name_at(i).unwrap(),
                    snapshot(s.field_at(i).unwrap())
                );
            }
        }
        ReflectRef::Enum(e) => {
            result += &format!(
                "{}:{}:{:?};",
                e.variant_name(),
                e.variant_index(),
                e.variant_type()
            );
            for i in 0..e.field_len() {
                result += &format!(
                    "{}={},",
                    e.name_at(i).unwrap_or(""),
                    snapshot(e.field_at(i).unwrap())
                );
            }
        }
        ReflectRef::Tuple(t) => {
            for item in t.iter_fields() {
                result += &format!("={},", snapshot(item));
            }
        }
        ReflectRef::TupleStruct(t) => {
            for item in t.iter_fields() {
                result += &format!("={},", snapshot(item));
            }
        }
        ReflectRef::List(l) => {
            for item in l.iter() {
                result += &format!("={},", snapshot(item));
            }
        }
        ReflectRef::Array(a) => {
            for item in a.iter() {
                result += &format!("={},", snapshot(item));
            }
        }
        ReflectRef::Map(m) => {
            for key in 1..=3u8 {
                if let Some(item) = m.get(&key) {
                    result += &format!("{key}={},", snapshot(item));
                }
            }
        }
        ReflectRef::Set(s) => {
            for key in 1..=3u8 {
                if s.get(&key).is_some() {
                    result += &format!("{key},");
                }
            }
        }
    }
    format!("{}[{result}]", v.reflect_kind())
}

fn main() -> io::Result<()> {
    let mut out = io::BufWriter::new(io::stdout().lock());
    let items = samples();
    for base in &items {
        for patch in &items {
            let mut dest = base.to_dynamic().unwrap();
            let status = match dest.try_apply(patch.as_ref()) {
                Ok(()) => "ok".into(),
                Err(err) => err.to_string(),
            };
            writeln!(out, "{status}|{}", snapshot(dest.as_ref()))?;
        }
    }
    out.flush()
}
