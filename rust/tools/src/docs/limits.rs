use std::collections::{BTreeMap, BTreeSet};

use super::code::Code;
use super::pages;
use crate::tree::Tree;

pub const FILE: usize = 800;
pub const FUNCTION: usize = 100;
pub const OTHERS: usize = 8;
pub const ARGUMENTS: usize = 8;
pub const FIELDS: usize = 25;

pub fn check(tree: &Tree, code: &Code, wrong: &mut Vec<String>, said: &mut Vec<String>) {
    let mut whose: BTreeMap<String, &str> = BTreeMap::new();
    for (page, text) in tree.pages() {
        for f in pages::owned(tree, text) {
            whose.insert(f, page);
        }
    }
    for (path, f) in &code.files {
        if f.lines > FILE {
            wrong.push(format!("{path}: {} lines, over {FILE}: cut it, along a line its page then shows", f.lines));
        }
        for g in &f.funs {
            if g.lines > FUNCTION {
                wrong.push(format!("{path}:{}: {} is {} lines, over {FUNCTION}", g.line, g.name, g.lines));
            }
            if g.arguments > ARGUMENTS {
                wrong.push(format!("{path}:{}: {} takes {}, over {ARGUMENTS}", g.line, g.name, g.arguments));
            }
        }
        for (name, n) in f.structs.iter().filter(|(_, n)| *n > FIELDS) {
            said.push(format!("{path}: {name} has {n} fields: said, over {FIELDS}"));
        }
        let mine = whose.get(path).copied().unwrap_or("");
        let others: BTreeSet<&str> = f.uses.iter().filter_map(|u| file_of(path, u, code)).filter_map(|f| whose.get(f).copied()).filter(|p| *p != mine).collect();
        if others.len() > OTHERS {
            wrong.push(format!("{path}: uses {} systems, over {OTHERS}: {}", others.len(), others.into_iter().collect::<Vec<_>>().join(", ")));
        }
    }
}

/// The file a path comes from: the deepest module of it that has one.
pub fn file_of<'a>(from: &str, path: &[String], code: &'a Code) -> Option<&'a str> {
    let own = from.split('/').next()?;
    let (root, rest) = match path.first()?.as_str() {
        "crate" => (own, &path[1..]),
        "super" | "self" | "std" | "core" => return None,
        other => (other, &path[1..]),
    };
    let mut found = None;
    let mut at = format!("{root}/src");
    for (k, part) in std::iter::once("").chain(rest.iter().map(String::as_str)).enumerate() {
        let tries = if k == 0 { vec![format!("{at}/lib.rs"), format!("{at}/main.rs")] } else { vec![format!("{at}/{part}.rs"), format!("{at}/{part}/mod.rs")] };
        let hit = tries.iter().find_map(|t| code.files.get_key_value(t))?.0;
        found = Some(hit.as_str());
        if k > 0 {
            at = format!("{at}/{part}");
        }
        if rest.get(k).is_none_or(|next| !code.files.contains_key(&format!("{at}/{next}.rs")) && !code.files.contains_key(&format!("{at}/{next}/mod.rs"))) {
            break;
        }
    }
    found
}
