mod flow;
mod parts;
mod same;
#[cfg(test)]
mod tests;
mod text;

use std::collections::BTreeSet;
use std::fmt::Write;

use naga::{AddressSpace, Handle, Type, TypeInner, VectorSize};

use crate::wgsl::{Parsed, parsed};
use same::{Differs, Fun};

pub struct Entry {
    pub name: &'static str,
    /// Its arguments that are the same for the eight.
    pub same: &'static [&'static str],
}

pub(crate) struct Writer<'a> {
    p: &'a Parsed,
    d: Differs,
    eight: bool,
    /// What is asked for from outside.
    asked: Vec<Fun>,
    out: String,
}

/// A rule's text as Rust, twice: `one` point at a time, and `eight`.
/// What it is given comes apart, each struct by its name: several rules may share one.
pub fn written(name: &str, text: &str, entries: &[Entry]) -> Result<(Vec<(String, String)>, String), String> {
    let p = parsed(name, text)?;
    let mut out = String::new();
    let given: Vec<&str> = p.module.global_variables.iter().filter(|(_, g)| g.space != AddressSpace::Private).filter_map(|(_, g)| p.module.types[g.ty].name.as_deref()).collect();
    let blocks = crate::structs::each(&p, &given)?;
    constants(&p, &mut out)?;
    let funs = entries
        .iter()
        .map(|e| {
            let (h, f) = p.module.functions.iter().find(|(_, f)| f.name.as_deref() == Some(e.name)).ok_or(format!("{name}: no {}", e.name))?;
            let same = f.arguments.iter().enumerate().filter(|(_, a)| e.same.contains(&a.name.as_deref().unwrap_or(""))).map(|(k, _)| k as u32).collect();
            Ok((h, same))
        })
        .collect::<Result<Vec<(Fun, Vec<u32>)>, String>>()?;
    let all: Vec<Fun> = reached(&p, &funs).into_iter().collect();
    let used = parts::used(&p, &all);
    out += &parts::written(&p, &given, |t| used.contains(&t))?;
    for eight in [false, true] {
        let mut w = Writer { asked: funs.iter().map(|(h, _)| *h).collect(), p: &p, d: if eight { Differs::of(&p.module, &funs) } else { Differs::default() }, eight, out: String::new() };
        w.module(&reached(&p, &funs)).map_err(|e| format!("{name}: {e}"))?;
        out += &w.out;
    }
    Ok((blocks, out))
}

fn reached(p: &Parsed, from: &[(Fun, Vec<u32>)]) -> BTreeSet<Fun> {
    fn calls(b: &naga::Block, into: &mut Vec<Fun>) {
        for s in b {
            match s {
                naga::Statement::Call { function, .. } => into.push(*function),
                naga::Statement::Block(b) => calls(b, into),
                naga::Statement::If { accept, reject, .. } => {
                    calls(accept, into);
                    calls(reject, into);
                }
                naga::Statement::Loop { body, continuing, .. } => {
                    calls(body, into);
                    calls(continuing, into);
                }
                _ => {}
            }
        }
    }
    let mut todo: Vec<Fun> = from.iter().map(|(f, _)| *f).collect();
    let mut got = BTreeSet::new();
    while let Some(f) = todo.pop() {
        if got.insert(f) {
            calls(&p.module.functions[f].body, &mut todo);
        }
    }
    got
}

fn constants(p: &Parsed, out: &mut String) -> Result<(), String> {
    for (_, c) in p.module.constants.iter() {
        let (Some(name), false) = (&c.name, matches!(p.module.types[c.ty].inner, TypeInner::Scalar(_))) else { continue };
        writeln!(out, "const {name}: {} = {};", type_text(p, c.ty, false)?, text::constant(p, c.init)?).ok();
    }
    Ok(())
}

pub(crate) fn kind(s: naga::Scalar, differs: bool) -> Result<&'static str, String> {
    use naga::ScalarKind as K;
    Ok(match (s.kind, s.width, differs) {
        (K::Float, 4, false) => "f32",
        (K::Float, 4, true) => "F8",
        (K::Sint, 4, false) => "i32",
        (K::Sint, 4, true) => "I8",
        (K::Uint, 4, false) => "u32",
        (K::Uint, 4, true) => "U8",
        (K::Bool, _, false) => "bool",
        (K::Bool, _, true) => "M8",
        _ => return Err(format!("a number of {} bytes", s.width)),
    })
}

pub(crate) fn inner_text(p: &Parsed, t: &TypeInner, differs: bool) -> Result<String, String> {
    Ok(match t {
        TypeInner::Scalar(s) => kind(*s, differs)?.into(),
        TypeInner::Vector { size, scalar } => format!("V{}<{}>", *size as u8, kind(*scalar, differs)?),
        TypeInner::Matrix { columns: VectorSize::Tri, rows: VectorSize::Tri, scalar } => format!("M3<{}>", kind(*scalar, differs)?),
        TypeInner::Array { base, size: naga::ArraySize::Constant(n), .. } => format!("[{}; {n}]", type_text(p, *base, differs)?),
        TypeInner::Array { base, size: naga::ArraySize::Dynamic, .. } if !differs => format!("[{}]", type_text(p, *base, false)?),
        TypeInner::Struct { .. } => {
            let name = p.module.types.iter().find(|(_, x)| x.inner == *t).and_then(|(_, x)| x.name.clone()).ok_or("a struct without a name")?;
            if differs { name + "W" } else { name }
        }
        other => return Err(format!("a rule cannot hold {other:?}")),
    })
}
pub(crate) fn type_text(p: &Parsed, t: Handle<Type>, differs: bool) -> Result<String, String> {
    inner_text(p, &p.module.types[t].inner, differs)
}

