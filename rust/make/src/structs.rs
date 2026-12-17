use std::fmt::Write;

use naga::{ArraySize, Handle, Type, TypeInner};

use crate::wgsl::Parsed;

/// The structs the card is given, as Rust has them: the same bytes, checked as they are compiled.
pub fn written(p: &Parsed, names: &[&str]) -> Result<String, String> {
    Ok(each(p, names)?.into_iter().map(|(_, text)| text).collect())
}
/// The same, one by one.
pub fn each(p: &Parsed, names: &[&str]) -> Result<Vec<(String, String)>, String> {
    let mut all = Vec::new();
    for (_, t) in p.module.types.iter() {
        let (Some(name), TypeInner::Struct { members, span }) = (&t.name, &t.inner) else { continue };
        if !names.contains(&name.as_str()) {
            continue;
        }
        let mut out = String::new();
        let (mut fields, mut checks, mut parts, mut at, mut pads) = (String::new(), String::new(), String::new(), 0, 0);
        for m in members {
            let field = m.name.as_deref().ok_or("a part without a name")?;
            pad(&mut fields, &mut pads, m.offset - at);
            writeln!(fields, "    pub {field}: {},", field_type(p, m.ty)?).ok();
            writeln!(checks, "    assert!(core::mem::offset_of!({name}, {field}) == {});", m.offset).ok();
            write!(parts, "{}, ", part(p, field, m)).ok();
            at = m.offset + p.module.types[m.ty].inner.size(p.module.to_ctx());
        }
        pad(&mut fields, &mut pads, span - at);
        writeln!(out, "#[derive(Clone, Copy, Debug, PartialEq, base::bytemuck::Pod, base::bytemuck::Zeroable)]\n#[bytemuck(crate = \"base::bytemuck\")]\n#[repr(C)]\npub struct {name} {{\n{fields}}}").ok();
        writeln!(out, "const _: () = {{\n    assert!(core::mem::size_of::<{name}>() == {span});\n{checks}}};").ok();
        writeln!(out, "impl {name} {{\n    /// Its parts, by name: to be filled from text.\n    pub const PARTS: &'static [Part] = &[{parts}];\n}}").ok();
        all.push((name.clone(), out));
    }
    Ok(all)
}

/// A part as `base::num::Part` has it: its name, where it is, how many numbers one of them is, how many there are, from one to the next, whether whole.
fn part(p: &Parsed, name: &str, m: &naga::StructMember) -> String {
    let (mut t, mut many, mut step) = (&p.module.types[m.ty].inner, 1, 16);
    if let TypeInner::Array { base, size: ArraySize::Constant(n), stride } = t {
        (t, many, step) = (&p.module.types[*base].inner, n.get(), *stride);
    }
    let each = match t {
        TypeInner::Vector { size, .. } => *size as u32,
        TypeInner::Matrix { columns, rows, .. } => {
            many *= *columns as u32;
            *rows as u32
        }
        _ => 1,
    };
    let whole = matches!(t.scalar_kind(), Some(naga::ScalarKind::Sint | naga::ScalarKind::Uint));
    format!("Part {{ name: {name:?}, at: {}, each: {each}, many: {many}, step: {step}, whole: {whole} }}", m.offset)
}

fn pad(fields: &mut String, pads: &mut usize, bytes: u32) {
    if bytes > 0 {
        writeln!(fields, "    pub pad{pads}: [u32; {}],", bytes / 4).ok();
        *pads += 1;
    }
}

fn field_type(p: &Parsed, t: Handle<Type>) -> Result<String, String> {
    let of = |s: naga::Scalar| crate::rules::kind(s, false);
    Ok(match &p.module.types[t].inner {
        TypeInner::Scalar(s) => of(*s)?.into(),
        TypeInner::Vector { size, scalar } => format!("V{}<{}>", *size as u8, of(*scalar)?),
        TypeInner::Matrix { columns, rows, .. } if *rows as u8 == 3 => format!("[Pad; {}]", *columns as u8),
        TypeInner::Matrix { columns, rows, scalar } => format!("[V{}<{}>; {}]", *rows as u8, of(*scalar)?, *columns as u8),
        TypeInner::Array { base, size: ArraySize::Constant(n), stride } => {
            let inner = &p.module.types[*base].inner;
            let each = if *stride == 16 && inner.size(p.module.to_ctx()) == 12 {
                if inner.scalar_kind() == Some(naga::ScalarKind::Sint) { "Pad<i32>".into() } else { "Pad".into() }
            } else {
                field_type(p, *base)?
            };
            if *stride != 16 && inner.size(p.module.to_ctx()) != *stride {
                return Err("a list with holes in it".into());
            }
            format!("[{each}; {n}]")
        }
        TypeInner::Struct { .. } => p.module.types[t].name.clone().ok_or("a struct without a name")?,
        other => return Err(format!("a block of {other:?}")),
    })
}
