use bevy_reflect::{
    enums::{DynamicEnum, DynamicVariant},
    std_traits::ReflectDefault,
    structs::DynamicStruct,
    tuple::DynamicTuple,
    tuple_struct::DynamicTupleStruct,
    FromReflect, PartialReflect, Reflect,
};
use std::io::{self, Write};

#[derive(Reflect)]
struct Required {
    level: u32,
    #[reflect(default)]
    active: bool,
    #[reflect(ignore)]
    cache: u32,
}

#[derive(Reflect)]
#[reflect(Default)]
struct Prefs {
    level: u32,
    #[reflect(default)]
    active: bool,
    #[reflect(ignore)]
    cache: u32,
}

impl Default for Prefs {
    fn default() -> Self {
        Self {
            level: 60,
            active: true,
            cache: 11,
        }
    }
}

#[derive(Reflect)]
struct Coord(i32, #[reflect(ignore)] u32, #[reflect(default)] i32);

#[derive(Reflect)]
enum Change<T> {
    Reset,
    Set(T),
    Configure {
        level: u32,
        #[reflect(default)]
        active: bool,
        #[reflect(ignore)]
        cache: u32,
    },
}

fn config(i: u32) -> DynamicStruct {
    let mut fields = DynamicStruct::default();
    fields.insert("extra", 42u8);
    fields.insert("cache", 13u32);
    match i % 4 {
        1 => fields.insert("level", i + 7),
        2 => fields.insert("level", i as i32),
        3 => fields.insert("level", u32::MAX),
        _ => {}
    }
    match i / 4 % 4 {
        1 => fields.insert("active", true),
        2 => fields.insert("active", false),
        3 => fields.insert("active", 1u8),
        _ => {}
    }
    fields
}

fn change(v: &dyn PartialReflect) -> String {
    match Change::<u32>::from_reflect(v) {
        Some(Change::Reset) => "reset".into(),
        Some(Change::Set(x)) => format!("set {x}"),
        Some(Change::Configure {
            level,
            active,
            cache,
        }) => format!("config {level} {active} {cache}"),
        None => "-".into(),
    }
}

fn main() -> io::Result<()> {
    let mut out = io::BufWriter::new(io::stdout().lock());
    for i in 0..16u32 {
        let fields = config(i);
        let required = Required::from_reflect(&fields)
            .map(|p| format!("{} {} {}", p.level, p.active, p.cache))
            .unwrap_or_else(|| "-".into());
        let p = Prefs::from_reflect(&fields).unwrap();
        writeln!(out, "{required}|{} {} {}", p.level, p.active, p.cache)?;
        let mut pair = DynamicTupleStruct::default();
        if i & 1 != 0 {
            pair.insert(i as i32);
        }
        if i & 2 != 0 {
            pair.insert(-9i32);
        }
        if i & 4 != 0 {
            pair.insert(false);
        }
        if i & 8 != 0 {
            pair.insert(99i32);
        }
        let item = Coord::from_reflect(&pair)
            .map(|p| format!("{} {} {}", p.0, p.1, p.2))
            .unwrap_or_else(|| "-".into());
        writeln!(out, "{item}")?;
        for name in ["Reset", "Set", "Configure", "Unknown"] {
            for shape in 0..4 {
                let data = match shape {
                    0 => DynamicVariant::Unit,
                    1 => {
                        let mut t = DynamicTuple::default();
                        t.insert(i);
                        DynamicVariant::Tuple(t)
                    }
                    2 => DynamicVariant::Struct(config(i)),
                    _ => {
                        let mut f = DynamicStruct::default();
                        f.insert("level", i);
                        DynamicVariant::Struct(f)
                    }
                };
                let v = DynamicEnum::new_with_index(99, name, data);
                writeln!(out, "{}", change(&v))?;
            }
        }
    }
    Ok(())
}
