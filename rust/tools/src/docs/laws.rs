use std::collections::BTreeMap;

use super::code::Code;
use crate::tree::Tree;

/// Crates that may hold `unsafe`, each place with its reason.
const UNSAFE: [&str; 4] = ["base", "draw", "desk", "launcher"];
/// Where a thread keeps what is its own in a page, which the standard library does for it on a computer: whether it may wait, the memory it let go of.
/// Nothing of the game's.
const ITS_OWN: [&str; 2] = ["base/src/held.rs", "base/src/memory.rs"];
/// Where a world is worked out: the same to the bit on every machine, by `base::sums` alone (docs/MAP.md, law 5); the standard library's sums that go
/// by the machine's own, a page's among them.
const SAME: [&str; 2] = ["rules/src/", "world/src/map/"];
const OWN_SUMS: [&str; 18] =
    ["sin", "cos", "tan", "sin_cos", "asin", "acos", "atan", "atan2", "sinh", "cosh", "tanh", "exp", "ln", "log2", "log10", "powf", "hypot", "cbrt"];

/// The lines of a text, its tests left out, where a number's own sum of these is asked for, and which.
fn own_sums(text: &str) -> Vec<(usize, &'static str)> {
    let lines = text.lines().take_while(|l| l.trim() != "#[cfg(test)]").enumerate();
    lines
        .filter(|(_, l)| !l.trim_start().starts_with("//"))
        .flat_map(|(k, l)| OWN_SUMS.iter().filter(move |s| l.contains(&format!(".{s}(")) || l.contains(&format!("f64::{s}")) || l.contains(&format!("f32::{s}"))).map(move |s| (k + 1, *s)))
        .collect()
}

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
        if SAME.iter().any(|s| path.starts_with(s)) {
            for (line, sum) in own_sums(text) {
                wrong.push(format!("{path}:{line}: {sum} is the machine's own: base::sums'"));
            }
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

#[cfg(test)]
mod tests {
    use super::own_sums;

    #[test]
    fn a_machine_s_own_sum_is_told() {
        let text = "let a = y.atan2(x);\n// b.sin()\nlet c = sin(y);\nlet d = v.map(f64::cos);\n#[cfg(test)]\nlet e = y.exp();";
        assert_eq!(own_sums(text), [(1, "atan2"), (4, "cos")]);
    }
}
