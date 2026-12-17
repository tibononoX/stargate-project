use std::fmt::Write;

use naga::{Handle, Type, TypeInner};

use super::type_text;
use crate::wgsl::Parsed;

/// A rule's own structs, those it is not given: as one has them, and as the eight do (`Water_`, `Water_W`).
pub fn written(p: &Parsed, given: &[&str], used: impl Fn(Handle<Type>) -> bool) -> Result<String, String> {
    let mut out = String::new();
    for (h, t) in p.module.types.iter() {
        let (Some(name), TypeInner::Struct { members, .. }) = (&t.name, &t.inner) else { continue };
        if given.contains(&name.as_str()) || !used(h) {
            continue;
        }
        let names: Vec<&str> = members.iter().filter_map(|m| m.name.as_deref()).collect();
        for (differs, of) in [(false, name.clone()), (true, format!("{name}W"))] {
            let fields = members.iter().zip(&names).map(|(m, n)| Ok(format!("pub {n}: {}", type_text(p, m.ty, differs)?))).collect::<Result<Vec<_>, String>>()?;
            writeln!(out, "#[derive(Clone, Copy)]\npub struct {of} {{ {} }}", fields.join(", ")).ok();
        }
        let each = |f: &dyn Fn(&str) -> String| names.iter().map(|n| format!("{n}: {}", f(n))).collect::<Vec<_>>().join(", ");
        writeln!(
            out,
            "impl Pick<{name}W> for M8 {{ #[inline(always)] fn pick(self, yes: {name}W, no: {name}W) -> {name}W {{ {name}W {{ {} }} }} }}\nimpl Wide for {name} {{ type W = {name}W;\n#[inline(always)] fn wide(self) -> {name}W {{ {name}W {{ {} }} }}\n#[inline(always)] fn lanes(f: impl Fn(usize) -> {name}) -> {name}W {{ {name}W {{ {} }} }} }}",
            each(&|n| format!("self.pick(yes.{n}, no.{n})")),
            each(&|n| format!("self.{n}.wide()")),
            each(&|n| format!("Wide::lanes(|k| f(k).{n})")),
        )
        .ok();
    }
    Ok(out)
}

/// The structs some functions hold, take or give.
pub fn used(p: &Parsed, funs: &[super::same::Fun]) -> std::collections::HashSet<Handle<Type>> {
    let mut got = std::collections::HashSet::new();
    let mut todo: Vec<Handle<Type>> = Vec::new();
    for f in funs {
        let f = &p.module.functions[*f];
        todo.extend(f.local_variables.iter().map(|(_, l)| l.ty).chain(f.arguments.iter().map(|a| a.ty)).chain(f.result.iter().map(|r| r.ty)));
        todo.extend(f.expressions.iter().filter_map(|(_, e)| if let naga::Expression::Compose { ty, .. } = e { Some(*ty) } else { None }));
    }
    while let Some(t) = todo.pop() {
        if got.insert(t) {
            match &p.module.types[t].inner {
                TypeInner::Struct { members, .. } => todo.extend(members.iter().map(|m| m.ty)),
                TypeInner::Array { base, .. } | TypeInner::Pointer { base, .. } => todo.push(*base),
                _ => {}
            }
        }
    }
    got
}
