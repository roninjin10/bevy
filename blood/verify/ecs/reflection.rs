use bevy_reflect::{GetTypeRegistration, Reflect, TypeRegistry};
use std::{
    any::TypeId,
    io::{self, Write},
};

#[derive(Reflect)]
#[type_path = "audio"]
#[type_name = "Node"]
struct Clip(f32);

#[derive(Reflect)]
#[type_path = "scene"]
#[type_name = "Node"]
struct Photo(f32);

#[derive(Reflect)]
struct Mixer {
    clips: Vec<Clip>,
    muted: bool,
}

#[derive(Reflect)]
enum Root {
    Empty,
    Audio(Option<Mixer>),
    Visual { node: Photo, volume: f32 },
}

fn snapshot(reg: &TypeRegistry, out: &mut impl Write) -> io::Result<()> {
    let ids = [
        TypeId::of::<Clip>(),
        TypeId::of::<Photo>(),
        TypeId::of::<Mixer>(),
        TypeId::of::<Root>(),
        TypeId::of::<f32>(),
        TypeId::of::<bool>(),
        TypeId::of::<Option<Mixer>>(),
        TypeId::of::<Vec<Clip>>(),
    ];
    let mut bits = 0;
    for (i, id) in ids.iter().enumerate() {
        if reg.contains(*id) {
            bits |= 1 << i;
        }
    }
    let mut short = 0;
    for (i, name) in ["Node", "Mixer", "Root", "f32"].into_iter().enumerate() {
        if reg.is_ambiguous(name) {
            short |= 1 << i;
        }
        if reg.get_with_short_type_path(name).is_some() {
            short |= 16 << i;
        }
    }
    let mut full = 0;
    for (i, name) in ["audio::Node", "scene::Node"].into_iter().enumerate() {
        if reg
            .get_with_type_path(name)
            .is_some_and(|r| r.type_id() == ids[i])
        {
            full |= 1 << i;
        }
    }
    out.write_all(&[reg.iter().count() as u8, bits, short, full])
}

fn main() -> io::Result<()> {
    let mut out = io::BufWriter::new(io::stdout().lock());
    for mode in 0..64 {
        let mut reg = TypeRegistry::empty();
        if mode & 1 != 0 {
            reg.add_registration(Mixer::get_type_registration());
        }
        if mode & 2 != 0 {
            reg.register::<Clip>();
        }
        if mode & 4 != 0 {
            reg.overwrite_registration(Photo::get_type_registration());
        }
        snapshot(&reg, &mut out)?;
        if mode & 8 != 0 {
            reg.add_registration(Root::get_type_registration());
        }
        if mode & 16 != 0 {
            reg.register::<Mixer>();
        }
        snapshot(&reg, &mut out)?;
        reg.register::<Root>();
        snapshot(&reg, &mut out)?;
        if mode & 32 != 0 {
            reg.overwrite_registration(Clip::get_type_registration());
        }
        reg.register::<Root>();
        snapshot(&reg, &mut out)?;
    }
    out.flush()
}
