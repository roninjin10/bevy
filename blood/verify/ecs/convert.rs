use bevy_reflect::{PartialReflect, Reflect, ReflectCloneError, ReflectPath, ReflectRef};
use std::io::{self, Write};

include!("reflected_types.rs");

// A partially reflected opaque type with no clone implementation. The
// default PartialReflect methods determine the result of conversion.
#[derive(bevy_reflect::TypePath)]
struct Blob;
impl PartialReflect for Blob {
    fn get_represented_type_info(&self) -> Option<&'static bevy_reflect::TypeInfo> {
        None
    }
    fn into_partial_reflect(self: Box<Self>) -> Box<dyn PartialReflect> {
        self
    }
    fn as_partial_reflect(&self) -> &dyn PartialReflect {
        self
    }
    fn as_partial_reflect_mut(&mut self) -> &mut dyn PartialReflect {
        self
    }
    fn try_into_reflect(self: Box<Self>) -> Result<Box<dyn Reflect>, Box<dyn PartialReflect>> {
        Err(self)
    }
    fn try_as_reflect(&self) -> Option<&dyn Reflect> {
        None
    }
    fn try_as_reflect_mut(&mut self) -> Option<&mut dyn Reflect> {
        None
    }
    fn try_apply(&mut self, value: &dyn PartialReflect) -> Result<(), bevy_reflect::ApplyError> {
        Err(bevy_reflect::ApplyError::MismatchedTypes {
            from_type: value.reflect_type_path().into(),
            to_type: "Blob".into(),
        })
    }
    fn reflect_ref(&self) -> ReflectRef<'_> {
        ReflectRef::Opaque(self)
    }
    fn reflect_mut(&mut self) -> bevy_reflect::ReflectMut<'_> {
        bevy_reflect::ReflectMut::Opaque(self)
    }
    fn reflect_owned(self: Box<Self>) -> bevy_reflect::ReflectOwned {
        bevy_reflect::ReflectOwned::Opaque(self)
    }
}

fn describe(v: &dyn PartialReflect) -> String {
    let ty = v.get_represented_type_info().unwrap().ty().short_path();
    let data = match v.reflect_ref() {
        ReflectRef::Struct(s) => s.field_len().to_string(),
        ReflectRef::TupleStruct(t) => t.field_len().to_string(),
        ReflectRef::List(l) => l.len().to_string(),
        ReflectRef::Enum(e) => format!(
            "{} {} {} {:?}",
            e.field_len(),
            e.variant_index(),
            e.variant_name(),
            e.variant_type()
        ),
        ReflectRef::Opaque(_) => {
            if let Some(f) = v.try_downcast_ref::<f32>() {
                f.to_bits().to_string()
            } else {
                format!("{v:?}")
            }
        }
        _ => unreachable!(),
    };
    format!("{ty} {} {} {data}", v.reflect_kind(), v.is_dynamic())
}

fn main() -> io::Result<()> {
    let mut out = io::BufWriter::new(io::stdout().lock());
    for i in 0..8u8 {
        let source = Panel {
            visible: i % 2 == 0,
            _stamp: 999,
            content: vec![
                None,
                Some(Action::Idle),
                Some(Action::Move(-0.0, i as f32)),
                Some(Action::Set(Point(-2.25, (), 3.75))),
                Some(Action::Tint { alpha: 255 - i }),
                Some(Action::Change {
                    x: 900 + i as u32,
                    _cache: -2,
                    y: i64::MIN + i as i64,
                }),
                Some(Action::Hidden { _cache: 42 }),
            ],
            padding: 0.5,
        };
        let root = source.to_dynamic().unwrap();
        let mut visit = |path: &str| -> io::Result<()> {
            let value = path.reflect_element(root.as_ref()).unwrap();
            writeln!(out, "{path}|{}", describe(value))
        };
        for path in ["", "visible", "content", "padding", "#1[0]"] {
            visit(path)?;
        }
        for (index, fields) in ["", ".0 .1", ".0 .0.0 .0.1", "alpha", "x y", ""]
            .iter()
            .enumerate()
        {
            let path = format!("content[{}]", index + 1);
            visit(&path)?;
            visit(&format!("{path}.0"))?;
            for field in fields.split_whitespace() {
                let dot = if field.starts_with('.') { "" } else { "." };
                visit(&format!("{path}.0{dot}{field}"))?;
            }
        }
    }
    let mut list = bevy_reflect::list::DynamicList::default();
    list.push(9u32);
    list.push(Blob);
    let err = list.to_dynamic().unwrap_err();
    let ReflectCloneError::NotImplemented { type_path } = err else {
        panic!("{err:?}")
    };
    writeln!(
        out,
        "NotImplemented|{}",
        type_path.rsplit("::").next().unwrap()
    )
}
