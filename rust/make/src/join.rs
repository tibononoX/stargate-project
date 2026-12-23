use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use crate::tables::Tables;

/// One thing told at the top of a module: a function, a struct, a constant, a variable.
#[derive(Clone, Debug)]
pub struct Item {
    pub name: String,
    pub text: String,
    pub line: usize,
    pub names: Vec<String>,
}

#[derive(Clone, Debug, Default)]
pub struct Module {
    pub uses: Vec<String>,
    pub items: Vec<Item>,
}

#[derive(Clone, Debug, Default)]
pub struct Library {
    pub modules: BTreeMap<String, Module>,
    pub tables: Tables,
}

#[derive(Clone, Debug, Default)]
pub struct Joined {
    pub text: String,
    /// Where each of its lines is from: its first line here, its module, its line there.
    pub from: Vec<(usize, String, usize)>,
}

impl Joined {
    /// A line of it, as its module has it.
    pub fn place(&self, line: usize) -> String {
        let k = self.from.partition_point(|(l, _, _)| *l <= line);
        match k.checked_sub(1).and_then(|k| self.from.get(k)) {
            Some((first, module, at)) => format!("{module}.wgsl:{}", at + line - first),
            None => format!("line {line}"),
        }
    }
}

impl Library {
    /// Every `.wgsl` of some folders, by its path in its folder without its ending.
    pub fn read(folders: &[&Path]) -> Result<Library, String> {
        Library::of(files(folders)?)
    }

    pub fn of(files: impl IntoIterator<Item = (String, String)>) -> Result<Library, String> {
        let mut modules = BTreeMap::new();
        for (name, text) in files {
            let m = module(&text).map_err(|e| format!("{name}.wgsl: {e}"))?;
            if modules.insert(name.clone(), m).is_some() {
                return Err(format!("two modules named {name}"));
            }
        }
        let mut library = Library { modules, tables: Tables::default() };
        library.tables = Tables::of(&library)?;
        Ok(library)
    }

    /// The modules a module reaches by its `uses`, itself among them.
    pub fn reached(&self, root: &str) -> Result<Vec<&str>, String> {
        self.reached_with(root, &[])
    }
    /// The same, some modules in the place of others.
    pub fn reached_with(&self, root: &str, swaps: &[(String, String)]) -> Result<Vec<&str>, String> {
        let (got, missing) = self.walked(root, swaps);
        missing.map_or(Ok(got), Err)
    }
    /// Those that are there, and the first that is not.
    pub(crate) fn walked(&self, root: &str, swaps: &[(String, String)]) -> (Vec<&str>, Option<String>) {
        let mut missing = None;
        let mut got: Vec<&str> = Vec::new();
        let mut todo = vec![(root, root)];
        while let Some((name, by)) = todo.pop() {
            let Some((key, m)) = self.modules.get_key_value(name) else {
                missing.get_or_insert(format!("{by}.wgsl uses {name}, which is not there"));
                continue;
            };
            if !got.contains(&key.as_str()) {
                got.push(key);
                for u in &m.uses {
                    let put = swaps.iter().find(|(a, _)| a == u).map_or(u, |(_, b)| b);
                    todo.push((self.modules.get_key_value(put).map_or(u, |(k, _)| k), key));
                }
            }
        }
        got.sort_unstable();
        (got, missing)
    }

