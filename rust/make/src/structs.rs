use std::fmt::Write;

use naga::{ArraySize, Handle, Type, TypeInner};

use crate::wgsl::Parsed;

/// The structs the card is given, as Rust has them: the same bytes, checked as they are compiled.
pub fn written(p: &Parsed, names: &[&str]) -> Result<String, String> {
    let mut out = String::new();
    for (_, t) in p.module.types.iter() {
        let (Some(name), TypeInner::Struct { members, span }) = (&t.name, &t.inner) else { continue };
        if !names.contains(&name.as_str()) {
            continue;
        }
        let (mut fields, mut checks, mut at, mut pads) = (String::new(), String::new(), 0, 0);
        for m in members {
            let field = m.name.as_deref().ok_or("a part without a name")?;
            pad(&mut fields, &mut pads, m.offset - at);
            writeln!(fields, "    pub {field}: {},", field_type(p, m.ty)?).ok();
            writeln!(checks, "    assert!(core::mem::offset_of!({name}, {field}) == {});", m.offset).ok();
            at = m.offset + p.module.types[m.ty].inner.size(p.module.to_ctx());
        }
        pad(&mut fields, &mut pads, span - at);
        writeln!(out, "#[derive(Clone, Copy, Debug, PartialEq, base::bytemuck::Pod, base::bytemuck::Zeroable)]\n#[bytemuck(crate = \"base::bytemuck\")]\n#[repr(C)]\npub struct {name} {{\n{fields}}}").ok();
        writeln!(out, "const _: () = {{\n    assert!(core::mem::size_of::<{name}>() == {span});\n{checks}}};").ok();
    }
    Ok(out)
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
            let each = if *stride == 16 && inner.size(p.module.to_ctx()) == 12 { "Pad".into() } else { field_type(p, *base)? };
            if *stride != 16 && inner.size(p.module.to_ctx()) != *stride {
                return Err("a list with holes in it".into());
            }
            format!("[{each}; {n}]")
        }
        TypeInner::Struct { .. } => p.module.types[t].name.clone().ok_or("a struct without a name")?,
        other => return Err(format!("a block of {other:?}")),
    })
}
