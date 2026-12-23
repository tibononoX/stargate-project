use std::collections::BTreeMap;

use super::code::Code;
use crate::tree::Tree;

/// Crates that may hold `unsafe`, each place with its reason.
const UNSAFE: [&str; 3] = ["base", "draw", "desk"];
/// Where a thread keeps what is its own in a page, which the standard library does for it on a computer: whether it may wait, the memory it let go of.
/// Nothing of the game's.
const ITS_OWN: [&str; 2] = ["base/src/held.rs", "base/src/memory.rs"];

pub fn check(tree: &Tree, code: &Code, wrong: &mut Vec<String>) {
    crates(tree, wrong);
    for (path, f) in &code.files {
        let of = path.split('/').next().unwrap_or("");
        let test = path.contains("/tests/");
        for s in f.statics.iter().filter(|_| !test && !ITS_OWN.contains(&path.as_str())) {
            wrong.push(format!("{path}: {s} is a global that changes"));
        }
        let Some(text) = tree.files.get(path).filter(|_| path.ends_with(".rs") && !test) else { continue };
        if text.contains("unsafe_code") && text.contains("allow(") && !UNSAFE.contains(&of) && of != "tools" {
            wrong.push(format!("{path}: unsafe is for {} alone", UNSAFE.join(", ")));
        }
    }
}

/// Who uses whom, as each crate's Cargo.toml has it: what it stands on, and what it is built or tried with.
pub fn uses(tree: &Tree) -> BTreeMap<&str, (Vec<&str>, Vec<&str>)> {
    let mut out = BTreeMap::new();
    for (path, text) in &tree.files {
        let Some(name) = path.strip_suffix("/Cargo.toml") else { continue };
        let (mut on, mut with, mut part) = (Vec::new(), Vec::new(), "");
        for l in text.lines() {
            if l.starts_with('[') {
                part = l;
            } else if let Some((crate_, rest)) = l.split_once('=')
                && rest.contains("path = \"../")
            {
                let into = if part == "[dependencies]" { &mut on } else { &mut with };
                if !into.contains(&crate_.trim()) {
                    into.push(crate_.trim());
                }
            }
        }
        out.insert(name, (on, with));
    }
    out
}

/// The table of `MAP.md` under "The crates": a crate, what it holds, which it may use.
fn allowed(tree: &Tree) -> BTreeMap<&str, Vec<&str>> {
    let map = tree.files.get("docs/MAP.md").map_or("", String::as_str);
    let table = map.split("\n## The crates\n").nth(1).unwrap_or("").split("\n## ").next().unwrap_or("");
    let rows = table.lines().filter(|l| l.starts_with("| `"));
    rows.filter_map(|l| {
        let cells: Vec<&str> = l.trim_matches('|').split('|').map(str::trim).collect();
        Some((cells.first()?.trim_matches('`'), cells.last()?.split('`').skip(1).step_by(2).collect()))
    })
    .collect()
}

fn crates(tree: &Tree, wrong: &mut Vec<String>) {
    let may = allowed(tree);
    for (name, (on, with)) in uses(tree) {
        let Some(may) = may.get(name) else {
            wrong.push(format!("{name}: not in docs/MAP.md's table of crates"));
            continue;
        };
        for other in on.iter().filter(|o| !may.contains(o)) {
            wrong.push(format!("{name} uses {other}, which docs/MAP.md does not let it"));
        }
        for other in with.iter().filter(|o| !may.contains(o) && **o != "make") {
            wrong.push(format!("{name} is built or tried with {other}, which docs/MAP.md does not let it use"));
        }
    }
}