    /// What some entries need, and nothing else: each thing once, out of the modules their own uses. `lift`: tables read from their block, not from the text.
    pub fn joined(&self, root: &str, entries: &[&str], lift: bool) -> Result<Joined, String> {
        self.joined_with(root, entries, lift, &[])
    }
    pub fn joined_with(&self, root: &str, entries: &[&str], lift: bool, swaps: &[(String, String)]) -> Result<Joined, String> {
        let reached = self.reached_with(root, swaps)?;
        let mut scope: BTreeMap<&str, (&str, &Item)> = BTreeMap::new();
        for name in &reached {
            for item in &self.modules[*name].items {
                if let Some((other, _)) = scope.insert(&item.name, (name, item)) {
                    return Err(format!("{root}.wgsl: {} is told in {other} and in {name}", item.name));
                }
            }
        }
        let mut got = BTreeSet::new();
        let mut todo: Vec<&str> = entries.to_vec();
        while let Some(name) = todo.pop() {
            let (key, (_, item)) = scope.get_key_value(name).ok_or(format!("{root}.wgsl: no {name}"))?;
            if got.insert(*key) {
                todo.extend(item.names.iter().filter_map(|n| scope.get_key_value(n.as_str())).map(|(k, _)| *k));
            }
        }
        let mut out = Joined::default();
        let mut line = 1;
        let mut tabled = false;
        for name in reached {
            for item in self.modules[name].items.iter().filter(|i| got.contains(i.name.as_str())) {
                if lift && self.tables.has(&item.name) {
                    tabled = true;
                    continue;
                }
                let text = if lift { self.tables.read_in(&item.text) } else { item.text.clone() };
                out.from.push((line, name.into(), item.line));
                line += text.matches('\n').count() + 1;
                out.text += &text;
                out.text.push('\n');
            }
        }
        if tabled {
            out.from.push((line, "tables".into(), 1));
            out.text += &self.tables.block();
        }
        Ok(out)
    }
}

/// Their names and their texts, not taken in yet: for whoever changes some first (the Ascended Editor's Texture Viewer).
pub fn files(folders: &[&Path]) -> Result<Vec<(String, String)>, String> {
    let mut files = Vec::new();
    for f in folders {
        listed(f, f, &mut files).map_err(|e| format!("{}: {e}", f.display()))?;
    }
    Ok(files)
}

fn listed(root: &Path, dir: &Path, into: &mut Vec<(String, String)>) -> std::io::Result<()> {
    for e in std::fs::read_dir(dir)? {
        let path = e?.path();
        if path.is_dir() {
            listed(root, &path, into)?;
        } else if path.extension().is_some_and(|x| x == "wgsl") {
            let name = path.strip_prefix(root).unwrap_or(&path).with_extension("");
            into.push((name.to_string_lossy().replace('\\', "/"), std::fs::read_to_string(&path)?.replace("\r\n", "\n")));
        }
    }
    Ok(())
}

/// Its words, each with its place, what is said aside left out; whether a word follows a dot (a part of something, not a thing of its own).
pub(crate) fn words(text: &str) -> Vec<(usize, &str, bool)> {
    let b = text.as_bytes();
    let (mut out, mut k, mut dot) = (Vec::new(), 0, false);
    while k < b.len() {
        let from = k;
        match b[k] {
            b'/' if b.get(k + 1) == Some(&b'/') => {
                while k < b.len() && b[k] != b'\n' {
                    k += 1;
                }
                continue;
            }
            c if c.is_ascii_whitespace() => {
                k += 1;
                continue;
            }
            c if c.is_ascii_alphanumeric() || c == b'_' => {
                while k < b.len() && (b[k].is_ascii_alphanumeric() || b[k] == b'_') {
                    k += 1;
                }
            }
            _ => k += 1,
        }
        let w = &text[from..k];
        out.push((from, w, dot));
        dot = w == ".";
    }
    out
}

fn module(text: &str) -> Result<Module, String> {
    let mut m = Module::default();
    for l in text.lines() {
        if let Some(rest) = l.strip_prefix("//! uses:") {
            m.uses.extend(rest.split(',').map(|s| s.trim().to_string()).filter(|s| !s.is_empty()));
        }
    }
    let all = words(text);
    let mut k = 0;
    while k < all.len() {
        let end = item_end(&all, k)?;
        let (from, to) = (all[k].0, all[end].0 + all[end].1.len());
        let named = named(&all[k..=end]).ok_or_else(|| format!("what is this: {}", &text[from..to.min(from + 60)]))?;
        // (What stands before a colon is being told, not used.)
        let used = |n: usize| !all[n].2 && all[n].1.starts_with(|c: char| c.is_ascii_alphabetic() || c == '_') && all.get(n + 1).is_none_or(|w| w.1 != ":");
        let mut names: Vec<String> = (k..=end).filter(|n| used(*n)).map(|n| all[n].1.to_string()).collect();
        names.sort_unstable();
        names.dedup();
        names.retain(|n| *n != named);
        m.items.push(Item { name: named, text: bare(&text[from..to]), line: text[..from].matches('\n').count() + 1, names });
        k = end + 1;
    }
    Ok(m)
}

