use bevy_reflect::{TypePath, TypePathTable};
use std::{
    io::{self, Write},
    marker::PhantomData,
};

#[derive(TypePath)]
#[type_path = "game::asset"]
#[type_name = "Texture"]
struct Image;

#[derive(TypePath)]
#[type_path = "game"]
struct Texture;

#[derive(TypePath)]
#[type_path = "game::scene"]
struct Pair<A, B>(B, A);

#[derive(TypePath)]
#[type_path = "game::tags"]
struct Tag<A>(PhantomData<A>);

fn record<T: TypePath>(out: &mut impl Write) -> io::Result<()> {
    let t = TypePathTable::of::<T>();
    for field in [
        Some(t.path()),
        Some(t.short_path()),
        t.ident(),
        t.module_path(),
        t.crate_name(),
    ] {
        writeln!(out, "{}", field.unwrap_or("-").replace("::", "."))?;
    }
    Ok(())
}

fn main() -> io::Result<()> {
    let mut out = io::BufWriter::new(io::stdout().lock());
    record::<()>(&mut out)?;
    record::<bool>(&mut out)?;
    record::<u8>(&mut out)?;
    record::<i64>(&mut out)?;
    record::<f32>(&mut out)?;
    record::<Image>(&mut out)?;
    record::<Texture>(&mut out)?;
    record::<Pair<Image, Texture>>(&mut out)?;
    record::<Tag<Pair<u8, Image>>>(&mut out)?;
    record::<Pair<Pair<Image, Tag<f32>>, Tag<Tag<Texture>>>>(&mut out)?;
    record::<(Image, (Texture, u32))>(&mut out)?;
    out.flush()
}