impl Writer<'_> {
    fn module(&mut self, funs: &BTreeSet<Fun>) -> Result<(), String> {
        let name = if self.eight { "eight" } else { "one" };
        writeln!(self.out, "pub mod {name} {{\nuse super::*;").ok();
        self.state()?;
        writeln!(self.out, "impl State<'_> {{").ok();
        for f in funs {
            self.function(*f).map_err(|e| format!("{}: {e}", self.p.module.functions[*f].name.as_deref().unwrap_or("?")))?;
        }
        self.out += "}\n}\n";
        Ok(())
    }

    fn state(&mut self) -> Result<(), String> {
        let (mut fields, mut args, mut made) = (String::new(), String::new(), String::new());
        // (What is given, in the order it is bound: not as the modules happen to be joined.)
        let mut all: Vec<_> = self.p.module.global_variables.iter().collect();
        all.sort_by_key(|(h, g)| (g.binding.map(|b| (b.group, b.binding)), h.index()));
        for (h, g) in all {
            let name = g.name.as_deref().ok_or("a variable without a name")?;
            match g.space {
                AddressSpace::Uniform | AddressSpace::Storage { .. } => {
                    let t = type_text(self.p, g.ty, false)?;
                    write!(fields, "pub {name}: &'a {t},").ok();
                    write!(args, "{name}: &'a {t},").ok();
                    write!(made, "{name},").ok();
                }
                AddressSpace::Private => {
                    let differs = self.d.globals.contains(&h);
                    write!(fields, "pub {name}: {},", type_text(self.p, g.ty, differs)?).ok();
                    let value = match g.init {
                        Some(e) => format!("({}){}", text::constant(self.p, e)?, if differs { ".wide()" } else { "" }),
                        None => self.zero(g.ty, differs)?,
                    };
                    write!(made, "{name}: {value},").ok();
                }
                _ => return Err(format!("{name}: a rule reads blocks of numbers and its own variables")),
            }
        }
        writeln!(self.out, "pub struct State<'a> {{ {fields} }}\nimpl<'a> State<'a> {{ #[inline] pub fn new({args}) -> State<'a> {{ State {{ {made} }} }} }}").ok();
        Ok(())
    }

    fn function(&mut self, h: Fun) -> Result<(), String> {
        let f = &self.p.module.functions[h];
        let name = f.name.as_deref().ok_or("no name")?;
        let mut args = String::new();
        for (k, a) in f.arguments.iter().enumerate() {
            let differs = self.d.arguments.contains(&(h, k as u32));
            let t = match &self.p.module.types[a.ty].inner {
                TypeInner::Pointer { base, .. } => format!("&mut {}", type_text(self.p, *base, differs)?),
                _ => type_text(self.p, a.ty, differs)?,
            };
            write!(args, ", a{k}: {t}").ok();
        }
        let result = f.result.as_ref().map(|r| type_text(self.p, r.ty, self.d.results.contains(&h))).transpose()?;
        let back = result.as_deref().map(|r| format!(" -> {r}")).unwrap_or_default();
        // (What is asked for from outside is compiled here, once: `#[inline]`, whoever asks would compile it again with all it calls.)
        let inline = if self.asked.contains(&h) { "" } else { "#[inline] " };
        writeln!(self.out, "{inline}pub fn {name}(&mut self{}{args}){back} {{", if self.eight { ", mut on: M8" } else { "" }).ok();
        for (v, l) in f.local_variables.iter() {
            let differs = self.d.locals.contains(&(h, v));
            let value = match l.init {
                Some(e) => format!("({}){}", text::local_constant(self.p, f, e)?, if differs { ".wide()" } else { "" }),
                None => self.zero(l.ty, differs)?,
            };
            writeln!(self.out, "let mut l{}: {} = {value};", v.index(), type_text(self.p, l.ty, differs)?).ok();
        }
        flow::body(self, h, result.is_some())?;
        self.out += "}\n";
        Ok(())
    }

    fn zero(&self, t: Handle<Type>, differs: bool) -> Result<String, String> {
        Ok(match &self.p.module.types[t].inner {
            TypeInner::Scalar(s) => zero_of(*s, differs)?,
            TypeInner::Vector { size, scalar } => format!("V{}::all({})", *size as u8, zero_of(*scalar, differs)?),
            TypeInner::Matrix { scalar, .. } => format!("M3 {{ c: [V3::all({}); 3] }}", zero_of(*scalar, differs)?),
            TypeInner::Array { base, size: naga::ArraySize::Constant(n), .. } => format!("[{}; {n}]", self.zero(*base, differs)?),
            TypeInner::Struct { members, .. } => {
                let parts = members.iter().map(|m| Ok(format!("{}: {}", m.name.as_deref().unwrap_or("?"), self.zero(m.ty, differs)?))).collect::<Result<Vec<_>, String>>()?;
                format!("{} {{ {} }}", type_text(self.p, t, differs)?, parts.join(", "))
            }
            other => return Err(format!("no zero of {other:?}")),
        })
    }
}

fn zero_of(s: naga::Scalar, differs: bool) -> Result<String, String> {
    let z = match s.kind {
        naga::ScalarKind::Float => "0.0_f32",
        naga::ScalarKind::Bool => "false",
        naga::ScalarKind::Uint => "0_u32",
        _ => "0_i32",
    };
    Ok(if differs { format!("{}::all({z})", kind(s, true)?) } else { z.into() })
}
