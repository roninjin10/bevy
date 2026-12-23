use bevy_reflect::{enums::VariantInfo, Reflect, TypeInfo, Typed};
use std::io::{self, Write};

#[derive(Reflect)]
struct Panel<T> {
    visible: bool,
    #[reflect(ignore)]
    _stamp: i16,
    content: T,
    padding: f32,
}
#[derive(Reflect)]
struct Point(f32, #[reflect(ignore)] (), f32);

#[derive(Reflect)]
enum Action<T> {
    Idle,
    Move(f32, f32),
    Set(T),
    Tint {
        alpha: u8,
    },
    Change {
        x: u32,
        #[reflect(ignore)]
        _cache: i16,
        y: i64,
    },
    Hidden {
        #[reflect(ignore)]
        _cache: u64,
    },
}

fn describe<T: Typed>(out: &mut impl Write) -> io::Result<()> {
    let info = T::type_info();
    writeln!(out, "{} {}", info.ty().short_path(), info.kind())?;
    match info {
        TypeInfo::Struct(s) => {
            for f in s.iter() {
                writeln!(
                    out,
                    "{} {} {}",
                    s.index_of(f.name()).unwrap(),
                    f.name(),
                    f.ty().short_path()
                )?;
            }
        }
        TypeInfo::TupleStruct(s) => {
            for f in s.iter() {
                writeln!(out, "{} - {}", f.index(), f.ty().short_path())?;
            }
        }
        TypeInfo::Enum(e) => {
            for v in e.iter() {
                writeln!(
                    out,
                    "{} {} {:?}",
                    e.index_of(v.name()).unwrap(),
                    v.name(),
                    v.variant_type()
                )?;
                match v {
                    VariantInfo::Unit(_) => {}
                    VariantInfo::Tuple(t) => {
                        for f in t.iter() {
                            writeln!(out, "{} - {}", f.index(), f.ty().short_path())?;
                        }
                    }
                    VariantInfo::Struct(s) => {
                        for f in s.iter() {
                            writeln!(
                                out,
                                "{} {} {}",
                                s.index_of(f.name()).unwrap(),
                                f.name(),
                                f.ty().short_path()
                            )?;
                        }
                    }
                }
            }
        }
        TypeInfo::Tuple(s) => {
            for f in s.iter() {
                writeln!(out, "{} - {}", f.index(), f.ty().short_path())?;
            }
        }
        TypeInfo::List(l) => writeln!(out, "item {}", l.item_ty().short_path())?,
        TypeInfo::Opaque(_) => {}
        other => panic!("unexpected {other:?}"),
    }
    Ok(())
}

fn main() -> io::Result<()> {
    let mut out = io::BufWriter::new(io::stdout().lock());
    describe::<()>(&mut out)?;
    describe::<f32>(&mut out)?;
    describe::<Point>(&mut out)?;
    describe::<Panel<Point>>(&mut out)?;
    describe::<Panel<Option<Vec<i64>>>>(&mut out)?;
    describe::<Action<u32>>(&mut out)?;
    describe::<Action<Panel<Point>>>(&mut out)?;
    describe::<Vec<Action<u8>>>(&mut out)?;
    describe::<Option<Panel<u8>>>(&mut out)?;
    out.flush()
}
