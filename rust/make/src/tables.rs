use std::fmt::Write;

use naga::{Expression as E, Literal};

use crate::join::{Library, words};
use crate::wgsl::{Parsed, parsed};

/// The tables of constants of a library, in one block of numbers: read by an index, a table in a shader's own text is made anew at each read by some compilers.
#[derive(Clone, Debug, Default)]
pub struct Tables {
    pub list: Vec<Table>,
    pub bytes: Vec<u8>,
}

#[derive(Clone, Debug)]
pub struct Table {
    pub name: String,
    /// What each row is in the block, and what of it is the value.
    pub row: String,
    pub part: &'static str,
    pub rows: usize,
}

pub const NAME: &str = "tables";

impl Tables {
    pub fn of(library: &Library) -> Result<Tables, String> {
        let mut t = Tables::default();
        for (module, m) in &library.modules {
            for item in m.items.iter().filter(|i| i.text.starts_with("const") && i.names.iter().any(|n| n == "array")) {
                let text = library.joined_constants(module, &item.name)?;
                let p = parsed(module, &text)?;
                let (table, bytes) = laid(&p, &item.name).map_err(|e| format!("{module}.wgsl: {}: {e}", item.name))?;
                if t.list.iter().any(|o| o.name == table.name) {
                    return Err(format!("two tables named {}", table.name));
                }
                t.list.push(table);
                t.bytes.extend(bytes);
            }
        }
        Ok(t)
    }

    pub fn has(&self, name: &str) -> bool {
        self.list.iter().any(|t| t.name == name)
    }

    pub fn block(&self) -> String {
        let mut s = String::from("struct Tables {");
        for t in &self.list {
            write!(s, " {}: array<{}, {}>,", t.name, t.row, t.rows).ok();
        }
        s + " }\n@group(0) @binding(10) var<uniform> tables: Tables;\n"
    }

    /// Each `NAME[index]` read from the block.
    pub fn read_in(&self, text: &str) -> String {
        let all = words(text);
        let mut put: Vec<(usize, String)> = Vec::new();
        for (k, (at, w, dot)) in all.iter().enumerate() {
            let Some(t) = self.list.iter().find(|t| !dot && t.name == *w) else { continue };
            put.push((*at, format!("{NAME}.")));
            let mut deep = 0;
            for (at, w, _) in &all[k + 1..] {
                deep += i32::from(*w == "[") - i32::from(*w == "]");
                if deep == 0 {
                    put.push((at + 1, t.part.into()));
                    break;
                }
            }
        }
        let mut out = text.to_string();
        put.sort_by_key(|(at, _)| std::cmp::Reverse(*at));
        for (at, s) in put {
            out.insert_str(at, &s);
        }
        out
    }
}

impl Library {
    fn joined_constants(&self, module: &str, name: &str) -> Result<String, String> {
        let mut got: Vec<&str> = Vec::new();
        let mut todo = vec![name];
        let mut out = String::new();
        let (scope, _) = self.walked(module, &[]);
        while let Some(n) = todo.pop() {
            for item in scope.iter().flat_map(|m| &self.modules[*m].items).filter(|i| i.name == n) {
                if !got.contains(&item.name.as_str()) {
                    got.push(&item.name);
                    out += &item.text;
                    out.push('\n');
                    todo.extend(item.names.iter().map(String::as_str));
                }
            }
        }
        Ok(out)
    }
}

/// A constant's numbers, one after another.
fn numbers(p: &Parsed, e: naga::Handle<naga::Expression>, into: &mut Vec<Literal>) -> Result<(), String> {
    match &p.module.global_expressions[e] {
        E::Literal(l) => into.push(*l),
        E::Constant(c) => numbers(p, p.module.constants[*c].init, into)?,
        E::Compose { components, .. } => {
            for c in components {
                numbers(p, *c, into)?;
            }
        }
        E::Splat { size, value } => {
            for _ in 0..*size as u8 {
                numbers(p, *value, into)?;
            }
        }
        other => return Err(format!("not plain numbers: {other:?}")),
    }
    Ok(())
}

fn laid(p: &Parsed, name: &str) -> Result<(Table, Vec<u8>), String> {
    use naga::{ArraySize, ScalarKind as K, TypeInner as T};
    let (_, c) = p.module.constants.iter().find(|(_, c)| c.name.as_deref() == Some(name)).ok_or("not there")?;
    let T::Array { base, size: ArraySize::Constant(n), .. } = p.module.types[c.ty].inner else { return Err("not a table".into()) };
    let inner = &p.module.types[base].inner;
    let (wide, each, kind) = match inner {
        T::Scalar(s) => (1, 1, s.kind),
        T::Vector { size, scalar } => (*size as usize, 1, scalar.kind),
        T::Matrix { columns, rows, scalar } => (*rows as usize, *columns as usize, scalar.kind),
        other => return Err(format!("a table of {other:?}")),
    };
    let letter = match kind {
        K::Float => 'f',
        K::Sint => 'i',
        _ => 'u',
    };
    let row = if each > 1 { format!("mat{each}x{wide}f") } else { format!("vec4{letter}") };
    let part = if each > 1 { "" } else { [".x", ".xy", ".xyz", ""][wide - 1] };
    let mut all = Vec::new();
    numbers(p, c.init, &mut all)?;
    let mut bytes = Vec::new();
    for row in all.chunks(wide) {
        for k in 0..4 {
            bytes.extend(match row.get(k) {
                Some(Literal::F32(v)) => v.to_le_bytes(),
                Some(Literal::I32(v)) => v.to_le_bytes(),
                Some(Literal::U32(v)) => v.to_le_bytes(),
                None => [0; 4],
                Some(other) => return Err(format!("a table of {other:?}")),
            });
        }
    }
    Ok((Table { name: name.into(), row, part, rows: n.get() as usize }, bytes))
}

/// The tables still read by an index out of a shader's own text: there are to be none.
pub fn left(p: &Parsed) -> Vec<String> {
    let mut out = Vec::new();
    for (_, f) in p.module.functions.iter().map(|(_, f)| ("", f)).chain(p.module.entry_points.iter().map(|e| ("", &e.function))) {
        for (_, e) in f.expressions.iter() {
            if let E::Access { base, index } = e
                // (A vector's part by its number is no table.)
                && match f.expressions[*base] {
                    E::Constant(_) => true,
                    E::Compose { ty, .. } | E::ZeroValue(ty) => !matches!(p.module.types[ty].inner, naga::TypeInner::Vector { .. }),
                    _ => false,
                }
                && !matches!(f.expressions[*index], E::Literal(_) | E::Constant(_))
            {
                out.push(f.name.clone().unwrap_or_default());
            }
        }
    }
    out
}
