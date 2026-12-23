use bevy_reflect::{FromReflect, PartialReflect, Reflect, ReflectPath, TypeInfo};
use std::{
    collections::{BTreeMap, HashSet},
    io::{self, Write},
};

#[derive(Reflect, Default)]
struct Bag {
    entries: BTreeMap<i16, Vec<u32>>,
    members: HashSet<i16>,
}

fn main() -> io::Result<()> {
    let mut out = io::BufWriter::new(io::stdout().lock());
    let keys = [i16::MIN, -137, -1, 0, 1, 32, 255, i16::MAX];
    for bits in 0..256u32 {
        let mut bag = Bag::default();
        for (i, key) in keys.iter().copied().enumerate() {
            if bits & (1 << i) != 0 {
                bag.entries.insert(key, vec![bits, i as u32]);
                bag.members.insert(key);
            }
        }
        let mut tree = bag.to_dynamic().unwrap();
        let entries = "entries".reflect_element(tree.as_ref()).unwrap();
        let members = "members".reflect_element(tree.as_ref()).unwrap();
        let TypeInfo::Map(m) = entries.get_represented_type_info().unwrap() else {
            unreachable!()
        };
        let TypeInfo::Set(s) = members.get_represented_type_info().unwrap() else {
            unreachable!()
        };
        writeln!(
            out,
            "{} {} {} {} {}",
            m.key_ty().short_path(),
            m.value_ty().short_path(),
            s.value_ty().short_path(),
            BTreeMap::<u16, Vec<u32>>::from_reflect(entries).is_some(),
            HashSet::<u16>::from_reflect(members).is_some()
        )?;
        for key in keys {
            let path = format!("entries[\"{key}\"][1]");
            if let Ok(child) = path.as_str().reflect_element_mut(tree.as_mut()) {
                *child.try_downcast_mut::<u32>().unwrap() += 500;
            }
            let member = format!("members[\"{key}\"]");
            let lookup = member
                .as_str()
                .reflect_element(tree.as_ref())
                .ok()
                .and_then(|v| v.try_downcast_ref::<i16>())
                .copied();
            let updated = Bag::from_reflect(tree.as_ref()).unwrap();
            let pair = updated
                .entries
                .get(&key)
                .map(|v| format!("{} {}", v[0], v[1]))
                .unwrap_or_else(|| "-".into());
            writeln!(
                out,
                "{pair} {} {}",
                lookup == Some(key),
                updated.members.contains(&key)
            )?;
        }
    }
    out.flush()
}