/// The same lines, what is said aside in them left out.
fn bare(text: &str) -> String {
    text.lines().map(|l| l.split("//").next().unwrap_or("").trim_end()).collect::<Vec<_>>().join("\n")
}

fn item_end(all: &[(usize, &str, bool)], from: usize) -> Result<usize, String> {
    let mut deep = 0i32;
    let body = all[from..].iter().map(|w| w.1).find(|w| matches!(*w, "fn" | "struct" | "const" | "var" | "override" | "alias"));
    let by_brace = matches!(body, Some("fn" | "struct"));
    for (k, (_, w, _)) in all.iter().enumerate().skip(from) {
        match *w {
            "{" | "(" | "[" => deep += 1,
            "}" | ")" | "]" => {
                deep -= 1;
                if deep == 0 && *w == "}" && by_brace {
                    return Ok(k);
                }
            }
            ";" if deep == 0 => return Ok(k),
            _ => {}
        }
    }
    Err("it does not end".into())
}

fn named(item: &[(usize, &str, bool)]) -> Option<String> {
    let k = item.iter().position(|(_, w, _)| matches!(*w, "fn" | "struct" | "const" | "var" | "override" | "alias"))?;
    let mut k = k + 1;
    if item[k - 1].1 == "var" && item.get(k)?.1 == "<" {
        while item.get(k)?.1 != ">" {
            k += 1;
        }
        k += 1;
    }
    Some(item.get(k)?.1.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn library() -> Library {
        let a = "//! uses: b\n@compute @workgroup_size(1) fn main() { let v = x.unused + twice(LIST[2 + idx(1)]); }\n";
        let b = "// Aside: unused().\nfn unused() {}\n\nfn idx(i: i32) -> i32 { return i; }\nfn twice(v: f32) -> f32 {\n  return 2.0 * v; // unused\n}\nconst LIST = array<f32, 4>(1.0, 2.0, 3.0, HALF);\nconst HALF = 0.5;\nvar<private> x: X;\nstruct X { unused: f32 }\n";
        Library::of([("a".to_string(), a.to_string()), ("b".to_string(), b.to_string())]).expect("a library")
    }

    #[test]
    fn only_what_is_reached_is_joined() {
        let j = library().joined("a", &["main"], false).expect("joined");
        assert!(j.text.contains("fn twice") && j.text.contains("const HALF") && !j.text.contains("fn unused"), "{}", j.text);
        let line = j.text.lines().position(|l| l.contains("2.0 * v")).expect("there") + 1;
        assert_eq!(j.place(line), "b.wgsl:6");
    }

    #[test]
    fn a_table_is_read_from_its_block() {
        let l = library();
        let j = l.joined("a", &["main"], true).expect("joined");
        assert!(j.text.contains("tables.LIST[2 + idx(1)].x") && !j.text.contains("const LIST"), "{}", j.text);
        assert_eq!(l.tables.bytes.len(), 64);
        assert_eq!(l.tables.bytes[48..52], 0.5f32.to_le_bytes());
    }

    #[test]
    fn a_name_told_twice_or_missing_is_said() {
        let l = Library::of([("a", "//! uses: b, c\nfn f() {}"), ("b", "fn g() {}"), ("c", "fn g() {}")].map(|(a, b)| (a.to_string(), b.to_string()))).expect("read");
        assert!(l.joined("a", &["f"], false).expect_err("twice").contains("g is told"));
        assert!(library().joined("b", &["nothing"], false).is_err());
    }
}
